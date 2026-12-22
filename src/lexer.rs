use crate::{
    diagnostic::{Error, Result},
    span::Span,
    token::{Kind, Token},
};

pub(crate) fn word(text: &str) -> Kind {
    match text {
        "fn" => Kind::Fn,
        "let" => Kind::Let,
        "print" => Kind::Print,
        "true" => Kind::True,
        "false" => Kind::False,
        "var" | "const" | "struct" | "enum" | "match" | "if" | "else" | "while" | "for" | "in"
        | "break" | "continue" | "return" | "import" | "pub" => Kind::Reserved,
        _ => Kind::Ident,
    }
}
pub fn lex(mut tail: &str) -> Result<Vec<Token<'_>>> {
    let mut tokens = Vec::new();
    let len = tail.len();
    while let Some(c) = tail.chars().next() {
        let start = len - tail.len();
        let mut size = c.len_utf8();
        let kind = match c {
            '/' if tail.starts_with("//") => {
                tail = &tail[tail.find('\n').unwrap_or(tail.len())..];
                continue;
            }
            ' ' | '\t' => {
                tail = &tail[1..];
                continue;
            }
            '\r' if tail.starts_with("\r\n") => {
                tail = &tail[1..];
                continue;
            }
            '\n' => Kind::Newline,
            '"' => {
                size = crate::literal::quoted_len(tail, start)?;
                Kind::Text
            }
            'b' if tail.starts_with("b\"") => {
                size = 1 + crate::literal::quoted_len(&tail[1..], start + 1)?;
                Kind::Bytes
            }
            '[' => Kind::Bracket,
            ']' => Kind::EndBracket,
            '.' if tail.starts_with("..") => {
                size = 2;
                Kind::Range
            }
            '.' => Kind::Dot,
            'a'..='z' | 'A'..='Z' | '_' | '0'..='9' => {
                size = tail
                    .bytes()
                    .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
                    .count();
                let text = &tail[..size];
                if c.is_ascii_digit() {
                    let digits = text.trim_end_matches(|c: char| c.is_ascii_digit());
                    let suffix = digits.strip_suffix(['i', 'u']).map(|s| &text[s.len()..]);
                    let number = suffix.map_or(text, |s| &text[..text.len() - s.len()]);
                    if number.ends_with('_')
                        || number.contains("__")
                        || number.bytes().any(|b| b.is_ascii_alphabetic())
                        || suffix.is_some_and(|s| crate::numeric::Number::parse(s).is_none())
                    {
                        return Err(Error::at(
                            Span::new(start, start + size),
                            "E104",
                            "expected decimal digits with single underscores between digits",
                        ));
                    }
                    if suffix.is_some() {
                        Kind::Fixed
                    } else if tail.as_bytes().get(size) == Some(&b'.')
                        && tail
                            .as_bytes()
                            .get(size + 1)
                            .is_some_and(u8::is_ascii_digit)
                        && !tokens.last().is_some_and(|t: &Token| t.kind == Kind::Dot)
                    {
                        size += 1;
                        size += tail[size..]
                            .bytes()
                            .take_while(|b| b.is_ascii_digit())
                            .count();
                        Kind::Float
                    } else {
                        Kind::Integer
                    }
                } else {
                    word(text)
                }
            }
            '=' | '!' | '<' | '>' if tail.as_bytes().get(1) == Some(&b'=') => {
                size = 2;
                Kind::Operator
            }
            '-' if tail.starts_with("->") => {
                size = 2;
                Kind::Arrow
            }
            '&' if tail.starts_with("&&") => {
                size = 2;
                Kind::Operator
            }
            '|' if tail.starts_with("||") => {
                size = 2;
                Kind::Operator
            }
            ',' => Kind::Comma,
            ':' => Kind::Colon,
            '!' | '+' | '-' | '*' | '/' | '%' | '<' | '>' => Kind::Operator,
            '?' => Kind::Question,
            '=' if tail.starts_with("=>") => {
                size = 2;
                Kind::FatArrow
            }
            '=' => Kind::Assign,
            '(' => Kind::Open,
            ')' => Kind::Close,
            '{' => Kind::LeftBrace,
            '}' => Kind::RightBrace,
            ';' => Kind::Semicolon,
            _ => {
                return Err(Error::at(
                    Span::new(start, start + size),
                    "E104",
                    "unexpected character: use ASCII identifiers and supported operators",
                ))
            }
        };
        let span = Span::new(start, start + size);
        if tokens.len() >= 8191 {
            return Err(Error::at(
                span,
                "E111",
                "token limit exceeded (8192 including EOF)",
            ));
        }
        tokens.push(Token {
            kind,
            text: &tail[..size],
            symbol: &tail[..size],
            span,
        });
        tail = &tail[size..];
    }
    tokens.push(Token {
        kind: Kind::Eof,
        text: "",
        symbol: "",
        span: Span::new(len, len),
    });
    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tokens_and_offsets() {
        let tokens = lex("a<=2//x\r\n").unwrap();
        assert_eq!(
            tokens
                .iter()
                .map(|t| (t.text, t.span.start))
                .collect::<Vec<_>>(),
            vec![("a", 0), ("<=", 1), ("2", 3), ("\n", 8), ("", 9)]
        );
        assert_eq!(tokens[1].span, Span::new(1, 3));
        assert_eq!(tokens[1].kind, Kind::Operator);
    }
    #[test]
    fn longest_match_and_reserved_words() {
        use Kind::*;
        let tokens = lex("let a_1=5_0!=1//π\nif true == false").unwrap();
        assert_eq!(
            tokens.iter().map(|t| t.kind).collect::<Vec<_>>(),
            [
                Let, Ident, Assign, Integer, Operator, Integer, Newline, Reserved, True, Operator,
                False, Eof
            ]
        );
    }
    #[test]
    fn malformed_numbers() {
        for n in ["0a", "0x10", "1_", "2__3", "4_5z"] {
            assert_eq!(lex(n).unwrap_err().span, Span::new(0, n.len()));
        }
    }
}

#[test]
fn function_and_logic_tokens() {
    use Kind::*;
    let tokens = lex("x:Int->Bool,!a!=b&&c||d").unwrap();
    assert_eq!(
        tokens.iter().map(|t| t.kind).collect::<Vec<_>>(),
        [
            Ident, Colon, Ident, Arrow, Ident, Comma, Operator, Ident, Operator, Ident, Operator,
            Ident, Operator, Ident, Eof
        ]
    );
    for (index, text, offset) in [(3, "->", 5), (8, "!=", 14), (10, "&&", 17), (12, "||", 20)] {
        assert_eq!(tokens[index].text, text);
        assert_eq!(tokens[index].span, Span::new(offset, offset + 2));
    }
}

#[test]
fn bracket_range_dot_and_quoted_comment() {
    let tokens = lex(r#"["π//",b"A"][0..1].len()"#).unwrap();
    assert_eq!(tokens[1].span, Span::new(1, 7));
    assert_eq!(tokens[1].kind, Kind::Text);
    assert_eq!(tokens[3].kind, Kind::Bytes);
    assert_eq!(tokens[7].kind, Kind::Range);
    assert_eq!(tokens[10].kind, Kind::Dot);
}
