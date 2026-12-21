//! Standard input and conversion primitives used by both runtimes.
use std::io::BufRead;

pub fn parse_int(s: &str) -> Result<i64, String> {
    s.trim().parse().map_err(|_| "invalid Int".into())
}

pub fn parse_bool(s: &str) -> Result<bool, String> {
    s.trim().parse().map_err(|_| "invalid Bool".into())
}

pub fn decode(data: Vec<u8>) -> Result<String, String> {
    String::from_utf8(data).map_err(|_| "invalid UTF-8".into())
}

pub fn read_line() -> Result<Option<String>, String> {
    let mut bytes = vec![];
    let n = std::io::stdin()
        .lock()
        .read_until(b'\n', &mut bytes)
        .map_err(|_| String::from("input error"))?;
    if n == 0 {
        return Ok(None);
    }
    if bytes.last() == Some(&b'\n') {
        bytes.pop();
        if bytes.last() == Some(&b'\r') {
            bytes.pop();
        }
    }
    decode(bytes).map(Some)
}
