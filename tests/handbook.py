"""Compile the handbook listings. Independent answers include boundary cases."""
from pathlib import Path
import re
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
TOOL = Path(sys.argv[1]).resolve()
ANSWERS = {
    "bindings": "12\n14\n16\n",
    "logic": "false\ntrue\nchecked\ntrue\n",
    "prices": "65\ninvalid\n",
    "countdown": "3\n2\n1\n0\n",
    "math": "2\n-2\n-1\n4\nconversion out of range\n",
    "packet": "258\n65\nA\n",
    "slice": "10\n77\n20\n30\n",
    "orders": "pen\n3\nbook\n2\n",
    "record": "Ada\n20\n21\n",
    "choice": "absent\nzero\npositive\n",
    "generic": "Ada\nfalse\n",
    "parse": "12\ninvalid Int\nzero denominator\n",
    "input": "hello\ntrue\n42\ntrue\n",
    "file": "true\n3\n",
    "flags": "true\nfalse\n8\n",
    "algorithm": "1\n-1\n-1\n",
}


def execute(folder, command, output="", stdin=b""):
    p = subprocess.run(command, input=stdin, cwd=folder, timeout=90, capture_output=True)
    if (p.returncode, p.stdout, p.stderr) != (0, output.encode(), b""):
        raise AssertionError((command, p, output))


def check(folder):
    text = (ROOT / "docs/handbook.md").read_text(encoding="utf-8")
    listings = re.findall(r"^```ulg\n(.*?)^```$", text, re.M | re.S)
    outputs = re.findall(r"^```output\n(.*?)^```$", text, re.M | re.S)
    if len(listings) != len(ANSWERS) or len(outputs) != len(ANSWERS):
        raise AssertionError("handbook listing count changed")
    for code, displayed, (label, answer) in zip(listings, outputs, ANSWERS.items()):
        if not code.startswith("// " + label + ".ulg\n") or displayed != answer:
            raise AssertionError(f"check handbook example order and output for {label}")
        path = folder / (label + ".ulg")
        path.write_bytes(code.encode())
        execute(folder, [TOOL, "check", path])
        execute(folder, [TOOL, "fmt", path, "--check"])
        stdin = b"hello\r\ntrue\n42\n" if label == "input" else b""
        for mode in ["interpret", "debug", "release"]:
            if mode == "interpret":
                command = [TOOL, mode, path]
            else:
                binary = folder / (label + "-" + mode + ".exe")
                flags = ["--release"] if mode == "release" else []
                execute(folder, [TOOL, "build", path, "-o", binary, *flags])
                command = [binary]
            execute(folder, command, answer, stdin)
            if label == "file" and (folder / "handbook-note.txt").read_bytes() != "π\n".encode():
                raise AssertionError("handbook note content mismatch")
    print(f"{len(ANSWERS)} handbook programs passed in all three modes")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="ULang handbook ") as tmp:
        check(Path(tmp))
