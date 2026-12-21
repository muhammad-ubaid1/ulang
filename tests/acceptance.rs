use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};
struct Case(PathBuf);
impl Case {
    fn new(text: impl AsRef<[u8]>) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = env::temp_dir().join(format!(
            "ULang suite {} {}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("test file.ulg"), text).unwrap();
        Self(dir)
    }
    fn invoke(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_ulang"))
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap()
    }
    fn binary(&self) -> PathBuf {
        self.0.join(format!("my app{}", env::consts::EXE_SUFFIX))
    }
    fn execute(&self, flags: &[&str]) -> Output {
        let mut args = vec!["build", "test file.ulg", "-o", "my app"];
        args.extend(flags);
        expect(self.invoke(&args), 0, "", "");
        Command::new(self.binary())
            .current_dir(&self.0)
            .env_clear()
            .output()
            .unwrap()
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn expect(out: Output, code: i32, stdout: &str, stderr: &str) {
    assert_eq!(out.status.code(), Some(code), "{out:?}");
    assert_eq!(out.stdout, stdout.as_bytes(), "{out:?}");
    assert_eq!(out.stderr, stderr.as_bytes(), "{out:?}");
}
fn all_engines(source: &str, code: i32, stdout: &str, stderr: &str) {
    let case = Case::new(source);
    expect(case.invoke(&["check", "test file.ulg"]), 0, "", "");
    expect(
        case.invoke(&["interpret", "test file.ulg"]),
        code,
        stdout,
        stderr,
    );
    for flags in [&[][..], &["--release"]] {
        expect(case.execute(flags), code, stdout, stderr);
    }
}
#[test]
fn exact_hello() {
    all_engines(include_str!("../examples/hello.ulg"), 0, "14\ntrue\n", "");
}
#[test]
fn values_and_operators() {
    all_engines("fn main(){ // π\r\n let type = -9_223_372_036_854_775_808
    let v0=9223372036854775807; let _ok = type < v0
    print(type);print(v0);print(8-3-2);print(8/4/2)
    print(-7/3);print(-7%3);print(7%-3);print(-(-5)*2)
    print(2 +\n3*4);print((2+3)*4);print(3\n >= 3)
    print(_ok); print(false == false); print(true != true)
    print(1>2);print(1<=2);print((1<2)==(2!=3))
    }",0,"-9223372036854775808\n9223372036854775807\n3\n1\n-2\n-1\n1\n10\n14\n20\ntrue\ntrue\ntrue\nfalse\nfalse\ntrue\ntrue\n","");
}
#[test]
fn trap_order_and_flush() {
    all_engines(
        "fn main(){print(false)\r\n\tlet x=(2%0)+(9223372036854775807+1);print(2)}",
        3,
        "false\n",
        "test file.ulg:2:10 R002 zero divisor\n",
    );
}
#[test]
fn unused_overflows() {
    for (expr, col) in [
        ("-9223372036854775808-1", 27),
        ("3037000500*3037000500", 17),
        ("--9223372036854775808", 7),
    ] {
        all_engines(
            &format!("fn main(){{\nlet x={expr}\n}}"),
            3,
            "",
            &format!("test file.ulg:2:{col} R001 overflow\n"),
        );
    }
}
#[test]
fn invalid_programs_never_build() {
    for (input, at) in [
        ("", "1:1 E101"),
        ("fn other(){}", "1:4 E101"),
        ("fn main(){} fn main(){}", "1:13 E109"),
        ("fn main(){\n\tprint(x)}", "2:8 E104"),
        ("fn main(){let x=x}", "1:17 E104"),
        ("fn main(){let x=1;let x=2}", "1:23 E203"),
        ("fn main(){print(true+1)}", "1:21 E202"),
        ("fn main(){print(-false)}", "1:17 E201"),
        ("fn main(){print(1==true)}", "1:18 E202"),
        ("fn main(){print(false<true)}", "1:22 E202"),
        ("fn main(){print(2<3==true)}", "1:20 E105"),
        ("fn main(){print(1_)}", "1:17 E104"),
        ("fn main(){print(-9223372036854775809)}", "1:18 E103"),
        ("fn main(){let x=1 print(x)}", "1:19 E108"),
        ("fn main(){let x=1\nx=2}", "2:1 E107"),
        ("fn main(){print(1)\n", "2:1 E107"),
        ("fn main(){print(1,2)}", "1:18 E101"),
        ("fn main(){let a=1\n+2}", "2:1 E107"),
        ("fn main(){print(1);print(π)}", "1:26 E104"),
    ] {
        let c = Case::new(input);
        let out = c.invoke(&["build", "test file.ulg", "-o", "my app"]);
        assert_eq!(out.status.code(), Some(1), "{input} {out:?}");
        assert!(out.stdout.is_empty() && !c.binary().exists());
        let diagnostic = String::from_utf8(out.stderr).unwrap();
        assert!(
            diagnostic.starts_with(&format!("test file.ulg:{at} ")),
            "{input}: {diagnostic}"
        );
        assert!(diagnostic.contains('^'), "{diagnostic}");
    }
}
#[test]
fn related_locations_and_types() {
    for (text, detail) in [
        ("let x=1;let x=2", "first declared at test file.ulg:1:15"),
        ("print(1 == false)", "expected Int, found Bool"),
    ] {
        let c = Case::new(format!("fn main(){{{text}}}"));
        let out = c.invoke(&["check", "test file.ulg"]);
        assert_eq!(out.status.code(), Some(1));
        assert!(String::from_utf8(out.stderr).unwrap().contains(detail));
    }
}
#[test]
fn invalid_bytes_and_limits() {
    for (bytes, detail) in [
        (b"// \xcf\x80\xff".to_vec(), "1:5 E100"),
        (vec![b' '; 131073], "1:1 E110"),
        (vec![b'+'; 8192], "1:8192 E111"),
    ] {
        let c = Case::new(bytes);
        let out = c.invoke(&["check", "test file.ulg"]);
        assert_eq!(out.status.code(), Some(1));
        assert!(String::from_utf8(out.stderr)
            .unwrap()
            .starts_with(&format!("test file.ulg:{detail} ")));
    }
}
#[test]
fn output_safety_and_backend_failure() {
    let c = Case::new("fn main(){}");
    for args in [
        &["build", "test file.ulg", "-o", "test file.ulg"][..],
        &["run"],
        &["build", "test file.ulg"],
        &["run", "test file.ulg", "--bogus"],
    ] {
        assert_eq!(c.invoke(args).status.code(), Some(2));
    }
    fs::write(c.binary(), "old").unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_ulang"))
        .current_dir(&c.0)
        .env("PATH", &c.0)
        .args(["build", "test file.ulg", "-o", "my app"])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(4), "{result:?}");
    assert!(String::from_utf8(result.stderr).unwrap().contains("rustc"));
    assert_eq!(fs::read(c.binary()).unwrap(), b"old");
    assert_eq!(fs::read_dir(&c.0).unwrap().count(), 2);
}
#[test]
fn emit_without_running() {
    let c = Case::new("fn main(){let unsafe=4;print(unsafe/0)}");
    expect(
        c.invoke(&[
            "build",
            "test file.ulg",
            "-o",
            "my app",
            "--emit-rust",
            "debug.rs",
        ]),
        0,
        "",
        "",
    );
    let rust = fs::read_to_string(c.0.join(Path::new("debug.rs"))).unwrap();
    assert!(rust.contains("checked_div") && !rust.contains("let unsafe"));
    assert!(c.binary().is_file());
}

#[test]
fn path_in_trap_is_exact() {
    let c = Case::new("fn main(){print(1/0)}");
    let name = "U's {demo}.ulg";
    fs::rename(c.0.join("test file.ulg"), c.0.join(name)).unwrap();
    for mode in ["interpret", "run"] {
        expect(
            c.invoke(&[mode, name]),
            3,
            "",
            "U's {demo}.ulg:1:18 R002 zero divisor\n",
        );
    }
}
#[test]
fn diagnostics_have_exact_spans() {
    let c = Case::new("fn main(){\r\n\tprint(missing)\r\n}");
    expect(c.invoke(&["check","test file.ulg"]),1,"",
        "test file.ulg:2:8 E104 unknown variable: declare it with let before use\n  |  print(missing)\n  |        ^^^^^^^\n");
}
#[test]
fn failure_cannot_replace_artifacts() {
    let c = Case::new("fn main(){print(0==true)}");
    fs::write(c.binary(), "existing").unwrap();
    let result = c.invoke(&[
        "build",
        "test file.ulg",
        "-o",
        "my app",
        "--emit-rust",
        "debug.rs",
    ]);
    assert_eq!(result.status.code(), Some(1));
    assert_eq!(fs::read(c.binary()).unwrap(), b"existing");
    assert!(!c.0.join("debug.rs").exists());
    for path in ["./test file.ulg", "./app.exe"] {
        assert_eq!(
            c.invoke(&[
                "build",
                "test file.ulg",
                "-o",
                "app.exe",
                "--emit-rust",
                path
            ])
            .status
            .code(),
            Some(2)
        );
    }
}

#[test]
fn check_and_interpret_need_no_backend() {
    let c = Case::new("fn main(){print(42)}");
    for (mode, expected) in [("check", ""), ("interpret", "42\n")] {
        let out = Command::new(env!("CARGO_BIN_EXE_ulang"))
            .current_dir(&c.0)
            .env("PATH", &c.0)
            .args([mode, "test file.ulg"])
            .output()
            .unwrap();
        expect(out, 0, expected, "");
    }
    assert_eq!(fs::read_dir(&c.0).unwrap().count(), 1);
}
