"""Cross-platform M0–M4 verification. No network or third-party Python packages."""
from pathlib import Path
import os
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parent
SUFFIX = ".exe" if os.name == "nt" else ""
TOOL = ROOT / "target" / "release" / ("ulang" + SUFFIX)


def run(*args, timeout=300):
    print("+", *args, flush=True)
    result = subprocess.run(args, cwd=ROOT, timeout=timeout, stdout=subprocess.PIPE)
    sys.stdout.buffer.write(result.stdout)
    sys.stdout.flush()
    result.check_returncode()
    return result.stdout


def tests(*flags):
    output = run("cargo", "test", "--workspace", *flags, "--locked")
    counts = re.findall(rb"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored", output)
    if len(counts) < 5 or any(int(passed) == 0 or int(ignored) for passed, ignored in counts):
        raise SystemExit("expected unit, acceptance, compiler, control flow and data suites with no ignored tests")


def stage():
    # Disposable GitHub Actions checkout for validation. Report rustfmt edits.
    import json
    import difflib
    src = {p.as_posix():p.read_text(encoding="utf8") for p in Path("src").glob("*.rs")}
    run("cargo","fmt","--all")
    run("rustfmt","--edition","2021","src/runtime.rs")
    for path,before in src.items():
        after=Path(path).read_text(encoding="utf8")
        if before==after:
            continue
        a,b=before.splitlines(True),after.splitlines(True)
        changes=[[i,j,b[k:l]] for op,i,j,k,l in difflib.SequenceMatcher(None,a,b,autojunk=False).get_opcodes() if op!='equal']
        encoded=json.dumps(changes,ensure_ascii=True,separators=(',',':'))
        for n in range(0,len(encoded),2000):
            print("RUSTFMT",path,encoded[n:n+2000],flush=True)
    run("cargo","clippy","--workspace","--all-targets","--locked","--","-D","warnings")
    run("cargo","build","--locked")
    run(sys.executable,"tests/m5.py",ROOT/"target"/"debug"/("ulang"+SUFFIX),timeout=600)

def main():
    if not __debug__ or os.environ.get("PYTHONOPTIMIZE"):
        raise SystemExit("enable Python assertions to run the original oracle")
    os.environ["CARGO_TARGET_DIR"] = str(ROOT / "target")
    run("cargo", "fmt", "--all", "--", "--check")
    run("rustfmt", "--edition", "2021", "--check", "src/runtime.rs")
    run("cargo", "clippy", "--workspace", "--all-targets", "--locked", "--", "-D", "warnings")
    tests()
    tests("--release")
    run("cargo", "build", "--release", "--locked")
    report = run(sys.executable, "tests/oracle.py", TOOL)
    if b"128 expressions passed" not in report:
        raise SystemExit("missing oracle results")
    run(sys.executable, "tests/properties.py", TOOL, *sys.argv[1:], timeout=600)
    for profile in ("debug", "release"):
        compiler = ROOT / "target" / profile / ("ulang" + SUFFIX)
        run(sys.executable, "tests/m2.py", compiler, *sys.argv[1:], timeout=300)
        run(sys.executable, "tests/m3.py", compiler, *sys.argv[1:], timeout=600)
        run(sys.executable, "tests/m4.py", compiler, *sys.argv[1:], timeout=600)
    hello = ROOT / "target" / ("hello" + SUFFIX)
    run(TOOL, "build", "examples/hello.ulg", "-o", hello)
    if run(hello, timeout=15) != b"14\ntrue\n":
        raise SystemExit("unexpected output from standalone example")


if __name__ == "__main__":
    stage()
    main()
