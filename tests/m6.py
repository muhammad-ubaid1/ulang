"""Black-box release checks for either compiler profile."""
from pathlib import Path
import json
import os
import re
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
TOOL = Path(sys.argv[1]).resolve()


class Candidate(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="ULang M6 ")
        self.addCleanup(temp.cleanup)
        self.folder = Path(temp.name)
        self.binary = self.folder / "standalone.exe"

    def invoke(self, *args, want=b"", status=0):
        p = subprocess.run(args, cwd=self.folder, capture_output=True, timeout=60)
        self.assertEqual((p.returncode, p.stdout), (status, want), p)
        if status == 0:
            self.assertEqual(p.stderr, b"")
        return p.stderr

    def both(self, path, cases):
        self.invoke(TOOL, "check", path)
        for args, expected in cases:
            self.invoke(TOOL, "interpret", path, "--", *args, want=expected)
        for flags in ([], ["--release"]):
            self.invoke(TOOL, "build", path, "-o", self.binary, *flags)
            for args, expected in cases:
                self.invoke(self.binary, *args, want=expected)

    def test_tutorial(self):
        tutorial = (ROOT / "docs/c-tutorial.md").read_text(encoding="utf-8")
        blocks = re.findall(r"^```ulg\n(.*?)^```$", tutorial, re.M | re.S)
        self.assertEqual(len(blocks), 5)
        self.invoke(TOOL, "new", "sample")
        for name, code in zip(["sum.ulg", "copy.ulg", "double.ulg",
                               "sample/src/main.ulg", "sample/src/math.ulg"], blocks):
            (self.folder / name).write_bytes(code.encode())
            self.invoke(TOOL, "fmt", name, "--check")
        self.both("sum.ulg", [([], b"12\n")])
        self.both("copy.ulg", [([], b"10\n11\n-1\n")])
        self.both("double.ulg", [([], b"42\n"), (["-5"], b"-10\n"), (["bad"], b"invalid Int\n")])
        self.invoke(TOOL, "test", "sample", want=b"ok test_square\n")
        self.both("sample", [([], b"81\n")])

    def test_receiver_semantics(self):
        (self.folder / "list.ulg").write_text("""fn main(){
            var xs=[10,20,2]
            let original=xs
            print(xs[xs.pop().unwrap_or(0)])
            print(xs.len())
            xs.push(xs.remove(0))
            let i=1
            print(xs[i])
            print(original[2])
            var ys=[[1],[2]]
            var moved=ys[0]
            moved.push(9)
            ys[0].push(3)
            print(moved[1])
            print(ys[0][1])
            var b:Bytes=[1,2]
            b.push(b[1])
            print(b.byte_len())
            b.clear()
            print(b.is_empty())
            let a:[Int;2]=[1,4]
            print(a[i])
        }""", encoding="utf-8")
        self.both("list.ulg", [([], b"2\n2\n10\n2\n9\n3\n3\ntrue\n4\n")])

    def test_benchmark_inputs(self):
        # First three states are 48271, 182605794, 1291394886.
        self.both(ROOT / "benchmarks/work.ulg", [
            (["0", "0"], b"1\n"), (["3", "0"], b"1291394886\n"),
            (["3", "1"], b"617960190\n"),
        ])

    def test_error_catalogue(self):
        codes = set()
        for file in (ROOT / "src").glob("*.rs"):
            codes.update(re.findall(r'"([ER][0-9]{3})\b', file.read_text(encoding="utf-8")))
        doc = (ROOT / "docs/errors.md").read_text(encoding="utf-8")
        labels = re.findall(r"^\| ([ER][0-9]{3}) \|", doc, re.M)
        self.assertEqual(sorted(codes), sorted(labels))
        self.assertEqual(len(labels), 45)

    def test_source_codes(self):
        source = self.folder / "bad.ulg"
        fixture = self.folder / "lib.ulg"
        fixture.write_text("fn private(){}", encoding="utf-8")
        for code, text in {
            "E100": b"\xff",
            "E103": b"fn main(){print(256u8)}",
            "E202": b"fn main(){print(1+true)}",
            "E210": b"fn f()->Int{} fn main(){}",
            "E217": b'fn main(){read_text("x")}',
            "E221": b"import lib\nfn main(){lib.private()}",
            "E222": b"const K=1/0\nfn main(){}",
        }.items():
            with self.subTest(code=code):
                source.write_bytes(text)
                d = json.loads(self.invoke(TOOL, "check", source.name, "--json", status=1))
                self.assertEqual(d["code"], code)
                self.assertEqual(d["file"], source.name)
                self.assertGreaterEqual(d["column"], 1)

    def test_windows_output_convention(self):
        self.invoke(TOOL, "build", ROOT / "examples/hello.ulg", "-o", "hello")
        filename = "hello.exe" if os.name == "nt" else "hello"
        self.invoke(self.folder / filename, want=b"14\ntrue\n")


if __name__ == "__main__":
    suite = unittest.defaultTestLoader.loadTestsFromTestCase(Candidate)
    result = unittest.TextTestRunner(verbosity=2).run(suite)
    if not result.testsRun or result.skipped or not result.wasSuccessful():
        raise SystemExit(1)
