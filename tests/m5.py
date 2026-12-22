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
