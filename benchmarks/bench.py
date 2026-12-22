"""Linux benchmark runner. Build the release compiler before running this file."""
import argparse
import json
import os
from pathlib import Path
import platform
import statistics
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
CASES = {"startup": (0, 0), "compute": (3_000_000, 0),
         "small": (12_500, 1), "list": (25_000, 1), "large": (1_000_000, 1)}


def expected(n, mode):
    # The list sum is order independent. Accumulate online without a vector.
    state = 1
    total = 0
    for _ in range(n):
        state = (state * 48271) % 2147483647
        if mode:
            total += state
    return f"{(total + state) % 2147483647}\n".encode()


def checked(command, output):
    proc = subprocess.run(command, capture_output=True, timeout=120)
    if proc.returncode or proc.stdout != output:
        raise RuntimeError((command, proc.returncode, proc.stdout, proc.stderr))
    return proc.stderr


def measure(launcher, command, output):
    stderr = checked([launcher, *command], output)
    fields = stderr.split()
    if len(fields) != 2:
        raise RuntimeError((command, stderr))
    ms, kib = float(fields[0]), int(fields[1])
    if ms <= 0 or kib < 0:
        raise RuntimeError("invalid timing or RSS")
    return ms, kib


def host():
    def version(*cmd):
        return subprocess.check_output(cmd, text=True).splitlines()[0]

    def read(path):
        p = Path("/sys/fs/cgroup") / path
        return p.read_text().strip() if p.is_file() else None

    cpu = next(line.split(":", 1)[1].strip()
               for line in Path("/proc/cpuinfo").read_text().splitlines()
               if line.startswith("model name"))
    return dict(kernel=platform.release(), arch=platform.machine(), cpu=cpu,
                visible_cpus=os.cpu_count(), cpu_max=read("cpu.max"),
                memory_max=read("memory.max"), python=platform.python_version(),
                cc=version("cc", "--version"), rustc=version("rustc", "-V"),
                ld=version("ld", "-v"))


def benchmark(folder, baseline):
    launcher = folder / "measure"
    subprocess.run(["cc", "-std=c11", "-O2", "-Wall", "-Wextra", "-Werror",
                    "benchmarks/measure.c", "-o", launcher], check=True, timeout=60)
    builds = {
        "ulang": ["target/release/ulang", "build", "benchmarks/work.ulg", "--release"],
        "c": ["cc", "-std=c11", "-O2", "-Wall", "-Wextra", "-Werror", "benchmarks/work.c"],
        "rust": ["rustc", "--edition=2021", "-O", "-C", "overflow-checks=yes", "benchmarks/work.rs"],
    }
    if baseline:
        builds["before"] = [baseline, *builds["ulang"][1:]]
    data = {"host": host(), "cases": CASES, "results": {}}
    results = data["results"]
    for name in builds:
        results[name] = {"compile": [], "runs": {}}
    # Rotate the first language to reduce order bias, including for rebuilds.
    def rounds(names, count):
        for i in range(count):
            yield from names[i % len(names):] + names[:i % len(names)]

    for name in rounds(list(builds), 3):
        binary = folder / name
        binary.unlink(missing_ok=True)
        sample = measure(launcher, [*builds[name], "-o", binary], b"")
        results[name]["compile"].append(sample)
        results[name]["bytes"] = binary.stat().st_size
    for case, (n, mode) in CASES.items():
        output = expected(n, mode)
        names = [k for k in builds if k != "before" or case in ("small", "list")]
        for name in names:
            measure(launcher, [folder / name, str(n), str(mode)], output)
            results[name]["runs"][case] = []
        for name in rounds(names, 7):
            sample = measure(launcher, [folder / name, str(n), str(mode)], output)
            results[name]["runs"][case].append(sample)
    return data


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path, help="optional M5 compiler executable")
    opts = parser.parse_args()
    if not sys.platform.startswith("linux"):
        parser.error("the measurement launcher requires Linux wait4")
    baseline = opts.baseline.resolve() if opts.baseline else None
    os.chdir(ROOT)
    with tempfile.TemporaryDirectory(dir=ROOT / "target", prefix="m6-bench-") as directory:
        report = benchmark(Path(directory), baseline)
    path = ROOT / "target" / "bench.json"
    path.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(report["host"])
    for name, result in report["results"].items():
        print(name, result["bytes"], "bytes")
        for case, samples in [("compile", result["compile"]), *result["runs"].items()]:
            ms, rss = zip(*samples)
            print(f"  {case}: {statistics.median(ms):.3f} ms, max {max(rss)} KiB")
    print(path)


if __name__ == "__main__":
    main()
