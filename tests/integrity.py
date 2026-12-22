"""Exercise the real interpreter, run command and standalone programs."""
from pathlib import Path
import os
import signal
import stat
import subprocess
import sys
import tempfile
import unittest

TOOL = Path(sys.argv[1]).resolve()
WINDOWS = os.name == "nt"
PROGRAM = r'''fn main() {
    print("started")
    let a = args()
    let content = a.get(1).unwrap_or("replacement contents")
    match write_text(a[0], content) {
        Ok(done) => print(done),
        Err(message) => print(message),
    }
}
'''
SUCCESS = b"started\ntrue\n"


def four_bytes():
    import resource
    signal.signal(signal.SIGXFSZ, signal.SIG_IGN)
    resource.setrlimit(resource.RLIMIT_FSIZE, (4, 4))


class Integrity(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        build = tempfile.TemporaryDirectory(prefix="ulang programs ")
        cls.addClassCleanup(build.cleanup)
        root = Path(build.name)
        source = root / "save.ulg"
        source.write_text(PROGRAM, encoding="utf-8")
        cls.direct = {"interpret": [TOOL, "interpret", source, "--"]}
        cls.modes = {}
        for name, flags in [("debug", []), ("optimized", ["--release"])]:
            binary = root / (name + ".exe")
            subprocess.run([TOOL, "build", source, "-o", binary, *flags],
                           check=True, cwd=root, timeout=90)
            cls.direct[name] = [binary]
            cls.modes["run " + name] = [TOOL, "run", source, *flags, "--"]
        cls.modes.update(cls.direct)

    def setUp(self):
        folder = tempfile.TemporaryDirectory(prefix="ulang data ")
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)

    def execute(self, command, *args, **opts):
        p = subprocess.run([*command, *args], cwd=self.root, capture_output=True,
                           timeout=90, **opts)
        return p.returncode, p.stdout, p.stderr

    if sys.platform.startswith("linux"):
        def test_four_byte_limit(self):
            # Never limit the test runner, rustc or the compiler driving native run.
            path = self.root / "target"
            for mode, cmd in self.direct.items():
                with self.subTest(mode=mode):
                    path.write_bytes(b"old")
                    result = self.execute(cmd, path.name, preexec_fn=four_bytes)
                    self.assertEqual((result, path.read_bytes(), list(self.root.iterdir())),
                                     ((0, b"started\nfile error\n", b""), b"old", [path]))

    def test_argument_collision(self):
        raw = "dest\udcff" if WINDOWS else b"dest\xff"
        other = self.root / "dest\ufffd"
        untouched = self.root / "unrelated"
        for mode, cmd in self.modes.items():
            for args in ([raw], [untouched.name, "safe", raw]):
                with self.subTest(mode=mode, position=len(args)):
                    other.write_bytes(b"Unicode")
                    untouched.write_bytes(b"sentinel")
                    if not WINDOWS:
                        (self.root / os.fsdecode(raw)).write_bytes(b"raw")
                    before = self.contents()
                    result = self.execute(cmd, *args)
                    self.assertEqual((result, self.contents()),
                                     ((2, b"", b"ARG001 invalid Unicode program argument\n"), before))

    def test_text_and_names(self):
        names = ["ascii", "हिन्दी", "العربية", "اردو", "emoji 😀", "a b", "dest\ufffd"]
        for mode, cmd in self.direct.items():
            for name in names:
                with self.subTest(mode=mode, name=name):
                    path = self.root / name
                    for value in ["مرحبا 😀\n", "", name]:
                        self.assertEqual(self.execute(cmd, name, value), (0, SUCCESS, b""))
                        self.assertEqual(path.read_bytes(), value.encode())
                    path.unlink()
        for mode, cmd in self.modes.items():
            with self.subTest(mode=mode):
                path = self.root / "a b हिन्दी اردو العربية 😀 \ufffd"
                self.assertEqual(self.execute(cmd, path.name, "Δ"), (0, SUCCESS, b""))
                self.assertEqual(path.read_bytes(), "Δ".encode())
                path.unlink()
        self.assertEqual(self.contents(), {})

    def test_errors_and_permissions(self):
        path = self.root / "target"
        path.write_bytes(b"old")
        path.chmod(stat.S_IREAD)
        try:
            for cmd in self.direct.values():
                for name, reason in [(path.name, b"permission denied"),
                                     ("missing/child", b"file not found"),
                                     (".", b"file error"), ("", b"file error")]:
                    self.assertEqual(self.execute(cmd, name),
                                     (0, b"started\n" + reason + b"\n", b""))
                self.assertEqual(self.contents(), {"target": b"old"})
        finally:
            path.chmod(stat.S_IREAD | stat.S_IWRITE)
        if not WINDOWS:
            path.chmod(0o640)
            self.assertEqual(self.execute(self.direct["optimized"], path.name), (0, SUCCESS, b""))
            self.assertEqual(stat.S_IMODE(path.stat().st_mode), 0o640)

    def test_hard_links(self):
        path = self.root / "target"
        alias = self.root / "alias"
        for cmd in self.direct.values():
            path.write_bytes(b"old")
            os.link(path, alias)
            self.assertEqual(self.execute(cmd, path.name, "new"), (0, SUCCESS, b""))
            self.assertEqual(self.contents(), {"target": b"new", "alias": b"old"})
            alias.unlink()

    if not WINDOWS:
        def test_special_files(self):
            path = self.root / "target"
            path.write_bytes(b"old")
            (self.root / "link").symlink_to(path)
            (self.root / "dangling").symlink_to("absent")
            os.mkfifo(self.root / "pipe")
            for cmd in self.direct.values():
                for name in ["link", "dangling", "pipe"]:
                    self.assertEqual(self.execute(cmd, name), (0, b"started\nfile error\n", b""))
                self.assertEqual(path.read_bytes(), b"old")
                self.assertTrue((self.root / "link").is_symlink())
                self.assertTrue((self.root / "dangling").is_symlink())
                self.assertTrue((self.root / "pipe").is_fifo())
                self.assertEqual(len(list(self.root.iterdir())), 4)
    else:
        def test_windows_special_names(self):
            path = self.root / "target"
            path.write_bytes(b"old")
            for cmd in self.direct.values():
                for name in ["target:stream", "target.", "target ", "NUL", "com1.txt"]:
                    self.assertEqual(self.execute(cmd, name), (0, b"started\nfile error\n", b""))
                self.assertEqual(self.contents(), {"target": b"old"})

    def test_concurrent_replacement(self):
        from concurrent.futures import ThreadPoolExecutor
        path = self.root / "target"
        path.write_bytes(b"initial")
        values = [chr(65+i)*8192 for i in range(12)]
        modes = list(self.direct.values())
        with ThreadPoolExecutor(max_workers=6) as pool:
            jobs = [pool.submit(self.execute, modes[i%3], path.name, v)
                    for i, v in enumerate(values)]
            successful = []
            for job, v in zip(jobs, values):
                result = job.result()
                if WINDOWS and result in [(0, b"started\npermission denied\n", b""),
                                          (0, b"started\nfile error\n", b"")]:
                    # An open handle can block a Windows rename.
                    continue
                self.assertEqual(result, (0, SUCCESS, b""))
                successful.append(v.encode())
        self.assertIn(path.read_bytes(), successful)
        self.assertEqual(list(self.root.iterdir()), [path])

    def test_nul_and_environment(self):
        source = self.root / "check.ulg"
        source.write_text(r'''fn main(){
            print(env("ULANG_TEST_VALUE").unwrap_or("missing"))
            match write_text(path_join(".", "data"), "a\0b"){
                Ok(done)=>print(done), Err(e)=>print(e),
            }
            match write_text("data\0more","wrong"){
                Ok(done)=>print(done), Err(e)=>print(e),
            }
        }''', encoding="utf-8")
        env = dict(os.environ, ULANG_TEST_VALUE="\udcff" if WINDOWS else os.fsdecode(b"\xff"))
        for mode in (["interpret"], ["run"]):
            result = self.execute([TOOL, *mode, source], env=env)
            self.assertEqual(result, (0, b"missing\ntrue\nfile error\n", b""))
            self.assertEqual((self.root / "data").read_bytes(), b"a\x00b")

    def test_invalid_arg_before_export(self):
        export = self.root / "output.rs"
        export.write_bytes(b"old")
        cmd = self.modes["run debug"][:-1]
        result = self.execute(cmd, "--emit-rust", export, "--", "file",
                              "\udcff" if WINDOWS else b"\xff")
        self.assertEqual(result, (2, b"", b"ARG001 invalid Unicode program argument\n"))
        self.assertEqual(self.contents(), {"output.rs": b"old"})

    def test_protected_build_outputs(self):
        source = self.root / "input.ulg"
        source.write_bytes(b"fn main(){}")
        target = self.root / "protected.exe"
        try:
            for args in [["-o", target], ["-o", "out.exe", "--emit-rust", target]]:
                with self.subTest(args=args):
                    target.write_bytes(b"keep")
                    target.chmod(stat.S_IREAD)
                    status, out, _ = self.execute([TOOL, "build", source], *args)
                    target.chmod(stat.S_IREAD | stat.S_IWRITE)
                    self.assertEqual((status, out), (4, b""))
                    self.assertEqual(target.read_bytes(), b"keep")
                    self.assertFalse((self.root / "out.exe").exists())
        finally:
            target.chmod(stat.S_IREAD | stat.S_IWRITE)

    def test_readonly_format(self):
        path = self.root / "input.ulg"
        original = b"fn main(){\nprint(0)\n}\n"
        path.write_bytes(original)
        path.chmod(stat.S_IREAD)
        try:
            status, out, _ = self.execute([TOOL, "fmt", path])
            self.assertEqual((status, out, self.contents()), (4, b"", {path.name: original}))
        finally:
            path.chmod(stat.S_IREAD | stat.S_IWRITE)

    def contents(self):
        return {p.name: p.read_bytes() for p in self.root.iterdir()}


if __name__ == "__main__":
    suite = unittest.defaultTestLoader.loadTestsFromTestCase(Integrity)
    result = unittest.TextTestRunner(verbosity=2).run(suite)
    if not result.testsRun or result.skipped or not result.wasSuccessful():
        raise SystemExit(1)
