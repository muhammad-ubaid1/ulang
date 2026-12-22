use crate::diagnostic::Report;
use crate::span::{Position, Span};
use std::{fs::File, io::Read, path::Path};

const MAX_BYTES: usize = 128 * 1024;

pub struct Source {
    pub name: String,
    pub text: String,
    lines: Vec<usize>,
    pub units: Vec<(usize, String)>,
}

impl Source {
    pub fn display_path(path: &Path) -> String {
        let mut name = String::new();
        for c in path.to_string_lossy().chars() {
            if c.is_control() {
                name.extend(c.escape_debug());
            } else {
                name.push(c);
            }
        }
        name
    }
    pub fn read(path: &Path) -> Result<Self, Box<Report>> {
        let name = Self::display_path(path);
        let mut bytes = Vec::new();
        File::open(path)
            .and_then(|file| file.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes))
            .map_err(|e| Report::point(&name, 1, 1, "E100", format!("cannot read source: {e}")))?;
        if bytes.len() > MAX_BYTES {
            return Err(Report::point(
                &name,
                1,
                1,
                "E110",
                format!("input exceeds {MAX_BYTES} bytes"),
            ));
        }
        let text = String::from_utf8(bytes).map_err(|error| {
            let prefix = &error.as_bytes()[..error.utf8_error().valid_up_to()];
            let valid = Self::new(name.clone(), String::from_utf8_lossy(prefix).into_owned());
            let pos = valid.position(prefix.len());
            Report::point(
                &name,
                pos.line,
                pos.column,
                "E100",
                format!("invalid UTF-8 at byte {}", prefix.len()),
            )
        })?;
        Ok(Self::new(name, text))
    }
    pub fn new(name: String, text: String) -> Self {
        let mut lines = vec![0];
        lines.extend(text.match_indices('\n').map(|(i, _)| i + 1));
        Self {
            units: vec![(1, name.clone())],
            name,
            text,
            lines,
        }
    }
    pub fn combined(text: String, files: Vec<(usize, String)>) -> Self {
        let mut src = Self::new(files[0].1.clone(), text);
        src.units = files
            .into_iter()
            .map(|(offset, name)| (src.position(offset).line, name))
            .collect();
        src
    }
    pub fn slice(&self, span: Span) -> &str {
        &self.text[span.start..span.end]
    }
    pub fn position(&self, offset: usize) -> Position {
        let line = self.lines.partition_point(|start| *start <= offset);
        let column = self.text[self.lines[line - 1]..offset].chars().count() + 1;
        Position { line, column }
    }
    pub fn file_position(&self, offset: usize) -> (&str, Position) {
        let Position { line, column } = self.position(offset);
        let (start, name) =
            &self.units[self.units.partition_point(|(start, _)| *start <= line) - 1];
        (
            name,
            Position {
                line: line - start + 1,
                column,
            },
        )
    }
    pub fn location(&self, offset: usize) -> String {
        let (name, Position { line, column }) = self.file_position(offset);
        format!("{name}:{line}:{column}")
    }
    pub fn line(&self, line: usize) -> &str {
        let end = self.lines.get(line).copied().unwrap_or(self.text.len());
        self.text[self.lines[line - 1]..end].trim_end_matches(['\r', '\n'])
    }
}

#[test]
fn scalar_columns_crlf_tabs_and_eof() {
    let s = Source::new("a".into(), "π\tb\r\n☃".into());
    assert_eq!(s.location(3), "a:1:3");
    assert_eq!(s.location(6), "a:2:1");
    assert_eq!(s.location(9), "a:2:2");
    assert_eq!(s.line(1), "π\tb");
}
