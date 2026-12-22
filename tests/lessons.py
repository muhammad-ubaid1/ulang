"""Execute the numbered lessons and check the source and output printed in the book."""
from pathlib import Path
import re
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
EXAMPLES = ROOT / "examples/learn"
TOOL = Path(sys.argv[1]).resolve()

# The first case is the printed example. Keep the expectations independent
# of both the chapter text and any output from the ULang implementation.
# Each case is (program arguments, stdin, expected stdout).
CASES = {
    "01_hello_world": [([], "", "Hello, World!\n")],
    "02_variables": [([], "", "Ada\n3\n5\ntrue\n")],
    "03_arithmetic": [([], "", "2\n5\n14\n20\n")],
    "04_booleans": [([], "", "true\nfalse\ntrue\n")],
    "05_if_else": [([], "", "Ticket purchased\n50\n")],
    "06_else_if": [([], "", "B\n")],
    "07_while": [([], "", "3\n2\n1\nGo!\n")],
    "08_for": [([], "", "1\n3\n6\n10\n15\n")],
    "09_loop_control": [([], "", "1\n3\n5\n")],
    "10_functions": [([], "", "Hello, Ada!\nHello, Lin!\n")],
    "11_return": [([], "", "700\n100\n")],
    "12_factorial": [([], "", "24\n1\n")],
    "13_gcd": [([], "", "6\n7\n")],
    "14_lists": [([], "", "3\n12\n31\n")],
    "15_arrays": [([], "", "0\n2\n1\n1\n")],
    "16_slices": [([], "", "20\n99\n2\n3\n")],
    "17_records": [([], "", "Ada\n7\n9\n")],
    "18_grid": [([], "", "6\n15\n")],
    "19_option": [([], "", "blue\nno color\n")],
    "20_stack": [([], "", "third\nsecond\nfirst\ntrue\n")],
    "21_queue": [([], "", "Ada\nLin\nSam\n")],
    "22_set": [([], "", "red\nblue\ngreen\n3\n")],
    "23_map": [([], "", "tea\n3\ncake\n1\n")],
    "24_unicode": [([], "", "3\n7\nA\nπ\n😀\nAπ😀\n")],
    "25_result": [([], "", "10\ninvalid Int\nnegative quantity\n")],
    "26_input": [([], "4\n6\n", "10\n"), ([], "", "0\n"), ([], "3\r\nbad\n", "invalid Int\n")],
    "27_arguments": [(["Ada Lovelace", "Lin"], "", "Hello, Ada Lovelace!\nHello, Lin!\n"),
                     ([], "", "Hello, guest!\n")],
    "28_files": [(["examples/learn/input.txt"], "", "4\n"),
                 (["missing.txt"], "", "file not found\n"), ([], "", "supply one filename\n")],
    "29_enums": [([], "", "3\n5\n0\n")],
    "30_generics": [([], "", "7\nready\n")],
    "31_linked_list": [([], "", "Ada\nLin\nSam\n")],
    "32_tests": [([], "", "150\n")],
    "33_tree": [([], "", "root\nnotes\nphotos\ntrip\nmusic\n5\n")],
    "34_binary_tree": [([], "", "2\n4\n5\n6\n")],
    "35_search_tree": [([], "", "5\ntrue\nfalse\n")],
    "36_min_heap": [([], "", "1\n2\n2\n5\n8\n")],
    "37_trie": [([], "", "true\nfalse\ntrue\nfalse\n"),
                (["tea", "to", "te", "π", ""], "", "true\ntrue\nfalse\ntrue\nfalse\n")],
    "38_avl": [([], "", "20\n2\n10\n20\n30\n")],
    "39_components": [([], "", "3\n2\n1\n")],
    "40_bfs": [([], "", "0\n1\n1\n2\n3\n-1\n")],
    "41_dag": [([], "", "0\n1\n2\n3\ncycle\n")],
    "42_bipartite": [([], "", "true\nfalse\n")],
    "43_dijkstra": [([], "", "0\n3\n1\n4\n-1\n")],
    "44_spanning_tree": [([], "", "4\ndisconnected\n")],
}


def check_book():
    if {file.stem for file in EXAMPLES.glob("*.ulg")} != set(CASES):
        raise AssertionError("lesson files and independent cases disagree")
    snippets = []
    for chapter in sorted((ROOT / "docs/learn").glob("*.md")):
        text = chapter.read_text(encoding="utf-8")
        code = re.findall(r"^```ulg\n(.*?)^```$", text, re.M | re.S)
        output = re.findall(r"^```output\n(.*?)^```$", text, re.M | re.S)
        if not code or len(code) != len(output):
            raise AssertionError(f"missing listing or output in {chapter}")
        snippets.extend(zip(code, output))
    if len(snippets) != len(CASES):
        raise AssertionError("incomplete lesson coverage")
    for (name, cases), (code, output) in zip(CASES.items(), snippets):
        if code != (EXAMPLES / (name + ".ulg")).read_text(encoding="utf-8"):
            raise AssertionError(f"source mismatch in {name}")
        if output != cases[0][2]:
            raise AssertionError(f"output mismatch in {name}")


def expect(folder, command, data="", output=""):
    result = subprocess.run(command, cwd=folder, input=data.encode(), capture_output=True, timeout=90)
    if (result.returncode, result.stdout, result.stderr) != (0, output.encode(), b""):
        raise AssertionError((command, result, output))


def run(folder):
    sample = folder / "examples/learn/input.txt"
    sample.parent.mkdir(parents=True)
    sample.write_bytes((EXAMPLES / "input.txt").read_bytes())
    for name, cases in CASES.items():
        source = EXAMPLES / (name + ".ulg")
        expect(folder, [TOOL, "fmt", source, "--check"])
        expect(folder, [TOOL, "check", source])
        if name == "32_tests":
            expect(folder, [TOOL, "test", source], output="ok test_regular\nok test_boundary\n")
        if 33 <= int(name[:2]) <= 44:
            expect(folder, [TOOL, "test", source], output="ok test_edges\n")
        for mode in ["interpret", "debug", "release"]:
            if mode == "interpret":
                command = [TOOL, "interpret", source, "--"]
            else:
                binary = folder / f"{name}-{mode}.exe"
                flags = ["--release"] if mode == "release" else []
                expect(folder, [TOOL, "build", source, "-o", binary, *flags])
                command = [binary]
            for args, data, output in cases:
                expect(folder, [*command, *args], data, output)
    print(f"{len(CASES)} lessons and {sum(map(len, CASES.values()))} cases passed in all three modes")


if __name__ == "__main__":
    check_book()
    with tempfile.TemporaryDirectory(prefix="ULang lessons ") as tmp:
        run(Path(tmp))
