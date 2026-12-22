"""Cross-platform M0–M6 verification. No network or third-party Python packages."""
from pathlib import Path
import os
import re
import shutil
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


def main():
    if not __debug__ or os.environ.get("PYTHONOPTIMIZE"):
        raise SystemExit("enable Python assertions to run the original oracle")
    os.environ["CARGO_TARGET_DIR"] = str(ROOT / "target")
    print(sys.version, sys.platform, flush=True)
    run("rustc", "-Vv")
    run("cargo", "-V")
    if os.name != "nt" and shutil.which("cc"):
        run("cc", "--version")
    run("cargo", "fmt", "--all", "--", "--check")
    run("rustfmt", "--edition", "2021", "--check", "src/runtime.rs", "benchmarks/work.rs")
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
        run(sys.executable, "tests/m5.py", compiler, *sys.argv[1:], timeout=600)
        run(sys.executable, "tests/m6.py", compiler, timeout=600)
        run(sys.executable, "tests/integrity.py", compiler, timeout=600)
        run(sys.executable, "tests/guide.py", compiler, timeout=600)
        run(sys.executable, "tests/lessons.py", compiler, timeout=600)
    run(sys.executable, "tests/handbook.py", TOOL, timeout=600)
    run(sys.executable, "tests/porting.py", TOOL, timeout=600)
    run(sys.executable, "tests/fault_injection.py", timeout=900)
    hello = ROOT / "target" / ("hello" + SUFFIX)
    run(TOOL, "build", "examples/hello.ulg", "-o", hello)
    if run(hello, timeout=15) != b"14\ntrue\n":
        raise SystemExit("unexpected output from standalone example")


if __name__ == "__main__":
    main()
