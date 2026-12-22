use crate::{emitter, interpreter, native, project, tooling};
use std::{
    env,
    ffi::OsString,
    path::{Path, PathBuf},
};

const USAGE: &str = "usage: ulang --version
       ulang new NAME
       ulang fmt FILE [--check]
       ulang test [FILE]
       ulang check FILE [--json]
       ulang interpret FILE [-- ARGS...]
       ulang build FILE -o OUTPUT [--release] [--emit-rust PATH]
       ulang run FILE [--release] [--emit-rust PATH] [-- ARGS...]";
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
    let mut args = args;
    if args == ["test"] {
        args.push(".".into())
    }
    let [mode, file, flags @ ..] = args.as_slice() else {
        return Err(usage());
    };
    let mode = mode.to_str().ok_or_else(usage)?;
    if mode == "new" && flags.is_empty() {
        return tooling::new(Path::new(file));
    }
    if mode == "fmt" && (flags.is_empty() || flags == ["--check"]) {
        return tooling::format(Path::new(file), !flags.is_empty());
    }
    if !matches!(mode, "check" | "interpret" | "build" | "run" | "test")
        || file.is_empty()
        || file.as_encoded_bytes().starts_with(b"--")
    {
        return Err(usage());
    }
    let file = Path::new(file);
    let mut out = None;
    let mut release = false;
    let mut emit = None;
    let mut json = false;
    let mut input = &[][..];
    let mut flags = flags.iter();
    while let Some(flag) = flags.next() {
        let mut path = || {
            flags
                .next()
                .filter(|p| !p.is_empty() && !p.as_encoded_bytes().starts_with(b"-"))
                .map(Path::new)
                .ok_or_else(usage)
        };
        match flag.to_str() {
            Some("--json") if !json => json = true,
            Some("--") if matches!(mode, "interpret" | "run") => {
                input = flags.as_slice();
                break;
            }
            Some("-o") if mode == "build" && out.is_none() => out = Some(output_path(path()?)),
            Some("--release") if matches!(mode, "build" | "run") && !release => release = true,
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
    let input = crate::input::arguments(input.iter().cloned()).map_err(|e| (2, e.into()))?;
    let project = project::load(file, mode == "test")
        .map_err(|e| (1, if json { tooling::json(&e) } else { e.rendered }))?;
    if project.files.iter().any(|p| {
        out.as_deref().is_some_and(|o| conflict(p, o)) || emit.is_some_and(|o| conflict(p, o))
    }) {
        return Err((2, "output conflicts with a project file".into()));
    }
    let source = project.source;
    let mut program = project.program;
    if mode == "test" {
        if project.tests.is_empty() {
            return Err((1, "no tests found".into()));
        }
        for (name, id) in project.tests {
            program.main = id;
            interpreter::interpret(&program, &source, &[])?;
            println!("ok {name}");
        }
        return Ok(0);
    }
    match mode {
        "check" => Ok(0),
        "interpret" => interpreter::interpret(&program, &source, &input).map(|()| 0),
        _ => native::compile(
            &emitter::emit(&program, &source),
            out.as_deref(),
            release,
            emit,
            &input,
        )
        .map_err(|e| (4, e)),
    }
}
