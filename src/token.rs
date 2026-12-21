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
    Integer,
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
    Invalid,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token<'s> {
    pub kind: Kind,
    pub text: &'s str,
    pub span: Span,
}
