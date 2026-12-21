use crate::{source::Source, span::Span};

#[derive(Debug)]
pub struct Error {
    pub code: &'static str,
    pub span: Span,
    message: String,
    related: Option<(Span, &'static str)>,
}
pub type Result<T> = std::result::Result<T, Error>;

impl Error {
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
