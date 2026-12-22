"""Prove that the independent oracle detects broken native arithmetic."""
from pathlib import Path
import os
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
SUFFIX = ".exe" if os.name == "nt" else ""


def run(folder, *argv, check=True):
    return subprocess.run(argv, capture_output=True, check=check, cwd=folder, timeout=180)


def main():
    if not __debug__ or os.environ.get("PYTHONOPTIMIZE"):
        raise SystemExit("Python assertions must be enabled")
    (ROOT / "target").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=ROOT / "target", prefix="fault-") as tmp:
        folder = Path(tmp)
        for name in ["Cargo.toml", "Cargo.lock"]:
            shutil.copyfile(ROOT / name, folder / name)
        shutil.copytree(ROOT / "src", folder / "src")
        emitter = folder / "src" / "emitter.rs"
        original = emitter.read_text(encoding="utf-8")
        marker = 'Add => "add",'
        if original.count(marker) != 1:
            raise SystemExit("update the fault location in the native emitter")
        tool = folder / "out" / "debug" / ("ulang" + SUFFIX)
        hello = ROOT / "examples" / "hello.ulg"
        oracle = ROOT / "tests" / "oracle.py"
        for broken in (False, True):
            if broken:
                emitter.write_text(original.replace(marker, 'Add => "sub",'), encoding="utf-8")
            # A private target directory keeps both builds out of the checkout's
            # compiler paths even when verify.py sets CARGO_TARGET_DIR.
            subprocess.run(["cargo", "build", "--offline", "--locked", "--target-dir", "out"],
                           cwd=folder, check=True, timeout=240)
            for mode in ("interpret", "run"):
                p = run(folder, tool, mode, hello)
                want = b"-10\nfalse\n" if broken and mode == "run" else b"14\ntrue\n"
                if p.stdout != want or p.stderr:
                    raise SystemExit(f"unexpected {mode} result during fault check: {p!r}")
            p = run(folder, sys.executable, oracle, tool, check=False)
            if broken:
                if (p.returncode != 1 or b"AssertionError" not in p.stderr
                        or b"assert execute(binary) == expected" not in p.stderr):
                    raise SystemExit(f"missing expected native oracle failure: {p!r}")
            elif p.returncode or b"128 expressions passed" not in p.stdout:
                raise SystemExit(f"clean control failed: {p!r}")
    print("Fault check passed: clean oracle passed, native add-to-subtract fault detected")


if __name__ == "__main__":
    main()
