"""M3 acceptance and differential tests. Pass a repository-built compiler."""
from pathlib import Path
import random
import subprocess
import sys
import tempfile
import unittest

TOOL = Path(sys.argv[1]).resolve()
EXAMPLES = Path(__file__).resolve().parents[1] / "examples"


class Data(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="M3 data ")
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.source = self.root / "data.ulg"
        self.binary = self.root / "data.exe"

    def invoke(self, *args):
        p = subprocess.run(args, cwd=self.root, capture_output=True, timeout=60)
        return p.returncode, p.stdout, p.stderr

    def engines(self, text, stdout, error=""):
        self.source.write_bytes(text.encode())
        ok = (0, b"", b"")
        expected = (3 if error else 0, stdout.encode(), error.encode())
        self.assertEqual(self.invoke(TOOL, "check", self.source.name), ok)
        self.assertEqual(self.invoke(TOOL, "interpret", self.source.name), expected)
        for flags in [[], ["--release"]]:
            self.assertEqual(self.invoke(TOOL, "build", self.source.name,
                                         "-o", self.binary, *flags), ok)
            self.assertEqual(self.invoke(self.binary), expected)

    def test_examples(self):
        for name, expected in [
            ("copy", "10\n99\n"), ("binary_search", "3\n-1\n-1\n"),
            ("matrix", "58\n64\n139\n154\n"), ("stack", "3\n2\n1\ntrue\n"),
            ("circular_queue", "1\n2\n3\n4\n-1\n"), ("graph", "0\n1\n2\n3\n4\n"),
        ]:
            with self.subTest(name=name):
                self.engines((EXAMPLES / (name + ".ulg")).read_text(encoding="utf-8"), expected)

    def test_unicode(self):
        self.engines(r'''fn main(){
            let s = "Aπ\u{1f600}\0"
            print(s.byte_len());print(s.scalar_count())
            print(s + "!")
            print("é" == "e\u{301}")
            print(s.scalars()[1])
            for c in "x😃" { print(c) }
            print("\\\"\t\r\n{}//")
            print("".scalar_count())
        }''', '8\n4\nAπ😀\0!\nfalse\nπ\nx\n😃\n\\"\t\r\n{}//\n0\n')

    def test_bytes(self):
        self.engines(r'''fn main(){
            var b = b"\xff\x00A"
            let c = b
            b[0] = 1
            b.push(128)
            print(c[0]);print(b.len())
            for n in b[1..4] { print(n) }
            print("é".bytes() == Bytes([195,169]))
            let empty: Bytes = []
            print(empty.is_empty())
        }''', "255\n4\n0\n65\n128\ntrue\ntrue\n")

    def test_snapshot_and_ranges(self):
        self.engines("""fn main(){
            var a = [1,2,3]
            for v in a { print(v); a[0]=9; a.push(v) }
            print(a.len());print(a[0])
            for i in 4..1 { print(999) }
            for i in -2..2 { if i==0 {continue}; print(i) }
            for i in 9223372036854775806..9223372036854775807 {print(i)}
            for i in 0..9223372036854775807 { print(i);break }
        }""", "1\n2\n3\n6\n9\n-2\n-1\n1\n9223372036854775806\n0\n")

    def test_nested_copy_and_order(self):
        self.engines("""struct Row { values: List<Int>, tag: (String, Int) }
        fn mark(x: Int)->Int {print(x);return x}
        fn change(a: List<Row>, b: List<Row>)->List<Row>{
            var r=a
            r[mark(0)].values[mark(1)] = mark(8)
            r[0].values.push(9)
            r[0].tag.1 = 3
            print(b[0].values[1]);return r
        }
        fn main(){
            let x=[Row {tag: ("ok", 2), values: [4,5]}]
            let y=change(x,x)
            print(x[0].tag.1); print(y[0].tag.1)
            print(y[0].values[1]);print(y[0].values.len());print(y[0].tag.0)
        }""", "0\n1\n8\n5\n2\n3\n8\n3\nok\n")

    def test_empty_slices_and_updates(self):
        self.engines("""fn empty()->List<Int>{return []}
        fn main(){
            var a: List<Int> = empty()
            a.insert(0,7);a.insert(1,2)
            let b=a.slice(0,2)
            print(a.remove(0));a.clear()
            print(a.len());print(b[0]);print(b[2..2].len())
            print(b.get(-1).is_none());print(b.get(0).unwrap_or(99))
            print(b.get(2).is_some())
            let z: [Int; 0] = []
            print(z.is_empty())
            var rows: List<List<Int>> = [[]]
            rows[0].push(2);rows[0]=[]
            rows.push([])
            print(rows.len());print(rows[0].len())
        }""", "7\n0\n7\n0\ntrue\n7\nfalse\ntrue\n2\n0\n")

    def test_recursive_record(self):
        self.engines("""struct Node {value:Int, children:List<Node>}
        fn main(){
            let leaf=Node {value:3,children:[]}
            var branch=Node {children:[leaf],value:1}
            branch.children[0].value=9
            print(leaf.value);print(branch.children[0].value)
        }""", "3\n9\n")

    def test_traps(self):
        for statement, token, reason in [
            ("print(a[-1])", "[", "R004 index out of bounds"),
            ("a[2]=1", "[", "R004 index out of bounds"),
            ("print(a[9223372036854775807])", "[", "R004 index out of bounds"),
            ("print(a[2..1].len())", "[", "R004 index out of bounds"),
            ("print(a.slice(1,3).len())", "slice", "R004 index out of bounds"),
            ("b[0]=256", "[", "R005 byte out of range"),
            ("b.push(-1)", "push", "R005 byte out of range"),
        ]:
            with self.subTest(statement=statement):
                program = 'fn main(){var a=[1,2];var b=b"x";print(8)\n' + statement + "}"
                self.engines(program, "8\n", f"data.ulg:2:{statement.index(token)+1} {reason}\n")

    def test_destination_rechecked_before_byte(self):
        self.engines('fn main(){\n  var b=b"xx"\n  b[1]=b.remove(0)+256\n}', "",
                     "data.ulg:3:4 R004 index out of bounds\n")

    def test_data_depth(self):
        self.engines("""struct Tree { children: List<Tree> }
fn main(){
    var t=Tree{children:[]}
    for i in 0..50 {
        t=Tree{children:[t]}
    }
}""", "", "data.ulg:5:25 R006 data nesting limit exceeded\n")

    def test_field_order_and_side_effects(self):
        self.engines("""struct Pair { first: Int, second: Int }
        fn mark(i: Int)->Int {print(i);return i}
        fn main(){
            let p=Pair {second:mark(2),first:mark(1)}
            print(p.first)
            var xs=[4,5]
            print(false && xs.remove(0)==4)
            print(xs.len())
            xs.push(xs.remove(0))
            print(xs[0]);print(xs[1])
            var copy=xs[0..2]
            copy[0]=7
            print(xs[0])
            print(copy[0])
        }""","2\n1\n1\nfalse\n2\n5\n4\n5\n7\n")

    def test_nested_record_and_tuple_write(self):
        self.engines("""struct Item { next:List<Item>, pairs:List<(Bool, String)> }
        fn main(){
            var x=Item{next: [], pairs: [(false, "old")]}
            x.next.push(x)
            x.next[0].pairs[0].1="new"
            print(x.pairs[0].1)
            print(x.next[0].pairs[0].1)
            print(x.next.get(0).unwrap_or(x).pairs[0].0)
        }""","old\nnew\nfalse\n")

    def test_static_errors(self):
        cases = [
            "let a=[]", "let a=[1,true]", "let a:[Int;2]=[1]",
            "let s=\"s\";print(s[0])", "var b=b\"a\";b[0]=false",
            "let x=[1];x[0]=2", "let x=[1];x.push(2)",
            "var x:[Int;1]=[1];x.push(1)", "var x=[1];x[0]=true",
            "print([1][false])", "print((1,true).2)", "print(1.len())",
            "for i in 1..true {}", "for i in 1 {}", "for i in 0..3 {i=4}",
            "let x=1..2..3", "let x=1;for x in 0..3 {}",
            r'print("\q")', r'print("\u{d800}")', r'print("\u{110000}")',
            r'let b=b"\x0"', 'let s="broken', 'let a="line\nend"',
            "let a:List<List<Int>>=[[true]]", "let a:[Int;0]=[];print(a[0..0])",
            "let x=R{a:2,b:1}", "let x=R{a:1,a:2}", "let x=R{b:1}",
            "let x=R{a:true}", "let x=R{a:1};print(x.b)", "var x=R{a:1};x.a=true",
            "let x=R{a:1};x.a=2", "let x=R{a:1};let y:S=x",
            "let x=[1].get(0);print(x.unwrap_or(false))",
        ]
        programs = ["struct R{a:Int} struct S{a:Int} fn main(){" + c + "}" for c in cases]
        programs += ["struct A{a:A} fn main(){}", "struct A{b:B} struct B{a:[A;1]} fn main(){}",
                     "struct A{x:Int,x:Bool} fn main(){}", "struct A{x:Int} struct A{y:Int} fn main(){}"]
        for text in programs:
            with self.subTest(text=text):
                self.source.write_bytes(text.encode())
                code, out, err = self.invoke(TOOL, "build", self.source.name, "-o", self.binary)
                self.assertEqual((code, out), (1, b""), err)
                self.assertRegex(err, rb"^data.ulg:\d+:\d+ E\d{3} ")
                self.assertFalse(self.binary.exists())

    def test_generated_lists(self):
        rng = random.Random(30303)
        for _ in range(10 if "--extended" in sys.argv else 1):
            lines = ["fn main(){", "var a:List<Int>=[]"]
            expected, values = [], []
            for _ in range(100):
                n = rng.randint(-99, 99)
                pos = rng.randrange(len(values)+1)
                values.insert(pos, n)
                lines.append(f"a.insert({pos},{n})")
                if rng.randrange(2):
                    idx = rng.randrange(len(values))
                    expected.append(values.pop(idx))
                    lines.append(f"print(a.remove({idx}))")
            lines.append("for x in a { print(x) }\n}")
            self.engines("\n".join(lines), "".join(f"{n}\n" for n in expected+values))


if __name__ == "__main__":
    suite = unittest.defaultTestLoader.loadTestsFromTestCase(Data)
    result = unittest.TextTestRunner(verbosity=2).run(suite)
    if not result.testsRun or result.skipped or not result.wasSuccessful():
        raise SystemExit(1)
