// Same implementation for the host tools, interpreter and emitted programs.
use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

struct Stage {
    path: PathBuf,
    published: bool,
}

impl Drop for Stage {
    fn drop(&mut self) {
        if !self.published {
            let _ = fs::remove_file(&self.path);
        }
    }
}

fn stage(path: &Path) -> io::Result<(Stage, File)> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let pid = std::process::id();
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    for attempt in 0..64 {
        let temp = path.with_file_name(format!(".ulang-write-{pid}-{stamp}-{attempt}"));
        if temp.as_os_str().eq_ignore_ascii_case(path.as_os_str()) {
            continue;
        }
        match options.open(&temp) {
            Ok(file) => {
                return Ok((
                    Stage {
                        path: temp,
                        published: false,
                    },
                    file,
                ))
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(ErrorKind::AlreadyExists.into())
}

#[cfg(windows)]
fn check_windows_path(path: &Path) -> io::Result<()> {
    use std::path::{Component, Prefix};
    for component in path.components() {
        match component {
            Component::Prefix(p)
                if matches!(p.kind(), Prefix::DeviceNS(_) | Prefix::Verbatim(_)) =>
            {
                return Err(ErrorKind::InvalidInput.into())
            }
            Component::Normal(name) => {
                let name = name.to_str().ok_or(ErrorKind::InvalidInput)?;
                let base = name
                    .split('.')
                    .next()
                    .unwrap_or("")
                    .trim_end()
                    .to_ascii_uppercase();
                let device = matches!(
                    base.as_str(),
                    "NUL" | "CON" | "AUX" | "PRN" | "CONIN$" | "CONOUT$"
                ) || ["LPT", "COM"].into_iter().any(|prefix| {
                    base.strip_prefix(prefix)
                        .is_some_and(|n| n.chars().count() == 1 && "0123456789¹²³".contains(n))
                });
                if device || name.contains(':') || name.ends_with([' ', '.']) {
                    return Err(ErrorKind::InvalidInput.into());
                }
            }
            _ => (),
        }
    }
    Ok(())
}

pub(crate) fn destination(path: &Path) -> io::Result<Option<Permissions>> {
    if path.file_name().is_none() {
        return Err(ErrorKind::InvalidInput.into());
    }
    #[cfg(windows)]
    check_windows_path(path)?;
    let metadata = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    if !metadata.is_file() {
        return Err(ErrorKind::InvalidInput.into());
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // Decline all reparse points, including non-symlink tags.
        if metadata.file_attributes() & 0x400 != 0 {
            return Err(ErrorKind::InvalidInput.into());
        }
    }
    if metadata.permissions().readonly() {
        return Err(ErrorKind::PermissionDenied.into());
    }
    // A writable directory alone must not bypass file write restrictions.
    OpenOptions::new().write(true).open(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // Never transfer privilege bits to a new inode.
        Ok(Some(Permissions::from_mode(
            metadata.permissions().mode() & 0o777,
        )))
    }
    #[cfg(not(unix))]
    Ok(Some(metadata.permissions()))
}

fn transaction(
    path: &Path,
    write: impl FnOnce(&mut File) -> io::Result<()>,
    sync: impl FnOnce(&File) -> io::Result<()>,
    publish: impl FnOnce(&Path, &Path) -> io::Result<()>,
) -> io::Result<()> {
    let permissions = destination(path)?;
    let (mut guard, file) = stage(path)?;
    // Drop the file before the cleanup guard, including on early return.
    let mut file = file;
    write(&mut file)?;
    file.flush()?;
    if let Some(mode) = permissions {
        file.set_permissions(mode)?;
    }
    sync(&file)?;
    drop(file);
    publish(&guard.path, path)?;
    // The old staging name is now free for reuse. Do not unlink it again.
    guard.published = true;
    Ok(())
}

pub fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    transaction(
        path,
        |f| f.write_all(bytes),
        File::sync_all,
        |a, b| fs::rename(a, b),
    )
}

#[cfg(test)]
#[path = "replace_tests.rs"]
mod tests;
