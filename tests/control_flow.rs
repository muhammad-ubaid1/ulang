use std::process::Command;

#[test]
fn algorithms_and_loops_in_both_engines() {
    for (file, expected) in [
        ("examples/algorithms.ulg", "720\n21\ntrue\nfalse\n"),
        ("examples/loops.ulg", "25\nfalse\n"),
    ] {
        for mode in ["interpret", "run"] {
            let out = Command::new(env!("CARGO_BIN_EXE_ulang"))
                .args([mode, file])
                .output()
                .unwrap();
            assert_eq!(out.status.code(), Some(0), "{out:?}");
            assert_eq!(out.stdout, expected.as_bytes());
            assert!(out.stderr.is_empty());
        }
    }
}
