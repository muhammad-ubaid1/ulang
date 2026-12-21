"""Bounded differential and rejection checks. Run via verify.py or pass a compiler."""
from pathlib import Path
import random
import subprocess
import sys
import tempfile

MIN, MAX = -(2**63), 2**63 - 1
SEED = 72041


def arithmetic(a, op, b):
    """Python integers, with ULang bounds enforced at each operation."""
    if op in "/%":
        if b == 0:
            raise ZeroDivisionError
        if a == MIN and b == -1:
            raise OverflowError
        quotient = abs(a) // abs(b)
        if (a < 0) != (b < 0):
            quotient = -quotient
        value = quotient if op == "/" else a - quotient * b
    else:
        value = {"+": a + b, "-": a - b, "*": a * b}[op]
    if not MIN <= value <= MAX:
        raise OverflowError
    return value


def expressions(rng, count):
    cases = {}
    while len(cases) < count:
        a, b, c = (rng.randint(-50000, 50000) for _ in range(3))
        first, second = (rng.choice("+-*/%") for _ in range(2))
        try:
            result = arithmetic(arithmetic(a, first, b), second, c)
        except ArithmeticError:
            continue
        cases[f"({a} {first} {b}) {second} {c}"] = result
    return list(cases.items())


def run(folder, *args):
    return subprocess.run(args, cwd=folder, capture_output=True, timeout=60, check=False)


def verify(folder, tool, source, stdout, status=0, stderr=""):
    path = folder / "case.ulg"
    path.write_bytes(source.encode())
    binary = folder / "standalone.exe"
    expected = (status, stdout.encode(), stderr.encode())

    def compare(command, want):
        p = run(folder, *command)
        actual = p.returncode, p.stdout, p.stderr
        if actual != want:
            raise AssertionError((command, actual, want, source))

    compare([tool, "interpret", path.name], expected)
    for flags in [[], ["--release"]]:
        compare([tool, "build", path.name, "-o", binary, *flags], (0, b"", b""))
        compare([binary], expected)


def differential(folder, tool, rng, count):
    cases = expressions(rng, count)
    for offset in range(0, count, 80):
        body, expected = [], []
        for i, (expr, result) in enumerate(cases[offset:offset + 80]):
            # Change both the grouping and the binding name, preserving the value.
            body.extend([f"let x{i} = {expr}", f"print(x{i})",
                         f"let renamed_{i} = (({expr}))", f"print(renamed_{i})"])
            expected.append(f"{result}\n{result}\n")
        verify(folder, tool, "fn main(){\n" + "\n".join(body) + "\n}", "".join(expected))
    print(f"{count} distinct arithmetic trees and {count} renamed, parenthesized variants passed")

    boundaries = [(MIN, "/", -1), (MIN, "%", -1), (MAX, "+", 1), (MIN, "-", 1),
                  (MAX, "*", 2), (0, "/", 0), (-1, "%", 0)]
    for a, op, b in boundaries:
        try:
            arithmetic(a, op, b)
        except ZeroDivisionError:
            reason = "R002 zero divisor"
        except OverflowError:
            reason = "R001 overflow"
        else:
            raise AssertionError("oracle failed to identify a trap")
        prefix = f"print({a} "
        source = f"fn main(){{print(81)\n{prefix}{op} {b})\n}}"
        verify(folder, tool, source, "81\n", 3, f"case.ulg:2:{len(prefix)+1} {reason}\n")
    print(f"{len(boundaries)} oracle traps passed in all three modes")


def rejection(folder, tool, rng, count):
    path = folder / "mutant.ulg"
    original = b"fn main(){let x=3+4;print(x)}"
    mutants = [original[:i] + b"@" + original[i:] for i in range(len(original) + 1)]
    # The final invalid token makes even an accidentally valid random program invalid.
    arbitrary = [rng.randbytes(rng.randrange(512)) + b"\n@" for _ in range(count)]
    alphabet = b"123x-+/%*() <>!=;\n"
    fragments = [b"fn main(){print(" + bytes(rng.choices(alphabet, k=50)) + b"\n@)}"
                 for _ in range(count)]
    for i, data in enumerate(mutants + arbitrary + fragments):
        path.write_bytes(data)
        p = run(folder, tool, "check", path.name)
        if (p.returncode != 1 or p.stdout or not p.stderr.startswith(b"mutant.ulg:")
                or len(p.stderr) > 2048 or b"panicked" in p.stderr):
            raise AssertionError((SEED, i, data, p))
    print(f"{len(mutants)} mutations, {count} byte inputs and {count} parser fragments rejected")


if __name__ == "__main__":
    compiler = Path(sys.argv[1]).resolve()
    scale = 10 if "--extended" in sys.argv[2:] else 1
    print(f"Property seed {SEED}")
    randomizer = random.Random(SEED)
    with tempfile.TemporaryDirectory(prefix="ULang properties ") as tmp:
        root = Path(tmp)
        differential(root, compiler, randomizer, 160 * scale)
        rejection(root, compiler, randomizer, 128 * scale)
