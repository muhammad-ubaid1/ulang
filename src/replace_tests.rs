use super::*;
use crate::native::Temp;
use std::io::ErrorKind;

#[test]
fn precommit_failures_leave_exact_bytes_and_no_stage() {
    let dir = Temp::new(&std::env::temp_dir()).unwrap();
    let path = dir.0.join("saved");
    for previous in [None, Some(b"old\x00\xff")] {
        if let Some(old) = previous {
            fs::write(&path, old).unwrap();
        }
        for fault in ["partial", "full", "sync", "publish"] {
            let result = transaction(
                &path,
                |file| {
                    file.write_all(b"repl")?;
                    match fault {
                        "partial" => Err(ErrorKind::WriteZero.into()),
                        "full" => Err(ErrorKind::StorageFull.into()),
                        _ => file.write_all(b"acement"),
                    }
                },
                |file| {
                    if fault == "sync" {
                        Err(io::Error::other("sync failed"))
                    } else {
                        file.sync_all()
                    }
                },
                |_, _| {
                    assert_eq!(fault, "publish");
                    Err(ErrorKind::PermissionDenied.into())
                },
            );
            assert!(result.is_err(), "{fault}");
            assert_eq!(
                fs::read_dir(&dir.0).unwrap().count(),
                usize::from(previous.is_some())
            );
            if let Some(old) = previous {
                assert_eq!(fs::read(&path).unwrap(), old);
            }
        }
    }
}

#[test]
fn empty_and_binary_text_preserve_all_bytes() {
    let dir = Temp::new(&std::env::temp_dir()).unwrap();
    let path = dir.0.join("test");
    for text in ["", "مرحبا\0हिन्दी\n😀", ""] {
        replace(&path, text.as_bytes()).unwrap();
        assert_eq!(fs::read(&path).unwrap(), text.as_bytes());
    }
}
