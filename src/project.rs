//! Resolve file modules before parsing. Keep token spans in the original sources.
use crate::{
    ir, lexer, parser, resolver,
    source::Source,
    span::Span,
    token::{Kind, Token},
    typecheck,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Component, Path, PathBuf},
};

type Result<T> = std::result::Result<T, String>;
type Paths = BTreeMap<String, PathBuf>;
fn report(path: &Path, message: &str) -> String {
    format!("{}:1:1 E220 {message}", path.display())
}
fn ident(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .enumerate()
            .all(|(i, b)| b.is_ascii_alphabetic() || b == b'_' || i > 0 && b.is_ascii_digit())
}
fn inside(root: &Path, relative: &Path) -> Result<PathBuf> {
    let path = root.join(relative);
    if relative
        .components()
        .any(|p| !matches!(p, Component::Normal(_) | Component::CurDir))
    {
        return Err(report(&path, "invalid project-relative path"));
    }
    let resolved = path
        .canonicalize()
        .map_err(|_| report(&path, "missing project file"))?;
    if !resolved.starts_with(root) {
        return Err(report(&path, "path escapes project root"));
    }
    Ok(resolved)
}
#[derive(Clone)]
struct Package {
    root: PathBuf,
    deps: Paths,
}
fn package(dir: &Path) -> Result<(Package, PathBuf)> {
    let root = dir
        .canonicalize()
        .map_err(|_| report(dir, "project unavailable"))?;
    let path = inside(&root, Path::new("ULang.toml"))?;
    let src = Source::read(&path)?;
    let mut section = "";
    let mut tables = BTreeSet::new();
    let mut entry = None;
    let mut name = None;
    let mut deps = Paths::new();
    for (i, line) in src.text.lines().enumerate() {
        let error = || {
            format!(
                "{}:{}:1 E220 invalid or duplicate manifest entry",
                src.name,
                i + 1
            )
        };
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if matches!(line, "[package]" | "[dependencies]") {
            if !tables.insert(line) {
                return Err(error());
            }
            section = line;
            continue;
        }
        let (key, value) = line.split_once('=').ok_or_else(error)?;
        let key = key.trim();
        let value = value
            .trim()
            .strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .ok_or_else(error)?;
        if value.is_empty() || value.contains('"') {
            return Err(error());
        }
        match (section, key) {
            ("[package]", "name") if name.is_none() => name = Some(value),
            ("[package]", "entry") if entry.is_none() && value.ends_with(".ulg") => {
                entry = Some(inside(&root, Path::new(value))?)
            }
            ("[dependencies]", k) if ident(k) && !deps.contains_key(k) => {
                let dep = inside(&root, Path::new(value))?;
                if !dep.is_dir() {
                    return Err(error());
                }
                deps.insert(k.to_string(), dep);
            }
            _ => return Err(error()),
        }
    }
    if name.is_none() {
        return Err(report(&path, "missing package name"));
    }
    Ok((
        Package { root, deps },
        entry.ok_or_else(|| report(&path, "missing package entry"))?,
    ))
}

struct Unit {
    source: Source,
    imports: BTreeMap<String, usize>,
    names: BTreeMap<String, bool>,
    functions: BTreeSet<String>,
    start: usize,
    path: PathBuf,
}
#[derive(Default)]
struct Graph {
    active: BTreeSet<PathBuf>,
    seen: BTreeMap<PathBuf, usize>,
    units: Vec<Unit>,
    files: Vec<PathBuf>,
    tokens: usize,
}
impl Graph {
    fn visit(&mut self, path: PathBuf, pkg: Package, entry: bool) -> Result<usize> {
        let key = path.canonicalize().unwrap_or_else(|_| path.clone());
        if let Some(id) = self.seen.get(&key) {
            return Ok(*id);
        }
        if !self.active.insert(key.clone()) {
            return Err(report(&path, "import cycle"));
        }
        if self.active.len() > 32 || self.active.len() + self.units.len() > 128 {
            return Err(report(&path, "module graph limit exceeded"));
        }
        let source = Source::read(&path)?;
        let tokens = lexer::lex(&source.text).map_err(|e| e.render(&source))?;
        self.tokens += tokens.len();
        if self.tokens > 65536 {
            return Err(report(&path, "project token limit exceeded"));
        }
        let mut imports = BTreeMap::new();
        let mut names = BTreeMap::new();
        let mut functions = BTreeSet::new();
        let mut i = 0;
        while tokens[i].kind == Kind::Newline {
            i += 1
        }
        while tokens[i].text == "import" {
            let alias = tokens[i + 1].text;
            if tokens[i + 1].kind != Kind::Ident
                || !matches!(
                    tokens[i + 2].kind,
                    Kind::Newline | Kind::Semicolon | Kind::Eof
                )
                || imports.contains_key(alias)
            {
                return Err(report(&path, "expected unique import identifier"));
            }
            let sibling = key
                .parent()
                .unwrap_or(&pkg.root)
                .join(format!("{alias}.ulg"));
            let (child, file) = if let Some(dir) = pkg.deps.get(alias) {
                if sibling.exists() {
                    return Err(report(&path, "ambiguous dependency and sibling import"));
                }
                self.files.push(dir.join("ULang.toml"));
                package(dir)?
            } else {
                let rel = sibling
                    .strip_prefix(&pkg.root)
                    .map_err(|_| report(&path, "invalid import path"))?;
                (pkg.clone(), inside(&pkg.root, rel)?)
            };
            imports.insert(alias.into(), self.visit(file, child, false)?);
            i += 2;
            if tokens[i].kind == Kind::Semicolon {
                i += 1
            }
            while tokens[i].kind == Kind::Newline {
                i += 1
            }
        }
        let start = i;
        let mut depth = 0usize;
        let mut variants = None;
        let mut payload = 0usize;
        let mut next_variant = false;
        while i + 1 < tokens.len() {
            let t = tokens[i];
            if depth == 0
                && t.text == "pub"
                && !matches!(tokens[i + 1].text, "fn" | "const" | "enum" | "struct")
            {
                return Err(report(&path, "pub must precede a declaration"));
            }
            if depth == 0 && matches!(t.text, "fn" | "const" | "struct" | "enum") {
                let public = i > 0 && tokens[i - 1].text == "pub";
                let name = tokens[i + 1..]
                    .iter()
                    .find(|n| n.kind != Kind::Newline)
                    .unwrap();
                if name.kind == Kind::Ident {
                    if t.kind == Kind::Fn {
                        functions.insert(name.text.to_owned());
                    }
                    if !entry && name.text == "main" {
                        return Err(report(&path, "a library cannot declare main"));
                    }
                    if name.text != "main"
                        && names.insert(name.text.into(), public).is_some()
                        && (!entry || public || t.text == "const")
                    {
                        return Err(report(&path, "duplicate module declaration"));
                    }
                }
                if t.text == "enum" {
                    variants = Some(public);
                    next_variant = true;
                }
            }
            if depth == 1 && variants.is_some() {
                match t.kind {
                    Kind::Open => payload += 1,
                    Kind::Close => payload = payload.saturating_sub(1),
                    Kind::Comma | Kind::Newline if payload == 0 => next_variant = true,
                    Kind::Ident if next_variant && payload == 0 => {
                        names.insert(t.text.into(), variants == Some(true));
                        next_variant = false;
                    }
                    _ => (),
                }
            }
            match t.kind {
                Kind::LeftBrace => depth += 1,
                Kind::RightBrace => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        variants = None
                    }
                }
                _ => (),
            }
            i += 1
        }
        let id = self.units.len();
        self.active.remove(&key);
        self.seen.insert(key, id);
        self.units.push(Unit {
            source,
            imports,
            names,
            functions,
            start,
            path,
        });
        Ok(id)
    }
}

pub struct Project {
    pub source: Source,
    pub program: ir::Program,
    pub tests: Vec<(String, usize)>,
    pub files: Vec<PathBuf>,
}

pub fn load(path: &Path, testing: bool) -> Result<Project> {
    let mut graph = Graph::default();
    let (pkg, entry) = if path.is_dir() || path.file_name().is_some_and(|s| s == "ULang.toml") {
        let dir = if path.is_dir() {
            path
        } else {
            path.parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new("."))
        };
        graph.files.push(dir.join("ULang.toml"));
        package(dir)?
    } else {
        let root = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
            .canonicalize()
            .unwrap_or_else(|_| PathBuf::from("."));
        (
            Package {
                root,
                deps: Paths::new(),
            },
            path.to_owned(),
        )
    };
    let root = graph.visit(entry, pkg, true)?;
    let scoped = graph.units.len() > 1;
    let mut joined = String::new();
    let mut files = vec![];
    let mut tokens = Vec::new();
    let mut spellings = Vec::new();
    for (id, unit) in graph.units.iter().enumerate() {
        graph.files.push(unit.path.clone());
        let offset = joined.len();
        files.push((offset, unit.source.name.clone()));
        joined.push_str(&unit.source.text);
        let local = lexer::lex(&unit.source.text).map_err(|e| e.render(&unit.source))?;
        let mut i = unit.start;
        let mut level = 0usize;
        while i + 1 < local.len() {
            let mut t = local[i];
            if level == 0 && t.text == "pub" {
                i += 1;
                continue;
            }
            let mut word = t.text.to_owned();
            if t.kind == Kind::Ident && (i == 0 || local[i - 1].kind != Kind::Dot) {
                if let Some(other) = unit
                    .imports
                    .get(t.text)
                    .filter(|_| local[i + 1].kind == Kind::Dot)
                {
                    let member = local[i + 2];
                    if member.kind != Kind::Ident
                        || graph.units[*other].names.get(member.text) != Some(&true)
                    {
                        return Err(format!(
                            "{} E221 private or unknown export",
                            unit.source.location(member.span.start)
                        ));
                    }
                    word = format!("@{other}_{}", member.text);
                    t.span.end = member.span.end;
                    i += 2;
                } else if id != root && t.text == "main" && local[i + 1].kind == Kind::Open {
                    return Err(report(
                        &unit.path,
                        "cannot call executable main from a library",
                    ));
                } else if scoped
                    && unit.names.contains_key(t.text)
                    && (local[i + 1].kind != Kind::Colon || (i > 0 && local[i - 1].text == "const"))
                    && (!unit.functions.contains(t.text)
                        || matches!(local[i + 1].text, "(" | "<")
                        || (i > 0 && local[i - 1].kind == Kind::Fn))
                {
                    word = format!("@{id}_{}", t.text);
                }
            }
            if t.kind == Kind::LeftBrace {
                level += 1
            }
            if t.kind == Kind::RightBrace {
                level = level.saturating_sub(1)
            }
            tokens.push((
                t.kind,
                Span::new(offset + t.span.start, offset + t.span.end),
            ));
            spellings.push(word);
            i += 1
        }
        let pos = joined.len();
        if id == root {
            tokens.push((Kind::Eof, Span::new(pos, pos)));
            spellings.push(String::new());
        } else {
            tokens.push((Kind::Newline, Span::new(pos, pos + 1)));
            spellings.push("\\n".into());
            joined.push('\n');
        }
    }
    let source = Source::combined(joined, files);
    let tokens = tokens
        .into_iter()
        .zip(&spellings)
        .map(|((kind, span), s)| Token {
            kind,
            span,
            text: s.as_str(),
        })
        .collect();
    let syntax = parser::parse_mode(tokens, testing).map_err(|e| e.render(&source))?;
    let mut tests = vec![];
    if testing {
        for (id, f) in syntax.functions.iter().enumerate() {
            let name = if scoped {
                let Some(name) = f.name.strip_prefix(&format!("@{root}_")) else {
                    continue;
                };
                name
            } else {
                f.name
            };
            if name.starts_with("test_") {
                if f.arity != 0 || !f.params.is_empty() || f.result != crate::ast::Type::Unit {
                    return Err(report(
                        path,
                        "test functions must take no arguments and return Unit",
                    ));
                }
                tests.push((name.into(), id));
            }
        }
    }
    let program = resolver::resolve(syntax)
        .and_then(typecheck::lower)
        .map_err(|e| e.render(&source))?;
    Ok(Project {
        source,
        program,
        tests,
        files: graph.files,
    })
}
