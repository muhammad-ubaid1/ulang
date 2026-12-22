//! Project scaffolding, formatting and machine-readable diagnostics.
use crate::{
    diagnostic::{Location, Report},
    lexer,
    source::Source,
    token::Kind,
};
use std::{fs, path::Path};

pub fn new(dir: &Path) -> Result<i32, (i32, String)> {
    let name = dir
        .file_name()
        .and_then(|s| s.to_str())
        .filter(|s| !s.contains('"') && !s.chars().any(char::is_control))
        .ok_or((2, "expected project name".into()))?;
    let create = || -> std::io::Result<()> {
        fs::create_dir(dir)?;
        fs::create_dir(dir.join("src"))?;
        fs::write(
            dir.join("ULang.toml"),
            format!("[package]\nname = \"{name}\"\nentry = \"src/main.ulg\"\n"),
        )?;
        fs::write(dir.join("src/main.ulg"),"fn main() {\n    print(\"Hello, ULang!\")\n}\n\nfn test_example() {\n    assert(2 + 2 == 4)\n}\n")
    };
    create().map_err(|e| (4, format!("cannot create project: {e}")))?;
    Ok(0)
}

fn formatted(source: &Source) -> Result<String, String> {
    let tokens = lexer::lex(&source.text).map_err(|e| e.render(source))?;
    let mut out = String::new();
    let mut indent = 0usize;
    let mut offset = 0;
    let mut index = 0;
    for raw in source.text.split_inclusive('\n') {
        offset += raw.len();
        let mut level = indent;
        let mut leading = true;
        while index < tokens.len() && tokens[index].span.start < offset {
            let token = tokens[index];
            match token.kind {
                Kind::LeftBrace => indent += 1,
                Kind::RightBrace => {
                    indent = indent.checked_sub(1).ok_or("unexpected closing brace")?;
                    if leading {
                        level = indent
                    }
                }
                _ => (),
            }
            if indent > 64 {
                return Err("excessive formatting depth".into());
            }
            leading = false;
            index += 1;
        }
        let body = raw.trim_matches([' ', '\t', '\n', '\r']);
        if !body.is_empty() {
            out.push_str(&"    ".repeat(level));
            out.push_str(body);
        }
        if raw.ends_with("\r\n") {
            out.push_str("\r\n")
        } else if raw.ends_with('\n') {
            out.push('\n')
        }
    }
    if indent != 0 {
        return Err("unclosed brace".into());
    }
    let after = lexer::lex(&out).map_err(|_| "format would change source")?;
    if !tokens
        .iter()
        .map(|t| (&t.kind, t.text))
        .eq(after.iter().map(|t| (&t.kind, t.text)))
    {
        return Err("format would change tokens".into());
    }
    Ok(out)
}

pub fn format(path: &Path, check: bool) -> Result<i32, (i32, String)> {
    let src = Source::read(path).map_err(|e| (1, e.rendered))?;
    let data = formatted(&src).map_err(|e| (1, e))?;
    if data != src.text {
        if check {
            return Err((1, format!("{} requires formatting", src.name)));
        }
        if data.len() > 131072 {
            return Err((1, "formatted source exceeds file size limit".into()));
        }
        // Replacing the link itself would silently detach it from the source.
        let target = path
            .canonicalize()
            .map_err(|e| (4, format!("cannot resolve source: {e}")))?;
        let path = target.as_path();
        let dir = path.parent().unwrap_or(Path::new("."));
        let temp = crate::native::Temp::new(dir).map_err(|e| (4, e))?;
        let file = temp.0.join("formatted.ulg");
        fs::write(&file, data)
            .and_then(|()| fs::set_permissions(&file, fs::metadata(path)?.permissions()))
            .and_then(|()| fs::rename(file, path))
            .map_err(|e| (4, format!("cannot format file: {e}")))?;
    }
    Ok(0)
}
fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0}'..='\u{1f}' => out.push_str(&format!("\\u{:04x}", c as u32)),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}
fn location_json(location: &Location, message: &str) -> String {
    format!(
        r#""file":{},"line":{},"column":{},"end_line":{},"end_column":{},"message":{}"#,
        quote(&location.file),
        location.start.line,
        location.start.column,
        location.end.line,
        location.end.column,
        quote(message)
    )
}
pub fn json(report: &Report) -> String {
    let related = report
        .related
        .as_ref()
        .map(|(loc, label)| format!("{{{}}}", location_json(loc, label)))
        .unwrap_or_default();
    format!(
        r#"{{{},"code":{},"related":[{}],"diagnostic":{}}}"#,
        location_json(&report.primary, &report.message),
        quote(report.code),
        related,
        quote(&report.rendered)
    )
}

#[test]
fn json_preserves_embedded_error_words_and_windows_paths() {
    let s = json(&Report::point(
        r"C:\a E123 file.ulg",
        3,
        7,
        "E104",
        "unknown name Err",
    ));
    assert!(s.contains(r#""code":"E104""#));
    assert!(s.contains(r#""file":"C:\\a E123 file.ulg""#));
    assert!(s.contains(r#""message":"unknown name Err""#));
}
