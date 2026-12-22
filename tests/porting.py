"""Check the complete C11 and ULang programs in the migration guide."""
from pathlib import Path
import re
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
TOOL = Path(sys.argv[1]).resolve()

# Labels, command arguments, and independently specified terminal lines.
PORTS = [
    ("hello", [], "Hello, World!\n"),
    ("fee", [], "150\n0\n0\n"),
    ("octets", [], "260\n4\n4\n"),
    ("bounds", [], "20\nmissing\n"),
    ("update", [], "7\n9\n"),
    ("text", [], "4\n3\n0\n"),
    ("event", [], "2\n7\n0\n"),
    ("chain", [], "10\n20\n30\n"),
    ("pair", [], "9\n4\n"),
    ("report", ["orders.txt"], "15\n"),
]


def expect(cwd, argv, output=""):
    proc = subprocess.run(argv, cwd=cwd, capture_output=True, timeout=90)
    if (proc.returncode, proc.stdout, proc.stderr) != (0, output.encode(), b""):
        raise AssertionError((proc, output))


def check(folder):
    text = (ROOT / "docs/c-tutorial.md").read_text(encoding="utf-8")
    def listings(tag):
        blocks = re.findall(rf"^```{tag}\n(.*?)^```$", text, re.M | re.S)
        if len(blocks) != len(PORTS):
            raise AssertionError(f"expected {len(PORTS)} complete {tag} listings")
        return blocks

    (folder / "orders.txt").write_bytes(b"2  5\n8\n")
    for (label, args, output), c, ulg in zip(PORTS, listings("c"), listings("ulang")):
        if not c.startswith(f"// {label}.c\n") or not ulg.startswith(f"// {label}.ulg\n"):
            raise AssertionError(f"mislabeled pair: {label}")
        if sys.platform.startswith("linux"):
            cfile = folder / (label + ".c")
            cfile.write_bytes(c.encode())
            cbin = folder / (label + "-c")
            expect(folder, ["cc", "-std=c11", "-Wall", "-Wextra", "-Werror", "-O2",
                            cfile, "-o", cbin])
            expect(folder, [cbin, *args], output)
        source = folder / (label + ".ulg")
        source.write_bytes(ulg.encode())
        expect(folder, [TOOL, "check", source])
        expect(folder, [TOOL, "fmt", source, "--check"])
        for mode in ["interpret", "debug", "release"]:
            if mode == "interpret":
                cmd = [TOOL, "interpret", source, "--"]
            else:
                binary = folder / f"{label}-{mode}.exe"
                flags = ["--release"] if mode == "release" else []
                expect(folder, [TOOL, "build", source, "-o", binary, *flags])
                cmd = [binary]
            expect(folder, [*cmd, *args], output)
            if label == "report":
                for data, want in [(b"", "0\n"), (b"-1", "out of range\n"),
                                   (b"oops", "invalid Int\n"), (b"1000001", "out of range\n")]:
                    (folder / "other.txt").write_bytes(data)
                    expect(folder, [*cmd, "other.txt"], want)
                expect(folder, cmd, "usage: report FILE\n")
                expect(folder, [*cmd, "absent.txt"], "file not found\n")
    print(f"{len(PORTS)} ULang ports passed in all three modes")
    if sys.platform.startswith("linux"):
        print(f"{len(PORTS)} C11 listings passed on Linux")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="ULang ports ") as tmp:
        check(Path(tmp))
