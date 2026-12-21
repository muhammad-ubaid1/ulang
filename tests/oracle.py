"""Run a deterministic, independent numeric oracle against both ULang engines."""
from pathlib import Path
import random
import subprocess
import sys
import tempfile

rng = random.Random(12345)
tool = Path(sys.argv[1]).resolve()
cases = {"8-3-2": 3, "(2+3)*4": 20, "-7/3": -2, "-7%3": -1,
         "true != false": "true", "1_234": 1234, "(-2 +\n 3)": 1,
         "2*3+4": 10, "-9223372036854775808": -(2**63)}
while len(cases) < 128:
    a = rng.randint(-100000, 100000)
    b = rng.choice([-1, 1]) * rng.randint(1, 999)
    q = (abs(a) // abs(b)) * (-1 if (a < 0) != (b < 0) else 1)
    op = rng.choice("+-*/%")
    cases[f"{a} {op} {b}"] = {"+": a+b, "-": a-b, "*": a*b, "/": q, "%": a-q*b}[op]

def execute(*args):
    result = subprocess.run(args, capture_output=True, text=True, timeout=60)
    assert result.returncode == 0 and not result.stderr, result
    return result.stdout

with tempfile.TemporaryDirectory(prefix="ulang tests ") as folder:
    source = Path(folder) / "numbers.ulg"
    binary = Path(folder) / "numbers.exe"
    source.write_text("fn main() { // oracle\n" + "".join(f"print({x})\n" for x in cases) + "}\n")
    expected = "".join(f"{v}\n" for v in cases.values())
    assert execute(tool, "interpret", source) == expected
    for flags in [[], ["--release"]]:
        assert execute(tool, "build", source, "-o", binary, *flags) == ""
        assert execute(binary) == expected
    print(f"{len(cases)} expressions passed in interpreter and both native modes")
