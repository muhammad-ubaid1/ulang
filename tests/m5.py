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

    def test_documentation(self):
        readme=(ROOT/"README.md").read_text(encoding="utf8")
        fence="```"
        examples=[part.split(fence)[0] for part in readme.split(fence+"rust\n")[1:]]
        outputs=["14\ntrue\n","2\n5\n","15\n","10\n99\n","Ada\nLin\n4\n",
                 "43\n","hi\n42\n","2\ndone\n"]
        self.assertEqual(len(examples),len(outputs))
        for source,expected in zip(examples,outputs):
            self.write("readme.ulg",source)
            self.ok("interpret","readme.ulg",out=expected)
            self.ok("run","readme.ulg",out=expected)

    def test_words(self):
        shutil.copytree(ROOT / "examples/word count", self.root / "word count")
        self.write("my input.txt", "x π\r\nthird\tfourth\n")
        self.ok("test","word count",out="ok test_count\n")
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

    def test_new_fmt_test(self):
        self.ok("new","fresh project")
        self.ok("test","fresh project",out="ok test_example\n")
        self.assertNotEqual(self.invoke(TOOL,"new","fresh project")[0],0)
        for nl in ["\n","\r\n"]:
            raw=nl.join(["fn main(){","  // } comment",'print("{ // hi")   ',"}",""])
            self.write("fmt.ulg",raw)
            self.assertEqual(self.invoke(TOOL,"fmt","fmt.ulg","--check")[0],1)
            self.ok("fmt","fmt.ulg")
            self.ok("fmt","fmt.ulg","--check")
            self.ok("fmt","fmt.ulg")
            expected=nl.join(["fn main(){","    // } comment",'    print("{ // hi")',"}",""])
            self.assertEqual((self.root/"fmt.ulg").read_bytes(),expected.encode())
            self.ok("interpret","fmt.ulg",out="{ // hi\n")
        self.write("suite.ulg","fn test_bad(){assert(false)}")
        self.assertEqual(self.invoke(TOOL,"test","suite.ulg"),(3,b"",b"suite.ulg:1:15 R007 assertion failed\n"))
        self.write("suite.ulg","fn main(){print(1)}")
        self.assertEqual(self.invoke(TOOL,"test","suite.ulg")[:2],(1,b""))

    def invalid(self,name):
        code,out,err=self.invoke(TOOL,"check",name,"--json")
        self.assertEqual((code,out),(1,b""),err)
        self.assertRegex(json.loads(err)["code"],r"^E\d{3}$")

    def test_constants(self):
        self.write("app.ulg","const K:Int=2+3*4\nfn main(){const C=K+1;print(C)}")
        self.engines("app.ulg","15\n")
        for value in ["1/0","9223372036854775807+1","read_int()","missing","true+1"]:
            self.write("bad.ulg",f"const A={value}\nfn main(){{}}")
            self.invalid("bad.ulg")

    def test_library(self):
        self.write("app.ulg",'''fn main(){
            let file=path_join(".", "new file.txt")
            match write_text(file,"π"){Ok(done)=>print(done),Err(e)=>print(e)}
            print(exists(file))
            match read_text(file){Ok(s)=>print(s),Err(e)=>print(e)}
            print(env("ULANG_NONEXISTENT_TEST_4673").is_none())
            print(unix_time()>0);print(random(0))
            let a=sorted([5,2,3,2])
            print(a[0]);print(search(a,3));print(search(a,4));print(abs(-4))
        }''')
        self.engines("app.ulg","true\ntrue\nπ\ntrue\ntrue\n1442695040888963407\n2\n2\n-1\n4\n")

    def test_widths(self):
        src=["fn main(){"]
        expected=[]
        for sign in ["i","u"]:
            for bits in [8,16,32,64]:
                t=sign+str(bits)
                low=-(1<<(bits-1)) if sign=="i" else 0
                high=(1<<(bits-(sign=="i")))-1
                src += [f"let v{t}:{t}={high}{t}", f"print(v{t})",
                        f"print(wrapping_add(v{t},1{t}))", f"print({low}{t})",
                        f"print(shr(v{t},1))"]
                expected.extend([high,low,low,high>>1])
        src+=["print(bit_and(7u8,3u8));print(bit_not(0i8));print(shl(1u16,15))","}"]
        self.write("n.ulg","\n".join(src))
        self.engines("n.ulg","".join(str(n)+"\n" for n in expected+[3,-1,32768]))

    def test_float_cast(self):
        self.write("n.ulg", """fn main(){
            let f:Float=1.5
            print(f*2.0);print(1.0/0.0);print(-0.0)
            let nan=0.0/0.0
            print(nan);print(nan==nan);print(nan<1.0)
            print(sqrt(9.0));print(Int(-3.9));print(Float(4u8))
            match to_u8(256){Ok(n)=>print(n),Err(e)=>print(e)}
            match to_i16(255u8){Ok(n)=>print(n),Err(e)=>print(e)}
            match to_int(nan){Ok(n)=>print(n),Err(e)=>print(e)}
        }""")
        self.engines("n.ulg","3\ninf\n-0\nNaN\nfalse\nfalse\n3\n-3\n4\nconversion out of range\n255\nconversion out of range\n")

    def test_bad_numbers(self):
        for expr in ["256u8","128i8","1i8+2","1u64+1i64","1.0+1","-1u8","1_i8","shl(1,2i8)"]:
            self.write("n.ulg","fn main(){print("+expr+")}")
            self.invalid("n.ulg")
        for expr,code in [("127i8+1i8","R001"),("0u8-1u8","R001"),
                          ("-128i8%-1i8","R001"),("1u32/0u32","R002"),
                          ("shl(1u8,8)","R009"),("shr(1,-1)","R009"),("u8(-1)","R008")]:
            self.write("n.ulg","fn main(){print("+expr+")}")
            self.ok("check","n.ulg")
            for mode in [["interpret"],["run"],["run","--release"]]:
                r=self.invoke(TOOL,mode[0],"n.ulg",*mode[1:])
                self.assertEqual(r[:2],(3,b""),r)
                self.assertIn(code.encode(),r[2])

    def test_namespaces(self):
        self.write("main.ulg","import a\nimport b\nfn main(){print(a.f()+b.f()+a.K)}")
        self.write("a.ulg","pub const K:Int=10\npub fn f()->Int{return local()}\nfn local()->Int{return K}")
        self.write("b.ulg","pub fn f()->Int{return local()}\nfn local()->Int{return 2}")
        self.engines("main.ulg","22\n")
        self.write("main.ulg","import a\nfn helper()->Int{return 0}\nfn main(){print(a.f())}")
        self.write("a.ulg","pub fn f()->Int{return helper()}")
        self.invalid("main.ulg")

    def test_exported_types(self):
        self.write("a.ulg","pub struct Point {x:Int}\npub enum Color {Red,Blue}")
        self.write("main.ulg","""import a
        fn show(c:a.Color){match c{a.Red=>print(1),a.Blue=>print(2)}}
        fn main(){
            let p=a.Point{x:5}
            print(p.x)
            show(a.Blue)
        }""")
        self.engines("main.ulg","5\n2\n")

    def test_const_shadowing(self):
        for source in ["fn main(){let n=1;const n=2;print(n)}",
                       "const n=1\nfn main(){let n=2;print(n)}",
                       "fn main(){const n=1;let n=2;print(n)}"]:
            self.write("bad.ulg",source)
            self.invalid("bad.ulg")

    def test_more_numbers(self):
        self.write("n.ulg","""const FULL:u64 = 18446744073709551615u64
        const RATE:Float = 1.25 * 2.0
        fn main(){
            print(wrapping_mul(FULL,FULL))
            print(wrapping_sub(0u32,1u32))
            print(bit_xor(7u16,3u16))
            print(bit_or(1i32,2i32))
            print(shr(-4i8,1))
            print(RATE)
            print(-7i16/3i16);print(-7i16%3i16)
            print(0.0 == -0.0)
            print(to_string_test())
        }
        fn to_string_test()->Bool {
            match to_u64(18446744073709551616.0) {
                Ok(n)=>return false, Err(e)=>return true
            }
        }""")
        self.engines("n.ulg","1\n4294967295\n4\n3\n-2\n2.5\n-2\n-1\ntrue\ntrue\n")

    def test_module_assignment_diagnostic(self):
        self.write("a.ulg",'const K=1\npub fn f(){K="π"}')
        self.write("main.ulg","import a\nfn main(){a.f()}")
        self.invalid("main.ulg")

    def test_project_guards(self):
        self.write("app/main.ulg","import lib\nfn main(){lib.f()}")
        self.write("app/lib.ulg","pub fn f(){}")
        self.write("app/ULang.toml",'[package]\nname = "app"\nentry = "main.ulg"\n')
        for path in ["app/main.ulg","app/lib.ulg","app/ULang.toml"]:
            original=(self.root/path).read_bytes()
            self.assertEqual(self.invoke(TOOL,"build","app","-o",path)[0],2)
            self.assertEqual((self.root/path).read_bytes(),original)
        self.write("app/ULang.toml",'[package]\nname = "app"\nentry = "main.ulg"\n[dependencies]\nlib = "../outside"\n')
        self.reject("app")
        if os.name != "nt":
            self.write("outside.ulg","pub fn f(){}")
            self.write("app/start.ulg","import escape\nfn main(){escape.f()}")
            (self.root/"app/escape.ulg").symlink_to(self.root/"outside.ulg")
            self.reject("app/start.ulg")

    def test_module_binding_rules(self):
        for library, body in [
            ("pub fn x(){}", "let lib.x=2; print(lib.x)"),
            ("pub fn len()->Int{return 42}", "let lib=[1]; print(lib.len())"),
            ("pub const K=1\npub fn f(K:Int)->Int{return K}", "print(lib.f(7))"),
            ("pub const K=1\npub enum Color {K,Blue}", "print(lib.K)"),
            ("pub struct Float{n:Int}", ""),
            ("pub enum Bad{Some(Int),None}", ""),
            ("pub fn f(){(main)}", ""),
        ]:
            with self.subTest(library=library, body=body):
                self.write("lib.ulg", library)
                self.write("main.ulg", "import lib\nfn main(){" + body + "}")
                self.reject("main.ulg")
        self.write("lib.ulg", "pub fn f(){}")
        for src in ["const K=1\nfn main(){let K:Int=9;print(K)}",
                    "struct R{lib.f:Int} fn main(){let x=R{lib.f:1}}",
                    "const main=4\nfn main(){print(main)}"]:
            with self.subTest(src=src):
                self.write("main.ulg", "import lib\n" + src)
                self.reject("main.ulg")

    def test_module_lexical_context(self):
        self.write("lib.ulg", """pub fn f()->Int{return (g
        ())}
        fn g()->Int{return 3}
        pub struct Item {g:Int, f:Int}
        pub fn item()->Item{return Item{g:11,f:12}}""")
        self.write("main.ulg", """import lib
        fn f()->Int{return 5}
        fn main(){
            let f:Int=1
            print(f<2)
            print(f())
            print(lib.f())
            print(lib.item().g)
            print(lib.item().f)
        }""")
        self.engines("main.ulg", "true\n5\n3\n11\n12\n")

    def test_module_end(self):
        self.write("main.ulg", "import a\nimport b\nfn main(){}")
        self.write("a.ulg", "pub fn broken()")
        self.write("b.ulg", "{}")
        self.reject("main.ulg")
        for broken in ["fn broken(){", "const x =", "pub fn broken()"]:
            with self.subTest(broken=broken):
                self.write("a.ulg", broken)
                self.write("b.ulg", "fn next(){}")
                code, out, err = self.invoke(TOOL, "check", "main.ulg", "--json")
                self.assertEqual((code, out), (1, b""), err)
                d = json.loads(err)
                self.assertEqual((Path(d["file"]).name, d["line"], d["column"]),
                                 ("a.ulg", 1, len(broken)+1))

    def test_library_entry_isolation(self):
        self.write("lib.ulg", "pub fn f(){print((main\n()))}")
        self.write("main.ulg", "import lib\nfn main(){}")
        self.reject("main.ulg")
        self.write("lib.ulg", "pub fn f()->Int{return (main\n())}")
        self.write("main.ulg", "import lib\nfn main(){}")
        self.reject("main.ulg")
        self.write("lib.ulg", "pub fn f()->Int{return 2}\nfn test_hidden(){assert(false)}")
        self.write("main.ulg", "import lib\nfn test_root(){assert(lib.f()==2)}")
        self.ok("test", "main.ulg", out="ok test_root\n")

    def test_qualified_generic_diamond(self):
        self.write("base.ulg", "pub struct Boxed<T>{value:T}\npub const N=5")
        for name in ("a", "b"):
            self.write(name+".ulg", "import base\npub fn make()->base.Boxed<Int>{"
                       "return base.Boxed<Int>{value:base.N}}")
        self.write("main.ulg", """import a
        import b
        import base
        fn id<T>(v:T)->T{return v}
        fn main(){
            print(a.make()==b.make())
            print(id<base.Boxed<Int>>(b.make()).value)
        }""")
        self.engines("main.ulg", "true\n5\n")

    def test_constant_purity_and_limits(self):
        self.write("main.ulg", """const S="hi"+"!"
        const OK=false && (1/0==0)
        const NAN=0.0/0.0
        fn main(){
            print(S)
            print(OK)
            print(NAN!=NAN)
            {const X=1;print(X)}
            {const X=2;print(X)}
        }""")
        self.engines("main.ulg", "hi!\nfalse\ntrue\n1\n2\n")
        for expr in ['write_text("danger","bad")', 'call()', '127i8+1i8',
                     '0u8-1u8', 'true && (1/0==0)', '"'+("x"*4097)+'"']:
            self.write("main.ulg", "const C="+expr+"\nfn call()->Int{return 1} fn main(){}")
            self.invalid("main.ulg")
            self.assertFalse((self.root/"danger").exists())

    def test_cli_flag_scope(self):
        self.write("main.ulg", "fn main(){}\nfn test_a(){}")
        for command in ["test", "interpret", "check"]:
            with self.subTest(command=command):
                self.assertEqual(self.invoke(TOOL, command, "main.ulg", "--release")[:2],
                                 (2, b""))

    def test_json_path_and_related(self):
        name = "sample:1:2 E999 fake.ulg" if os.name != "nt" else "sample E999 fake.ulg"
        self.write(name, "fn main(){\r\nlet a=1\r\nlet a=2\r\n}")
        code, out, err = self.invoke(TOOL, "check", name, "--json")
        self.assertEqual((code, out), (1, b""))
        d = json.loads(err)
        self.assertEqual((d["file"], d["line"], d["column"], d["code"]),
                         (name, 3, 5, "E203"))
        self.assertIn("first declared", d["diagnostic"])
        self.assertIn(name+":2:5", d["diagnostic"])

    def test_manifest_validation(self):
        self.write("main.ulg", "fn main(){}")
        self.write("dep/ULang.toml", '[package]\nname="dep"\nentry="lib.ulg"')
        self.write("dep/lib.ulg", "pub fn f(){}")
        package = '[package]\nname="app"\nentry="main.ulg"\n'
        for extra in ['name="again"', '[package]', 'unknown="yes"',
                      '[dependencies]\nfn="dep"', '[dependencies]\ntrue="dep"',
                      '[dependencies]\nx="dep"\nx="dep"']:
            with self.subTest(extra=extra):
                self.write("ULang.toml", package + extra)
                self.reject("ULang.toml")
        self.write("main.ulg", "import dep\nfn main(){dep.f()}")
        self.write("dep.ulg", "pub fn f(){}")
        self.write("ULang.toml", package + '[dependencies]\ndep="dep"')
        self.reject("ULang.toml")

    def test_formatter_symlink(self):
        if os.name == "nt":
            # Windows symlink creation can require Developer Mode.
            self.write("real.ulg", "fn main(){\nprint(1)\n}")
            self.ok("fmt", "real.ulg")
        else:
            self.write("real.ulg", "fn main(){\nprint(1)\n}")
            link = self.root / "alias.ulg"
            link.symlink_to("real.ulg")
            self.ok("fmt", "alias.ulg")
            self.assertTrue(link.is_symlink())
        self.assertEqual((self.root/"real.ulg").read_bytes(), b"fn main(){\n    print(1)\n}")
        self.ok("fmt", "real.ulg", "--check")

    def test_integer_model(self):
        # Derive signed, fixed-width results from unbounded Python integers.
        lines = ["fn main(){"]
        expected = []
        for bits in (8, 16, 32, 64):
            modulus = 1 << bits
            for sign in ("i", "u"):
                suffix = sign + str(bits)
                lo = -(modulus // 2) if sign == "i" else 0
                hi = lo + modulus - 1
                x, y = (lo + 3, -7) if lo else (hi - 3, 7)
                a, b = f"({x}{suffix})", f"({y}{suffix})"
                q = abs(x) // abs(y)
                if (x < 0) != (y < 0):
                    q = -q
                for expr, value in [
                    (f"{a}/{b}", q), (f"{a}%{b}", x-q*y),
                    (f"wrapping_mul({a},{b})", x*y),
                    (f"wrapping_add({a},{b})", x+y),
                    (f"wrapping_sub({a},{b})", x-y),
                    (f"shl({a},{bits-1})", x << (bits-1)),
                    (f"shr({a},{bits-1})", x >> (bits-1)),
                    (f"bit_and({a},{b})", x & y),
                    (f"bit_or({a},{b})", x | y),
                    (f"bit_xor({a},{b})", x ^ y),
                    (f"bit_not({a})", ~x),
                ]:
                    lines.append(f"print({expr})")
                    expected.append(str((value-lo) % modulus + lo))
        self.write("model.ulg", "\n".join(lines + ["}"]))
        self.engines("model.ulg", "\n".join(expected) + "\n")

    def test_float_boundaries(self):
        self.write("edge.ulg", """fn main(){
            print(Float(9007199254740993))
            print(Float(9007199254740995))
            print(1.0 / -0.0)
            print(-7.5 % 2.0)
            print(u8(-0.9))
            print(Int(-9223372036854775808.0))
            match to_i64(9223372036854775808.0){Ok(n)=>print(n),Err(e)=>print(e)}
            match to_u8(1.0/0.0){Ok(n)=>print(n),Err(e)=>print(e)}
            let a=[0.0/0.0]
            print(a==a)
        }""")
        self.engines("edge.ulg", "9007199254740992\n9007199254740996\n-inf\n-1.5\n0\n"
                     "-9223372036854775808\nconversion out of range\nconversion out of range\nfalse\n")

    def test_diagnostic_spans(self):
        self.write("main.ulg", "import lib\nfn main(){lib.f()}")
        self.write("lib.ulg", "pub fn f(){\r\nlet π=1\r\n}")
        self.invalid("main.ulg")
        self.write("lib.ulg", 'pub fn f(){\r\nlet abc="π"\r\nlet abc=2\r\n}')
        code, out, err = self.invoke(TOOL, "check", "main.ulg", "--json")
        self.assertEqual((code, out), (1, b""))
        d = json.loads(err)
        self.assertEqual((Path(d["file"]).name, d["code"]), ("lib.ulg", "E203"))
        self.assertEqual((d["line"], d["column"], d["end_line"], d["end_column"]),
                         (3, 5, 3, 8))
        self.assertEqual(len(d["related"]), 1)
        prev = d["related"][0]
        self.assertEqual((prev["file"], prev["line"], prev["column"], prev["end_column"]),
                         (d["file"], 2, 5, 8))
        self.write("main.ulg", "import lib\nimport lib\nfn main(){}")
        d = json.loads(self.invoke(TOOL, "check", "main.ulg", "--json")[2])
        self.assertEqual((d["code"], d["line"], d["column"]), ("E220", 2, 8))

    def test_imported_lexical_error(self):
        self.write("main.ulg", "import lib\nfn main(){print(lib.get())}")
        self.write("lib.ulg", "pub const A=2i8\np@ub fn get()->i8{return A}")
        code, out, err = self.invoke(TOOL, "check", "main.ulg", "--json")
        self.assertEqual((code, out), (1, b""))
        d = json.loads(err)
        self.assertEqual((Path(d["file"]).name, d["line"], d["column"], d["code"]),
                         ("lib.ulg", 2, 2, "E104"))

    def test_module_trap(self):
        self.write("a.ulg","pub fn fail(){\r\n    print(1/0)\r\n}")
        self.write("main.ulg","import a\nfn main(){a.fail()}")
        for mode in ["interpret","run"]:
            code,out,err=self.invoke(TOOL,mode,"main.ulg")
            self.assertEqual((code,out),(3,b""),err)
            self.assertTrue(err.endswith(b"a.ulg:2:12 R002 zero divisor\n"),err)


if __name__ == "__main__":
    suite = unittest.defaultTestLoader.loadTestsFromTestCase(Projects)
    result = unittest.TextTestRunner(verbosity=2).run(suite)
    if not result.testsRun or result.skipped or not result.wasSuccessful():
        raise SystemExit(1)
