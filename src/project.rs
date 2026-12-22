//! Resolve file modules before parsing. Keep token spans in the original sources.
use crate::{
    diagnostic::{Error, Report},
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

type Result<T> = std::result::Result<T, Box<Report>>;
type Paths = BTreeMap<String, PathBuf>;
fn report(path: &Path, message: &str) -> Box<Report> {
    Report::point(&Source::display_path(path), 1, 1, "E220", message)
}
fn ident(s: &str) -> bool {
    !s.is_empty()
        && lexer::word(s) == Kind::Ident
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
            Report::point(
                &src.name,
                i + 1,
                1,
                "E220",
                "invalid or duplicate manifest entry",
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
        let tokens = lexer::lex(&source.text).map_err(|e| e.report(&source))?;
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
                return Err(Error::at(
                    tokens[i + 1].span,
                    "E220",
                    "expected unique import identifier",
                )
                .report(&source));
            }
            let sibling = key
                .parent()
                .unwrap_or(&pkg.root)
                .join(format!("{alias}.ulg"));
            let (child, file) = if let Some(dir) = pkg.deps.get(alias) {
                if sibling.exists() {
                    return Err(Error::at(
                        tokens[i + 1].span,
                        "E220",
                        "ambiguous dependency and sibling import",
                    )
                    .report(&source));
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
                return Err(
                    Error::at(t.span, "E220", "pub must precede a declaration").report(&source)
                );
            }
            if depth == 0 && matches!(t.text, "fn" | "const" | "struct" | "enum") {
                let public = i > 0 && tokens[i - 1].text == "pub";
                let name = tokens[i + 1..]
                    .iter()
                    .find(|n| n.kind != Kind::Newline)
                    .unwrap();
                if name.kind == Kind::Ident {
                    if name.text == "main" {
                        if !entry || t.kind != Kind::Fn {
                            return Err(Error::at(
                                name.span,
                                "E220",
                                "main must be the executable function",
                            )
                            .report(&source));
                        }
                    } else {
                        let duplicate = names.insert(name.text.into(), public).is_some();
                        // Keep duplicate functions in the resolver for its two-span diagnostic.
                        let repeated_fn = t.kind == Kind::Fn && !functions.insert(name.text);
                        if duplicate && !repeated_fn {
                            return Err(Error::at(
                                name.span,
                                "E220",
                                "duplicate module declaration",
                            )
                            .report(&source));
                        }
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
                        if names
                            .insert(t.text.into(), variants == Some(true))
                            .is_some()
                            || matches!(t.text, "_" | "Some" | "None" | "Ok" | "Err" | "main")
                            || crate::ast::Builtin::parse(t.text).is_some()
                        {
                            return Err(Error::at(
                                t.span,
                                "E215",
                                "duplicate or conflicting enum variant",
                            )
                            .report(&source));
                        }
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
        let local = lexer::lex(&unit.source.text).map_err(|e| e.report(&unit.source))?;
        let mut i = unit.start;
        while i + 1 < local.len() {
            let mut t = local[i];
            let mut symbol = None;
            if t.kind == Kind::Ident && (i == 0 || local[i - 1].kind != Kind::Dot) {
                if let Some(other) = unit.imports.get(t.text) {
                    if local[i + 1].kind == Kind::Dot {
                        let member = local[i + 2];
                        if member.kind != Kind::Ident
                            || graph.units[*other].names.get(member.text) != Some(&true)
                        {
                            return Err(Error::at(
                                member.span,
                                "E221",
                                "private or unknown export",
                            )
                            .report(&unit.source));
                        }
                        symbol = Some(format!("@{other}_{}", member.text));
                        t.kind = Kind::Qualified;
                        t.span.end = member.span.end;
                        i += 2;
                    } else {
                        t.kind = Kind::Alias;
                    }
                } else if scoped
                    && (unit.names.contains_key(t.text) || (id != root && t.text == "main"))
                {
                    // Attach the symbol even at a colon, comparison or line break.
                    // The parser knows which positions denote field labels.
                    symbol = Some(format!("@{id}_{}", t.text));
                }
            }
            t.span = Span::new(offset + t.span.start, offset + t.span.end);
            tokens.push(t);
            spellings.push(symbol);
            i += 1;
        }
        let pos = joined.len();
        let kind = if id == root {
            Kind::Eof
        } else {
            joined.push('\n');
            Kind::ModuleEnd
        };
        tokens.push(Token {
            kind,
            span: Span::new(pos, pos),
            text: "",
            symbol: "",
        });
        spellings.push(None);
    }
    let source = Source::combined(joined, files);
    for (token, spelling) in tokens.iter_mut().zip(&spellings) {
        if let Some(name) = spelling {
            token.symbol = name;
            if token.kind == Kind::Qualified {
                token.text = name;
            }
        }
    }
    let syntax = parser::parse_mode(tokens, testing).map_err(|e| e.report(&source))?;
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
                    return Err(Error::at(
                        f.span,
                        "E220",
                        "test functions must take no arguments and return Unit",
                    )
                    .report(&source));
                }
                tests.push((name.into(), id));
            }
        }
    }
    let program = resolver::resolve(syntax)
        .and_then(typecheck::lower)
        .map_err(|e| e.report(&source))?;
    Ok(Project {
        source,
        program,
        tests,
        files: graph.files,
    })
}
