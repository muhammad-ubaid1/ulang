"""End-to-end M5 tests against a repository-built compiler."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

TOOL = Path(sys.argv[1]).resolve()
ROOT = Path(__file__).resolve().parents[1]


class Projects(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="ULang M5 ")
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.binary = self.root / "native app.exe"

    def invoke(self, *argv):
        p = subprocess.run(argv, capture_output=True, timeout=60, cwd=self.root)
        return p.returncode, p.stdout, p.stderr

    def ok(self, *argv, out=""):
        self.assertEqual(self.invoke(TOOL, *argv), (0, out.encode(), b""))

    def write(self, name, text):
        p = self.root / name
        p.parent.mkdir(exist_ok=True, parents=True)
        p.write_bytes(text.encode())

    def engines(self, path, expected, *args):
        self.ok("check", path)
        self.ok("interpret", path, "--", *args, out=expected)
        self.ok("run", path, "--", *args, out=expected)
        for flags in [[], ["--release"]]:
            self.ok("build", path, "-o", self.binary, *flags)
            self.assertEqual(self.invoke(self.binary, *args), (0, expected.encode(), b""))

    def reject(self, path):
        code, out, err = self.invoke(TOOL, "build", path, "-o", self.binary)
        self.assertEqual((code, out), (1, b""), err)
        self.assertRegex(err, rb"E\d{3}")
        self.assertFalse(self.binary.exists())

    def test_words(self):
        shutil.copytree(ROOT / "examples/word count", self.root / "word count")
        self.write("my input.txt", "x π\r\nthird\tfourth\n")
        self.engines("word count", "4\n", "my input.txt")
        self.assertEqual(self.invoke(self.binary,"missing.txt"),(0,b"file not found\n",b""))
        (self.root / "bad.txt").write_bytes(b"\xff")
        self.assertEqual(self.invoke(self.binary,"bad.txt"),(0,b"invalid UTF-8\n",b""))

    def test_dependency(self):
        self.write("ULang.toml",'[package]\nname = "app"\nentry = "main.ulg"\n[dependencies]\nlib = "local lib"\n')
        self.write("local lib/ULang.toml",'[package]\nname = "lib"\nentry = "math.ulg"\n')
        self.write("local lib/math.ulg","pub const K = 3 * 4\npub fn n()->Int{return K}")
        self.write("main.ulg","import lib\nfn main(){print(lib.n()+lib.K)}")
        self.engines("ULang.toml", "24\n")

    def test_module_errors(self):
        self.write("main.ulg","import a\nfn main(){print(a.f())}")
        for source in ["fn f()->Int{return 1}", "pub fn f(){} pub fn f(){}",
                       "import b\npub fn f()->Int{return 1}","pub fn f()->Int{return missing}"]:
            self.write("a.ulg",source)
            self.write("b.ulg","import a\npub fn b(){}")
            self.reject("main.ulg")
        code, out, err = self.invoke(TOOL,"check","main.ulg","--json")
        self.assertEqual((code,out),(1,b""))
        d=json.loads(err)
        self.assertEqual((Path(d["file"]).name,d["line"],d["code"]),("a.ulg",1,"E104"))

    def test_escape(self):
        self.write("outside.ulg","fn main(){}")
        for entry in ["../outside.ulg",str(self.root / "outside.ulg")]:
            self.write("app/ULang.toml",f'[package]\nname = "a"\nentry = "{entry}"\n')
            self.reject("app")
        if os.name != "nt":
            (self.root/"app/link.ulg").symlink_to(self.root/"outside.ulg")
            self.write("app/ULang.toml",'[package]\nname = "a"\nentry = "link.ulg"\n')
            self.reject("app")


if __name__ == "__main__":
    suite = unittest.defaultTestLoader.loadTestsFromTestCase(Projects)
    result = unittest.TextTestRunner(verbosity=2).run(suite)
    if not result.testsRun or result.skipped or not result.wasSuccessful():
        raise SystemExit(1)
