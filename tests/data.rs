use std::process::Command;

#[test]
fn copy_independence() {
    for mode in ["interpret", "run"] {
        let result = Command::new(env!("CARGO_BIN_EXE_ulang"))
            .args([mode, "examples/copy.ulg"])
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(0), "{result:?}");
        assert_eq!(result.stdout, b"10\n99\n");
        assert!(result.stderr.is_empty());
    }
}

#[test]
fn independent_algorithm_outputs() {
    for (example, expected) in [
        ("binary_search", "3\n-1\n-1\n"),
        ("matrix", "58\n64\n139\n154\n"),
        ("stack", "3\n2\n1\ntrue\n"),
        ("circular_queue", "1\n2\n3\n4\n-1\n"),
        ("graph", "0\n1\n2\n3\n4\n"),
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_ulang"))
            .args(["interpret", &format!("examples/{example}.ulg")])
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(0), "{result:?}");
        assert_eq!(result.stdout, expected.as_bytes(), "{example}");
        assert!(result.stderr.is_empty());
    }
}
