use crate::span::Span;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Fn,
    Let,
    Print,
    True,
    False,
    Reserved,
    Ident,
    // The project loader distinguishes references, aliases and file boundaries.
    Qualified,
    Alias,
    ModuleEnd,
    Integer,
    Float,
    Fixed,
    Text,
    Bytes,
    Bracket,
    EndBracket,
    Dot,
    Range,
    Open,
    Close,
    LeftBrace,
    RightBrace,
    Comma,
    Colon,
    Arrow,
    FatArrow,
    Question,
    Assign,
    Operator,
    Semicolon,
    Newline,
    Eof,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token<'s> {
    pub kind: Kind,
    pub text: &'s str,
    /// Name in the module namespace. Field labels and built-in types use text.
    pub symbol: &'s str,
    pub span: Span,
}
