mod front;
use front::{Ir, Op};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{exit, Command},
};
fn fail(code: i32, message: impl std::fmt::Display) -> ! {
    eprintln!("{message}");
    exit(code)
}
fn interpret(ir: &Ir) {
    let mut values: Vec<i128> = vec![];
    let mut bools = vec![];
    for &(op, ref loc) in ir {
        let mut flag = false;
        let v = match op {
            Op::Int(v) => v as i128,
            Op::Bool(b) => {
                flag = true;
                b as i128
            }
            Op::Neg(a) => -values[a],
            Op::Print(a) => {
                if bools[a] {
                    println!("{}", values[a] != 0)
                } else {
                    println!("{}", values[a])
                };
                0
            }
            Op::Bin(op, a, b) => {
                let (x, y) = (values[a], values[b]);
                match op {
                    "+" => x + y,
                    "-" => x - y,
                    "*" => x * y,
                    "/" | "%" if y == 0 => fail(3, format!("{loc} R002 zero divisor")),
                    "%" if x == i64::MIN as i128 && y == -1 => {
                        fail(3, format!("{loc} R001 overflow"))
                    }
                    "/" => x / y,
                    "%" => x % y,
                    _ => {
                        flag = true;
                        (match op {
                            "==" => x == y,
                            "!=" => x != y,
                            "<" => x < y,
                            ">" => x > y,
                            "<=" => x <= y,
                            ">=" => x >= y,
                            _ => unreachable!(),
                        }) as i128
                    }
                }
            }
        };
        if i64::try_from(v).is_err() {
            fail(3, format!("{loc} R001 overflow"))
        }
        values.push(v);
        bools.push(flag);
    }
}
fn emit(ir: &Ir) -> String {
    let mut s=String::from("#![allow(unused_variables,dead_code)]\nfn trap(m:&str)->!{eprintln!(\"{}\",m);std::process::exit(3)}\nfn main(){\n");
    for (i, (op, loc)) in ir.iter().enumerate() {
        let error = format!("{loc} R001 overflow");
        let expr = match *op {
            Op::Int(x) => format!("{x}i64"),
            Op::Bool(x) => x.to_string(),
            Op::Print(a) => {
                s += &format!("println!(\"{{}}\",v{a});\n");
                continue;
            }
            Op::Neg(a) => format!("v{a}.checked_neg().unwrap_or_else(||trap({error:?}))"),
            Op::Bin(op, a, b) => {
                if matches!(op, "/" | "%") {
                    let zero = format!("{loc} R002 zero divisor");
                    s += &format!("if v{b}==0 {{trap({zero:?})}}\n");
                }
                match op {
                    "==" | "!=" | "<" | ">" | "<=" | ">=" => format!("v{a} {op} v{b}"),
                    _ => {
                        let name = match op {
                            "+" => "add",
                            "-" => "sub",
                            "*" => "mul",
                            "/" => "div",
                            "%" => "rem",
                            _ => unreachable!(),
                        };
                        format!("v{a}.checked_{name}(v{b}).unwrap_or_else(||trap({error:?}))")
                    }
                }
            }
        };
        s += &format!("let v{i}={expr};\n");
    }
    s + "}\n"
}
struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn native(ir: &Ir, out: Option<&Path>, release: bool) -> Result<i32, String> {
    let root = out
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .unwrap_or_else(env::temp_dir);
    let dir = root.join(format!(
        ".ulang-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    let builder = fs::DirBuilder::new();
    #[cfg(unix)]
    let builder = {
        let mut builder = builder;
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
        builder
    };
    builder.create(&dir).map_err(|e| e.to_string())?;
    let tmp = Temp(dir);
    let src = tmp.0.join("program.rs");
    let bin = tmp.0.join(format!("program{}", env::consts::EXE_SUFFIX));
    fs::write(&src, emit(ir)).map_err(|e| e.to_string())?;
    let mut cmd = Command::new("rustc");
    cmd.arg(src).arg("-o").arg(&bin);
    if release {
        cmd.arg("-O");
    }
    let r = cmd.output().map_err(|e| format!("rustc: {e}"))?;
    if !r.status.success() {
        return Err(format!(
            "native compilation failed, check rustc and linker: {}",
            String::from_utf8_lossy(&r.stderr)
        ));
    }
    if let Some(path) = out {
        fs::rename(bin, path).map_err(|e| e.to_string())?;
        Ok(0)
    } else {
        Command::new(bin)
            .status()
            .map_err(|e| e.to_string())?
            .code()
            .ok_or("program terminated by signal".into())
    }
}
fn main() {
    let mut args: Vec<_> = env::args().skip(1).collect();
    if args == ["--version"] {
        println!("ulang {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    let release = args.last().is_some_and(|a| a == "--release");
    if release {
        args.pop();
    }
    let (mode, file, out) = match args.as_slice() {
        [m, f] if matches!(m.as_str(), "check" | "interpret" | "run") => (m, f, None),
        [m, f, o, p] if m == "build" && o == "-o" => (m, f, Some(Path::new(p))),
        _ => fail(
            2,
            "usage: ulang check|interpret|run FILE or ulang build FILE -o PATH [--release]",
        ),
    };
    let source = fs::read_to_string(file).unwrap_or_else(|e| fail(1, format!("{file}: {e}")));
    let ir = front::check(file, &source).unwrap_or_else(|e| fail(1, e));
    match mode.as_str() {
        "check" => (),
        "interpret" => interpret(&ir),
        _ => {
            if let Some(p) = out {
                if p.exists() && p.canonicalize().ok() == Path::new(file).canonicalize().ok() {
                    fail(2, "cannot overwrite source")
                }
            }
            exit(native(&ir, out, release).unwrap_or_else(|e| fail(4, e)))
        }
    }
}
