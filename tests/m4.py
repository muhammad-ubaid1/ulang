"""ULang M4 black-box tests. Supply a repository-built compiler."""
from pathlib import Path
import random
import subprocess
import sys
import tempfile
import unittest

TOOL = Path(sys.argv[1]).resolve()
EXAMPLES = Path(__file__).resolve().parents[1] / "examples"


def example(name):
    return (EXAMPLES / (name + ".ulg")).read_text(encoding="utf-8")


class RobustTypes(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="ULang M4 ")
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.binary = self.root / "native.exe"
        self.src = self.root / "case.ulg"

    def invoke(self, *args, data=b""):
        result = subprocess.run(args, input=data, capture_output=True, cwd=self.root, timeout=60)
        return result.returncode, result.stdout, result.stderr

    def engines(self, text, expected, data=b""):
        self.src.write_bytes(text.encode())
        ok = (0, b"", b"")
        output = (0, expected.encode(), b"")
        self.assertEqual(self.invoke(TOOL, "check", self.src.name, data=data), ok)
        self.assertEqual(self.invoke(TOOL, "interpret", self.src.name, data=data), output)
        for flags in [[], ["--release"]]:
            self.assertEqual(self.invoke(TOOL, "build", self.src.name, "-o", self.binary, *flags), ok)
            self.assertEqual(self.invoke(self.binary, data=data), output)

    def test_divide(self):
        for args, answer in [("20, 4", "5"), ("1, 0", "zero divisor"),
                             ("-9223372036854775808, -1", "overflow")]:
            with self.subTest(args=args):
                self.engines(example("divide").replace("20, 4", args), answer + "\n")

    def test_linked_list(self):
        self.engines(example("linked_list"), "Sam\nLin\nAda\n")

    def test_words(self):
        self.engines(example("word_frequency"), "one\n3\nπ\n2\nTwo\n1\n",
                     "one π\r\n\nTwo\tone π one".encode())

    def test_run_stdin(self):
        self.src.write_bytes(example("word_frequency").encode())
        self.assertEqual(self.invoke(TOOL, "run", self.src.name, "--release",
                                     data=b"red blue red\n"), (0,b"red\n2\nblue\n1\n",b""))
        self.assertEqual(self.invoke(TOOL, "interpret", self.src.name, data=b"\xff\n"),
                         (0,b"invalid UTF-8\n",b""))

    def test_unused_diagnostic(self):
        self.src.write_bytes(b"fn main() {\r\n    read_int()\r\n}\r\n")
        expected = (b"case.ulg:2:5 E217 unused Result: handle it with match, "
                    b"propagate it with ? or pass it on\n"
                    b"  |     read_int()\n  |     ^^^^^^^^\n")
        self.assertEqual(self.invoke(TOOL, "check", self.src.name), (1,b"",expected))

    def test_layout_and_comparison_regressions(self):
        self.engines("""struct Wrapper<T>{children:List<T>}
        struct Tree{next:Wrapper<Tree>}
        fn main(){
            let tree=Tree{next:Wrapper<Tree>{children:[]}}
            let a=tree.next.children.len()
            let b=1
            print(a<b && b>(a))
        }""","true\n")

    def test_ordered_early_exit(self):
        self.engines("""fn item(n:Int)->Result<Int,String>{
            print(n)
            if n==2{return Err("stop")}
            return Ok(n)
        }
        fn sum()->Result<Int,String>{return Ok(item(1)? + item(2)? + item(3)?)}
        fn main(){
            let result=sum()
            match result {Err(e)=>print(e),Ok(value)=>print(value)}
            print(4)
        }""","1\n2\nstop\n4\n")

    def test_enum(self):
        self.engines("""enum Event { Stop, Move((Int, Int)), Say(String) }
        fn act(e: Event)->Int {
            match e {
              Move(p) => return p.0+p.1,
              Say(s) => {print(s);return 1},
              Stop => return 0,
            }
        }
        fn main(){
            for e in [Say("yes"),Move((3,4)),Stop] {print(act(e))}
            match Stop { Say(s)=>print(s), _=>print(true) }
        }""","yes\n1\n7\n0\ntrue\n")

    def test_propagate(self):
        self.engines("""fn flag()->Result<Bool,String>{print(1);return Err("bad")}
        fn choose(b:Bool)->Result<Int,String>{
            if b && flag()? { return Ok(20) }
            print(2)
            return Ok(3)
        }
        fn first(xs:List<Int>)->Option<Int>{return Some(xs.get(0)?+1)}
        fn main(){
            for b in [false,true] {
                match choose(b){Ok(x)=>print(x),Err(s)=>print(s)}
            }
            print(first([]).is_none())
            print(first([2]).unwrap_or(0))
        }""","2\n3\n1\nbad\ntrue\n3\n")

    def test_generic(self):
        self.engines("""struct Pair<A,B>{a:A,b:B}
        fn pair<X,Y>(x:X,y:Y)->Pair<X,Y>{return Pair<X,Y>{b:y,a:x}}
        fn id<T>(x:T)->T{return x}
        fn main(){
            let a=pair<List<Int>,Bool>([1],true)
            var b=id<Pair<List<Int>,Bool>>(a)
            b.a.push(3)
            print(a.a.len());print(b.a[1]);print(b.b)
            print(id<String>("text")); print(id<Int>(9))
        }""","1\n3\ntrue\ntext\n9\n")

    def test_map_set(self):
        self.engines("""fn main(){
            var m=Map<String,Int>()
            m.insert("a",1);m.insert("b",2);m.insert("a",3)
            print(m.contains_key("a"));print(m.get("z").is_none())
            for p in m {print(p.0);print(p.1)}
            print(m.remove("a").unwrap_or(-1));m.insert("a",4)
            let original=m
            for p in m {print(p.0);m.clear()}
            print(original.len());print(m.is_empty())
            var s=Set<Int>()
            print(s.insert(2));print(s.insert(1));print(s.insert(2))
            print(s.remove(2));print(s.remove(2));s.insert(2)
            for n in s {print(n);s.insert(5)}
            print(s.contains(5));print(s.len())
        }""","true\ntrue\na\n3\nb\n2\n3\nb\na\n2\ntrue\ntrue\ntrue\nfalse\ntrue\nfalse\n1\n2\ntrue\n3\n")

    def test_input(self):
        self.engines("""fn main(){
            match read_line(){Ok(x)=>print(x.is_some()),Err(e)=>print(e)}
            match read_int(){Ok(x)=>print(x.unwrap_or(0)),Err(e)=>print(e)}
            match read_bool(){Ok(x)=>print(x.unwrap_or(false)),Err(e)=>print(e)}
            match read_line(){Ok(x)=>print(x.is_none()),Err(e)=>print(e)}
            match read_int(){Ok(x)=>print(x.is_none()),Err(e)=>print(e)}
            match read_line(){Ok(x)=>print(x.is_none()),Err(e)=>print(e)}
        }""","true\n-9223372036854775808\ntrue\ninvalid UTF-8\ninvalid Int\ntrue\n",
                     b"\r\n -9223372036854775808 \ntrue\n\xff\n9223372036854775808")

    def test_conversion(self):
        self.engines(r'''fn main(){
            match decode_utf8(b"\xff"){Ok(s)=>print(s),Err(e)=>print(e)}
            match decode_utf8("π".bytes()){Ok(s)=>print(s),Err(e)=>print(e)}
            match parse_int(" +42 "){Ok(n)=>print(n),Err(e)=>print(e)}
            match parse_bool("False"){Ok(b)=>print(b),Err(e)=>print(e)}
        }''',"invalid UTF-8\nπ\n42\ninvalid Bool\n")

    def test_model(self):
        rng = random.Random(40404)
        for _ in range(10 if "--extended" in sys.argv else 1):
            lines = ["fn main(){", "var m=Map<Int,Int>()"]
            model = {}
            for n in range(80):
                k = rng.randrange(15)
                if rng.randrange(3):
                    lines.append(f"m.insert({k},{n})")
                    model[k] = n
                else:
                    lines.append(f"m.remove({k})")
                    model.pop(k, None)
            lines.append("for p in m {print(p.0);print(p.1)} }")
            self.engines("\n".join(lines), "".join(f"{k}\n{v}\n" for k,v in model.items()))

    def test_reject(self):
        prefix = 'fn f()->Result<Int,String>{return Ok(1)} '
        cases = [
            "f()", "let unused=f()", "let x=f()?", "print(1?)",
            "match f(){Ok(x)=>print(x)}", "match f(){Err(e)=>print(e)}",
            "match f(){Ok(x)=>print(x),Ok(y)=>print(y),Err(e)=>print(e)}",
            "match f(){_=>print(0),Ok(x)=>print(x)}",
            "match f(){Ok=>print(1),Err(e)=>print(e)}",
            "match f(){Some(x)=>print(x),_=>print(1)}",
            "match 1{_=>print(0)}", "let x:Option<Int>=Some(false)",
            "let x:Option<Int>=None;match x{Some(y)=>print(y),None=>print(y)}",
            "let x:Option<Int>=None;match x{Some(y)=>y=2,None=>print(0)}",
            "let m=Map<List<Int>,Int>()", "let s=Set<Bytes>()",
            "let m=Map<Int,Int>();m.insert(1,2)", "var s=Set<Int>();s.insert(false)",
            "var m=Map<Int,Int>();m.insert(true,1)", "read_int()", "parse_int(true)",
            "let a:Result<Int>=Ok(1)", "let x=None", "let x:Option<Int>=Some(1,2)",
        ]
        programs = [prefix + "fn main(){" + case + "}" for case in cases]
        programs += [
            "enum A{X,X} fn main(){}", "enum A{X(A)} fn main(){}",
            "struct A{x:Option<A>} fn main(){}", "struct A{x:Result<Int,A>} fn main(){}",
            "struct B<T>{x:T} struct A{b:B<A>} fn main(){}",
            "struct B<T>{x:T} fn main(){let x=B<Bool>{x:1}}",
            "struct B<T>{x:T} fn main(){let x:B<Int,Int>=B<Int>{x:1}}",
            "fn id<T>(x:T)->T{return x} fn main(){print(id<Bool>(1))}",
            "fn id<T>(x:T)->T{return x} fn main(){print(id<Int,Bool>(1))}",
            "fn id<T>(x:T)->T{return 1} fn main(){}",
            "fn bad<T,T>(x:T){} fn main(){}",
            prefix + "fn g()->Result<Int,Bool>{return Ok(f()?)} fn main(){}",
            prefix + "fn g()->Int{match f(){Ok(n)=>return n,Err(e)=>print(e)}} fn main(){}",
        ]
        for text in programs:
            with self.subTest(text=text):
                self.src.write_bytes(text.encode())
                code,out,err = self.invoke(TOOL, "build", self.src.name, "-o", self.binary)
                self.assertEqual((code,out),(1,b""),err)
                self.assertRegex(err,rb"^case.ulg:\d+:\d+ E\d{3} ")
                self.assertFalse(self.binary.exists())


if __name__ == "__main__":
    result = unittest.TextTestRunner(verbosity=2).run(
        unittest.defaultTestLoader.loadTestsFromTestCase(RobustTypes))
    if not result.testsRun or result.skipped or not result.wasSuccessful():
        raise SystemExit(1)
