use std::{fs, process::Command};
fn run(args: &[&str], expected: i32) -> (String, String) {
    let r = Command::new(env!("CARGO_BIN_EXE_ulang"))
        .args(args)
        .output()
        .unwrap();
    let err = String::from_utf8(r.stderr).unwrap();
    assert_eq!(r.status.code(), Some(expected), "{args:?} {err}");
    (String::from_utf8(r.stdout).unwrap(), err)
}
#[test]
fn native_and_interpreted() {
    for mode in ["interpret", "run"] {
        assert_eq!(
            run(&[mode, "examples/hello.ulg"], 0),
            ("14\ntrue\n".into(), String::new())
        );
    }
}
#[test]
fn errors() {
    let file = format!("target/bad {}.ulg", std::process::id());
    for (bad, code) in [
        ("print(1 + true)", "E202"),
        ("let x=2; let x=3", "E203"),
        ("print(missing)", "E104"),
        ("print(9223372036854775808)", "E103"),
        ("print(1 < 2 < 3)", "E105"),
        ("print(1", "E101"),
        ("let if=3", "E106"),
        ("print(2__3)", "E104"),
    ] {
        fs::write(&file, format!("fn main() {{\r\n{bad}\r\n}}")).unwrap();
        let out = format!("{file}.exe");
        let (_, err) = run(&["build", &file, "-o", &out], 1);
        assert!(
            err.contains(code) && err.contains(if bad == "print(1" { ":3:1 E101" } else { ":2:" }),
            "{err}"
        );
        assert!(!std::path::Path::new(&out).exists());
    }
    fs::write(&file, "fn other() {}").unwrap();
    run(&["check", &file], 1);
    fs::remove_file(file).unwrap();
}
#[test]
fn traps() {
    let file = format!("target/traps {}.ulg", std::process::id());
    for exp in [
        "1/0",
        "1%0",
        "9223372036854775807+1",
        "-9223372036854775808/-1",
        "-9223372036854775808%-1",
        "-(-9223372036854775808)",
    ] {
        fs::write(&file, format!("fn main() {{print(7); print({exp})}}")).unwrap();
        assert_eq!(run(&["check", &file], 0).0, "");
        let expected = run(&["interpret", &file], 3);
        assert_eq!(expected.0, "7\n");
        assert!(expected
            .1
            .contains(if exp.ends_with('0') { "R002" } else { "R001" }));
        assert_eq!(run(&["run", &file], 3), expected);
        assert_eq!(run(&["run", &file, "--release"], 3), expected);
    }
    fs::remove_file(file).unwrap();
}
#[test]
fn cli() {
    run(&[], 2);
    assert!(run(&["--version"], 0).0.starts_with("ulang 0."));
}
