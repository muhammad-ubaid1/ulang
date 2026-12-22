//! Standard input and conversion primitives used by both runtimes.
use std::io::BufRead;

pub fn arguments(
    args: impl Iterator<Item = std::ffi::OsString>,
) -> Result<Vec<String>, &'static str> {
    args.map(|s| {
        s.into_string()
            .map_err(|_| "ARG001 invalid Unicode program argument")
    })
    .collect()
}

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

fn file_error(e: std::io::Error) -> String {
    match e.kind() {
        std::io::ErrorKind::NotFound => "file not found",
        std::io::ErrorKind::PermissionDenied => "permission denied",
        std::io::ErrorKind::InvalidData => "invalid UTF-8",
        _ => "file error",
    }
    .into()
}
pub fn read_text(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(file_error)
}
pub fn write_text(path: &str, s: &str) -> Result<bool, String> {
    crate::replace::replace(std::path::Path::new(path), s.as_bytes())
        .map(|_| true)
        .map_err(file_error)
}
pub fn join(a: &str, b: &str) -> String {
    std::path::Path::new(a)
        .join(b)
        .into_os_string()
        .into_string()
        .expect("joining Unicode components preserves Unicode")
}
pub fn env(name: &str) -> Option<String> {
    if name.is_empty() || name.contains(['=', '\0']) {
        return None;
    }
    std::env::var(name).ok()
}
pub fn time() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}
pub fn random(seed: i64) -> i64 {
    seed.wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407)
}
