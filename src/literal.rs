//! Decode into bytes first to preserve embedded NUL and arbitrary byte escapes.
use crate::{
    diagnostic::{Error, Result},
    span::Span,
};

pub fn quoted_len(text: &str, start: usize) -> Result<usize> {
    let mut escape = false;
    for (offset, c) in text.char_indices().skip(1) {
        if matches!(c, '\r' | '\n') {
            break;
        }
        if !escape && c == '"' {
            return Ok(offset + 1);
        }
        escape = !escape && c == '\\';
    }
    Err(Error::at(
        Span::new(start, start + 1),
        "E112",
        "unterminated string literal",
    ))
}

pub fn decode(text: &str, span: Span, bytes: bool) -> Result<Vec<u8>> {
    let first = if bytes { 2 } else { 1 };
    let mut chars = text[first..text.len() - 1].char_indices();
    let mut output = Vec::new();
    while let Some((i, c)) = chars.next() {
        let escape = span.start + first + i;
        let invalid = || {
            Error::at(
                Span::new(escape, escape + 1),
                "E112",
                "invalid escape or Unicode scalar",
            )
        };
        let c = if c == '\\' {
            match chars.next().ok_or_else(invalid)?.1 {
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                '0' => '\0',
                '"' => '"',
                '\\' => '\\',
                'x' if bytes => {
                    let mut value = 0;
                    for _ in 0..2 {
                        let digit = chars
                            .next()
                            .and_then(|(_, c)| c.to_digit(16))
                            .ok_or_else(invalid)?;
                        value = value * 16 + digit;
                    }
                    output.push(value as u8);
                    continue;
                }
                'u' => {
                    if chars.next().map(|(_, c)| c) != Some('{') {
                        return Err(invalid());
                    }
                    let mut n = 0;
                    let mut digits = 0;
                    loop {
                        let (_, d) = chars.next().ok_or_else(invalid)?;
                        if d == '}' && digits > 0 {
                            break;
                        }
                        if digits >= 6 {
                            return Err(invalid());
                        }
                        n = n * 16 + d.to_digit(16).ok_or_else(invalid)?;
                        digits += 1;
                    }
                    char::from_u32(n).ok_or_else(invalid)?
                }
                _ => return Err(invalid()),
            }
        } else {
            c
        };
        output.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unicode_nul_and_raw_bytes() {
        let s = r#""π\0\u{1F600}\\\"""#;
        assert_eq!(
            decode(s, Span::new(0, s.len()), false).unwrap(),
            "π\0😀\\\"".as_bytes()
        );
        let b = r#"b"\x00\xff""#;
        assert_eq!(decode(b, Span::new(0, b.len()), true).unwrap(), [0, 255]);
    }
    #[test]
    fn escape_span_after_multibyte_char() {
        let s = r#""π\u{DFFF}""#;
        let err = decode(s, Span::new(4, 4 + s.len()), false).unwrap_err();
        assert_eq!(err.code, "E112");
        assert_eq!(err.span, Span::new(7, 8));
    }
}
