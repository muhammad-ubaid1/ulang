use crate::{emitter, front, interpreter, native, source::Source};
use std::{
    env,
    ffi::OsString,
    io,
    path::{Path, PathBuf},
};

const USAGE: &str = "usage: ulang --version
       ulang check FILE
       ulang interpret FILE
       ulang build FILE -o OUTPUT [--release] [--emit-rust PATH]
       ulang run FILE [--release] [--emit-rust PATH]";
type Failure = (i32, String);
fn usage() -> Failure {
    (2, USAGE.into())
}

fn output_path(path: &Path) -> PathBuf {
    if cfg!(windows) && path.extension().is_none() {
        path.with_extension("exe")
    } else {
        path.to_owned()
    }
}
fn identity(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| {
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        parent
            .canonicalize()
            .unwrap_or_else(|_| parent.to_owned())
            .join(path.file_name().unwrap_or_default())
    })
}
fn conflict(a: &Path, b: &Path) -> bool {
    let (a, b) = (identity(a), identity(b));
    a == b || (cfg!(windows) && a.as_os_str().eq_ignore_ascii_case(b.as_os_str()))
}
pub fn dispatch(args: Vec<OsString>) -> Result<i32, Failure> {
    if args == ["--version"] {
        println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        return Ok(0);
    }
    if args == ["--help"] || args == ["-h"] {
        println!("{USAGE}");
        return Ok(0);
    }
    let [mode, file, flags @ ..] = args.as_slice() else {
        return Err(usage());
    };
    let mode = mode.to_str().ok_or_else(usage)?;
    if !matches!(mode, "check" | "interpret" | "build" | "run")
        || file.is_empty()
        || file.to_string_lossy().starts_with("--")
    {
        return Err(usage());
    }
    let file = Path::new(file);
    let mut out = None;
    let mut release = false;
    let mut emit = None;
    let mut flags = flags.iter();
    while let Some(flag) = flags.next() {
        let mut path = || {
            flags
                .next()
                .filter(|p| !p.is_empty() && !p.to_string_lossy().starts_with('-'))
                .map(Path::new)
                .ok_or_else(usage)
        };
        match flag.to_str() {
            Some("-o") if mode == "build" && out.is_none() => out = Some(output_path(path()?)),
            Some("--release") if !release => release = true,
            Some("--emit-rust") if matches!(mode, "build" | "run") && emit.is_none() => {
                emit = Some(path()?)
            }
            _ => return Err(usage()),
        }
    }
    if mode == "build" && out.is_none() {
        return Err(usage());
    }
    if out
        .as_deref()
        .is_some_and(|p| conflict(file, p) || emit.is_some_and(|e| conflict(p, e)))
        || emit.is_some_and(|e| conflict(file, e))
    {
        return Err((
            2,
            "source, executable and Rust export must use different paths".into(),
        ));
    }
    let source = Source::read(file).map_err(|e| (1, e))?;
    let program = front::check(&source.text).map_err(|e| (1, e.render(&source)))?;
    match mode {
        "check" => Ok(0),
        "interpret" => interpreter::interpret(&program, &source, io::stdout().lock()).map(|()| 0),
        _ => native::compile(
            &emitter::emit(&program, &source),
            out.as_deref(),
            release,
            emit,
        )
        .map_err(|e| (4, e)),
    }
}
