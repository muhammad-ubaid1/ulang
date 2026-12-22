use crate::{source::Source, span::Span};

#[derive(Debug)]
pub struct Error {
    pub code: &'static str,
    pub span: Span,
    message: String,
    related: Option<(Span, &'static str)>,
}
pub type Result<T> = std::result::Result<T, Error>;

/// Locations own their file names so diagnostics survive project loading.
#[derive(Debug)]
pub struct Location {
    pub file: String,
    pub start: crate::span::Position,
    pub end: crate::span::Position,
}
impl Location {
    fn from_span(source: &Source, span: Span) -> Self {
        let (file, start) = source.file_position(span.start);
        let (_, end) = source.file_position(span.end);
        Self {
            file: file.into(),
            start,
            end,
        }
    }
}

#[derive(Debug)]
pub struct Report {
    pub primary: Location,
    pub code: &'static str,
    pub message: String,
    pub related: Option<(Location, &'static str)>,
    pub rendered: String,
}
impl Report {
    pub fn point(
        file: &str,
        line: usize,
        column: usize,
        code: &'static str,
        message: impl Into<String>,
    ) -> Box<Self> {
        let start = crate::span::Position { line, column };
        let message = message.into();
        Box::new(Self {
            primary: Location {
                file: file.into(),
                start,
                end: start,
            },
            code,
            rendered: format!("{file}:{line}:{column} {code} {message}"),
            message,
            related: None,
        })
    }
}

impl Error {
    pub fn report(self, source: &Source) -> Box<Report> {
        Box::new(Report {
            rendered: self.render(source),
            primary: Location::from_span(source, self.span),
            code: self.code,
            message: self.message,
            related: self
                .related
                .map(|(span, label)| (Location::from_span(source, span), label)),
        })
    }

    pub fn at(span: Span, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            span,
            code,
            message: message.into(),
            related: None,
        }
    }
    pub fn related(mut self, span: Span, label: &'static str) -> Self {
        self.related = Some((span, label));
        self
    }
    pub fn render(&self, source: &Source) -> String {
        let pos = source.position(self.span.start);
        let skip = pos.column.saturating_sub(61);
        let line: String = source
            .line(pos.line)
            .chars()
            .skip(skip)
            .take(120)
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect();
        let pad = pos.column - 1 - skip;
        let width = source.slice(self.span).chars().count().clamp(1, 120 - pad);
        let mut message = format!(
            "{} {} {}\n  | {line}\n  | {}{}",
            source.location(self.span.start),
            self.code,
            self.message,
            " ".repeat(pad),
            "^".repeat(width)
        );
        if let Some((span, label)) = self.related {
            message += &format!("\n  = {label} at {}", source.location(span.start));
        }
        message
    }
}
