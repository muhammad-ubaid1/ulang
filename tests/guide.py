"""Run the example gallery with fixed inputs and exact expected output."""
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
TOOL = Path(sys.argv[1]).resolve()
# arguments, stdin, stdout
CASES = {
    "average": [([], "2\r\n3\n", "2.5\n"), ([], "", "no samples\n"),
                ([], "3\nbad\n", "invalid Int\n")],
    "inventory": [([], "", "insufficient stock\npens\n7\n")],
    "permissions": [([], "", "true\nfalse\n8\n")],
    "save_note": [([], "", "usage: save_note PATH TEXT\n"),
                  (["missing/note", "abc"], "", "file not found\n"),
                  (["my note", "π"], "", "saved bytes\n3\n")],
    "unicode": [([], "", "3\n7\ntrue\nA\nπ\n😀\n"),
                ([""], "", "0\n0\ntrue\n")],
    "unique_words": [(["red blue", "red   green"], "", "red\nblue\ngreen\n")],
}


def expect(folder, cmd, data="", output=""):
    proc = subprocess.run(cmd, cwd=folder, input=data.encode(), capture_output=True, timeout=90)
    if (proc.returncode, proc.stdout, proc.stderr) != (0, output.encode(), b""):
        raise AssertionError((proc, output))


def gallery(folder):
    binary = folder / "guide.exe"
    for name, cases in CASES.items():
        src = ROOT / "examples" / (name + ".ulg")
        expect(folder, [TOOL, "check", src])
        expect(folder, [TOOL, "fmt", src, "--check"])
        if name == "permissions":
            expect(folder, [TOOL, "test", src], output="ok test_flags\n")
        for flags in [None, [], ["--release"]]:
            if flags is None:
                command = [TOOL, "interpret", src, "--"]
            else:
                expect(folder, [TOOL, "build", src, "-o", binary, *flags])
                command = [binary]
            for args, data, output in cases:
                expect(folder, [*command, *args], data, output)
                if name == "save_note" and args and args[0] == "my note":
                    note = folder / "my note"
                    if note.read_bytes() != "π\n".encode():
                        raise AssertionError("incorrect UTF-8 file contents")
                    note.unlink()
    print(f"{len(CASES)} examples and {sum(map(len, CASES.values()))} cases passed in all three modes")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="ulang guide ") as tmp:
        gallery(Path(tmp))
