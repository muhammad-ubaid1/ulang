use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

pub(crate) struct Temp(pub PathBuf);
impl Temp {
    pub(crate) fn new(root: &Path) -> Result<Self, String> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        // Absolute paths also prevent rustc from parsing a directory name as a flag or @file.
        let root = env::current_dir()
            .map_err(|e| format!("cannot locate current directory: {e}"))?
            .join(root);
        let path = root.join(format!(".ulang-{}-{nanos}", std::process::id()));
        let builder = fs::DirBuilder::new();
        #[cfg(unix)]
        let builder = {
            use std::os::unix::fs::DirBuilderExt;
            let mut builder = builder;
            builder.mode(0o700);
            builder
        };
        builder
            .create(&path)
            .map_err(|e| format!("cannot create build directory in {}: {e}", root.display()))?;
        Ok(Self(path))
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn publish(from: &Path, to: &Path) -> Result<(), String> {
    fs::rename(from, to).map_err(|e| format!("cannot write {}: {e}", to.display()))
}
fn parent(path: &Path) -> &Path {
    path.parent().unwrap_or(Path::new("."))
}

pub fn compile(
    rust: &str,
    out: Option<&Path>,
    release: bool,
    emit: Option<&Path>,
    args: &[String],
) -> Result<i32, String> {
    for path in out.into_iter().chain(emit) {
        crate::replace::destination(path)
            .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    }
    let root = out
        .map(parent)
        .map(Path::to_owned)
        .unwrap_or_else(env::temp_dir);
    let tmp = Temp::new(&root)?;
    let src = tmp.0.join("program.rs");
    let bin = tmp.0.join(format!("program{}", env::consts::EXE_SUFFIX));
    fs::write(&src, rust).map_err(|e| format!("cannot stage generated Rust: {e}"))?;
    let mut cmd = Command::new("rustc");
    cmd.arg("--edition=2021").arg(&src).arg("-o").arg(&bin);
    if release {
        cmd.arg("-O");
    }
    let result = cmd
        .output()
        .map_err(|e| format!("cannot launch rustc: {e}. Install stable Rust and check PATH."))?;
    if !result.status.success() {
        let diagnostic = String::from_utf8_lossy(&result.stderr);
        let hint = if diagnostic.contains("linker") || diagnostic.contains("linking with") {
            "link failed: install the host C linker and development libraries"
        } else {
            "internal native compilation error: check rustc, disk space and linker, then report the failure"
        };
        return Err(format!("{hint} ({})", result.status));
    }
    if let Some(path) = emit {
        crate::replace::replace(path, rust.as_bytes())
            .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    }
    if let Some(path) = out {
        publish(&bin, path)?;
        Ok(0)
    } else {
        let status = Command::new(&bin)
            .args(args)
            .status()
            .map_err(|e| format!("cannot execute native program: {e}"))?;
        match status.code() {
            Some(code @ (0 | 3 | 4)) => Ok(code),
            _ => Err(format!("native program terminated unexpectedly ({status})")),
        }
    }
}

#[test]
fn private_directory_cleanup() {
    let temp = Temp::new(&env::temp_dir()).unwrap();
    let path = temp.0.clone();
    assert!(path.is_dir());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o700
        );
    }
    fs::write(path.join("staged file"), "test").unwrap();
    drop(temp);
    assert!(!path.exists());
}
