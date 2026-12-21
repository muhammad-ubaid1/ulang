"""Independent M2 black-box checks with per-process timeouts."""
from pathlib import Path
import math
import random
import subprocess
import sys
import tempfile
import unittest

TOOL = Path(sys.argv[1]).resolve()
ROOT = Path(__file__).resolve().parents[1]
EXTENDED = "--extended" in sys.argv[2:]


class ControlFlow(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(prefix="ULang M2 ")
        self.addCleanup(tmp.cleanup)
        self.folder = Path(tmp.name)
        self.file = self.folder / "flow.ulg"
        self.binary = self.folder / "flow.exe"

    def invoke(self, *args):
        p = subprocess.run(args, cwd=self.folder, capture_output=True, timeout=45)
        return p.returncode, p.stdout, p.stderr

    def engines(self, source, output, error=""):
        self.file.write_bytes(source.encode())
        expected = (3 if error else 0, output.encode(), error.encode())
        ok = (0, b"", b"")
        self.assertEqual(self.invoke(TOOL, "check", self.file.name), ok)
        self.assertEqual(self.invoke(TOOL, "interpret", self.file.name), expected)
        self.assertEqual(self.invoke(TOOL, "run", self.file.name), expected)
        for flags in [[], ["--release"]]:
            self.assertEqual(self.invoke(TOOL, "build", self.file.name,
                                         "-o", self.binary, *flags), ok)
            self.assertEqual(self.invoke(self.binary), expected)

    def test_algorithms(self):
        self.engines((ROOT / "examples/algorithms.ulg").read_text(),
                     "720\n21\ntrue\nfalse\n")

    def test_break_continue(self):
        self.engines((ROOT / "examples/loops.ulg").read_text(), "25\nfalse\n")

    def test_scopes_and_nested_loops(self):
        self.engines("""fn main() {
            var n=0
            { let k=2; n=n+k }
            { let k=1; n=n+k }
            var ok=true
            while ok {
                var j=0
                while true {
                    j=j+1
                    if j==2 {continue}
                    if j==4 {break}
                    n=n+j
                }
                ok = n < 10
            }
            print(n); print(ok)
        }""", "11\nfalse\n")

    def test_short_circuit_and_precedence(self):
        self.engines("""fn mark(b: Bool) -> Bool { print(9); return b }
        fn main() {
            print(false && (1/0 == 0))
            print(true || mark(false) && false)
            print(!false && mark(1+2*3==7) || mark(false))
            print(false || false || !mark(true))
            print(true && (false || true) && !false)
            print(false && true || 1<2 && 3!=4)
        }""", "false\ntrue\n9\ntrue\n9\nfalse\ntrue\ntrue\n")

    def test_evaluation_and_unit(self):
        self.engines("""fn main() {
            print(pair(
                trace(1) + trace(2),
                trace(4)
            ))
            log(false); log(true)
        }
        fn trace(n: Int) -> Int {print(n);return n}
        fn pair(a: Int,
                b: Int) -> Int {return a*10+b}
        fn log(enabled: Bool) -> Unit {
            if !enabled { return }
            print(8)
        }""", "1\n2\n4\n34\n8\n")

    def test_mutual_recursion_branches(self):
        self.engines("""fn even(n:Int)->Bool{
            if n==0 {return true}
            // else attaches across a comment
            else if n<0 {return even(-n)}
            else {return odd(n-1)}
        }
        fn odd(n:Int)->Bool {if n==0 {return false} else {return even(n-1)}}
        fn main(){print(even(-12));print(odd(0));print(odd(7))}""",
                     "true\nfalse\ntrue\n")

    def test_depth_boundary(self):
        self.engines("""fn main(){print(count(62));print(count(63))}
fn count(n:Int)->Int {
    if n==0 {return 0}
    return count(n-1)+1
}""", "62\n", "flow.ulg:4:12 R003 call depth limit exceeded\n")

    def test_right_side_trap(self):
        self.engines("""fn main(){print(7); print(true && bad())}
fn bad()->Bool {return 1/0==0}""", "7\n", "flow.ulg:2:25 R002 zero divisor\n")

    def test_compile_errors(self):
        cases = [
            ("fn main(){let x=1;x=2}", "E107", "immutable"),
            ("fn main(){var x=1;x=true}", "E204", "expected Int, found Bool"),
            ("fn main(){var x=1;{let x=2}}", "E203", "first declared"),
            ("fn main(){{var x=1};print(x)}", "E104", "unknown variable"),
            ("fn main(){x=3}", "E104", "unknown variable"),
            ("fn main(){if 1 {}}", "E204", "expected Bool, found Int"),
            ("fn main(){while 0 {}}", "E204", "expected Bool, found Int"),
            ("fn main(){print(false && 1)}", "E202", "expected Bool"),
            ("fn main(){print(!1)}", "E201", "expected Bool"),
            ("fn main(){break}", "E205", "loop"),
            ("fn main(){continue}", "E205", "loop"),
            ("fn main(){return 4}", "E204", "expected Unit"),
            ("fn main(){return\nprint(2)}", "E206", "unreachable"),
            ("fn main(){while true {continue;break}}", "E206", "unreachable"),
            ("fn main(){if true {return} else {return};print(2)}", "E206", "unreachable"),
            ("fn main(){while true {};print(3)}", "E206", "unreachable"),
            ("fn main(){foo()}", "E207", "unknown function"),
            ("fn main(){f(1)} fn f(){}", "E208", "expected 0"),
            ("fn main(){f()} fn f(x:Int){}", "E208", "expected 1"),
            ("fn main(){f(true)} fn f(x:Int){}", "E204", "expected Int, found Bool"),
            ("fn main(){print(f())} fn f(){}", "E209", "Unit"),
            ("fn main(){let x=f()} fn f(){}", "E209", "Unit"),
            ("fn main(){} fn f(a:Int){a=1}", "E107", "immutable"),
            ("fn main(){} fn f(a:Int,a:Bool){}", "E203", "first declared"),
            ("fn main(){} fn f(){} fn f(){}", "E109", "duplicate function"),
            ("fn main(a:Int){}", "E101", "main"),
            ("fn main()->Bool{return false}", "E101", "main"),
            ("fn main(){} fn f()->Bool{return 1}", "E204", "expected Bool, found Int"),
            ("fn main(){} fn f()->Int{return\n1}", "E107", "statement"),
            ("fn main(){} fn f()->Int{return}", "E204", "expected Int, found Unit"),
            ("fn main(){} fn f(b:Bool)->Int{if b {return 3}}", "E210", "return"),
            ("fn main(){} fn f()->Int{while true{break}}", "E210", "return"),
            ("fn main(){} fn f(n:Byte){}", "E101", "Int"),
            ("fn main(){var a=0;print(a=1)}", "E101", "expected"),
            ("fn main(){if true{};else{}}", "E107", "statement"),
            ("fn main(){f(1,)} fn f(a:Int){}", "E104", "expected"),
        ]
        for source, code, detail in cases:
            with self.subTest(source=source):
                self.file.write_text(source)
                status, out, err = self.invoke(TOOL, "build", self.file.name, "-o", self.binary)
                self.assertEqual((status, out), (1, b""), err)
                self.assertIn(f" {code} ", err.decode())
                self.assertIn(detail, err.decode())
                self.assertFalse(self.binary.exists())

    def test_deepest_block_recursion(self):
        source = "fn main(){" + "{" * 31 + "main()" + "}" * 32
        self.engines(source, "", "flow.ulg:1:42 R003 call depth limit exceeded\n")

    def test_return_path_with_inner_break(self):
        self.engines("""fn f(b:Bool)->Int {
            while true {
                while true {break}
                if b {break}
                return 3
            }
            return 2
        }
        fn main(){print(f(true));print(f(false))}""", "2\n3\n")

    def test_condition_rechecks_and_scalar_copies(self):
        self.engines("""fn main() {
            var i=2
            while more(i) {i=i-1}
            let copy=i
            i=9
            print(copy);print(i)
            add(i,i)
            print(i)
        }
        fn more(n:Int)->Bool {print(n);return n>0}
        fn add(a:Int,b:Int)->Int {var x=a;x=x+b;print(x);return x}
        """, "2\n1\n0\n0\n9\n18\n9\n")

    def test_generated_calls(self):
        rng = random.Random(20402)
        example = (ROOT / "examples/algorithms.ulg").read_text()
        functions = example[example.index("fn factorial"):]
        for _ in range(10 if EXTENDED else 1):
            pairs = [(rng.randint(1, 5000), rng.randint(1, 5000)) for _ in range(64)]
            calls = "\n".join(f"print(gcd({a},{b}));print(is_prime({a}))" for a, b in pairs)
            expected = ""
            for a, b in pairs:
                prime = a > 1 and all(a % d for d in range(2, math.isqrt(a) + 1))
                expected += f"{math.gcd(a,b)}\n{str(prime).lower()}\n"
            self.engines("fn main(){\n" + calls + "\n}\n" + functions, expected)


if __name__ == "__main__":
    suite = unittest.defaultTestLoader.loadTestsFromTestCase(ControlFlow)
    result = unittest.TextTestRunner(verbosity=2).run(suite)
    if not result.testsRun or result.skipped or not result.wasSuccessful():
        raise SystemExit(1)
