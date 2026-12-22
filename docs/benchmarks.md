# Measuring native ULang programs

The measurements below describe the original M6 candidate at
[`f373afd`](https://github.com/muhammad-ubaid1/ulang/commit/f373afd).
Later revisions changed runtime startup and file operations. Rerun
the harness when evaluating a newer revision.

The release check compares equivalent native programs. Each receives a
decimal iteration count and mode. Mode zero starts at 1 and applies
`state = state * 48271 % 2147483647` once per iteration. Mode one appends
each result to a growable vector and adds the elements in reverse order
to the last state, reducing modulo 2147483647 after every addition. Zero
iterations must print 1. Python integers supply independent expectations.
The largest product is below 2^47. Timings are descriptive and have no
pass threshold.

A list read must observe the original value if an index expression changes
the list. A direct index with a literal or local variable, a length query,
or an in-place push should not copy the receiver just to access it.

## Results on Linux x86-64

Measured in Codex Cloud on Debian 13, Linux 6.18.64, an AMD EPYC 7763
virtual machine with 3 visible CPUs, a 2-CPU quota and an 8 GiB cgroup
memory limit. Tools were rustc and Cargo 1.100.1, GCC 14.2.0, GNU ld 2.44
and Python 3.12.14. These measurements cover a single Linux machine.
See [raw samples](../benchmarks/linux-x64.json) for every observation.
Each pair is elapsed milliseconds and peak resident KiB.

| Build | Compile ms | Compile peak KiB | Executable bytes | Startup ms |
|---|---:|---:|---:|---:|
| ULang M6 | 735.368 | 151,228 | 4,549,256 | 2.007 |
| C | 111.167 | 16,384 | 16,104 | 1.235 |
| Rust | 332.285 | 122,908 | 4,501,800 | 2.772 |

| Workload | ULang ms | C ms | Rust ms | ULang peak KiB | C peak KiB | Rust peak KiB |
|---|---:|---:|---:|---:|---:|---:|
| 3,000,000 recurrence steps | 21.421 | 25.714 | 21.413 | 1,096 | 512 | 956 |
| 12,500 list elements | 4.779 | 2.911 | 2.764 | 1,096 | 640 | 1,088 |
| 25,000 list elements | 5.087 | 4.120 | 3.566 | 1,352 | 768 | 1,332 |
| 1,000,000 list elements | 33.191 | 24.851 | 31.030 | 9,032 | 8,320 | 9,012 |

Three builds use the same release compiler, removing the target executable
before each build. Compile times include backend invocation and linking.
Building the ULang compiler itself is outside the timed region. Startup
runs the same binary with arguments `0 0`, including launch, argument
parsing, the ULang worker thread where applicable, one printed line and
exit. Each runtime includes startup. One warmup precedes seven timed runs
per case. The harness rotates language order, reports median wall time and
the largest peak RSS among the timed samples. It verifies exact stdout,
exit status and the measurement record on each invocation.

The small Linux launcher uses CLOCK_MONOTONIC, posix_spawnp and wait4.
The peak is the high-water mark reported by Linux for the child, which
can include its largest waited-for descendant. It does not sum simultaneous
process memory. The driver and expected-value calculations are outside the
timed region. Binaries are unstripped with toolchain-default linking.
Differences in library linkage matter for size. The machine was shared,
without CPU pinning or cache flushing. For example, ULang compute runs
ranged from 15.76 to 91.07 ms. Small timing differences cannot establish a
ranking. The workloads cover scalar arithmetic and a flat list only.

## Copy investigation

The M5 baseline at `564e774` took 54.901 ms for 12,500 elements and
249.431 ms for 25,000. The latter ranged from 207.77 to 295.56 ms,
compared with 2.28 to 8.35 ms in M6. Inspection with `--emit-rust`
showed a full vector clone on every push and every indexed read.
The 25,000 reads alone requested about 5 GB of cumulative element
copying. Peak live memory hides that cost. The large case was omitted
for M5 because copying grew quadratically.

M6 can borrow a directly named list, array or Bytes for a simple access.
The selected element still has independent value semantics. For a
potentially effectful index the emitter preserves the original snapshot.
The reference interpreter still copies. Complex receivers, nested
collections, indexing with arithmetic expressions and depth checks may
remain expensive. The benchmark only characterizes the measured cases.

## Reproduce

Run in a full Git checkout on Linux with GCC, Git, stable Rust and
Python 3.9+. The standard suite does not require a benchmark run.

```sh
cargo build --release --locked
python3 benchmarks/bench.py
```

To include the old compiler on the two smaller list cases, run these
commands once from the checkout root. Use an unused worktree path.

```sh
git worktree add --detach target/m5-source 564e774
cargo build --manifest-path target/m5-source/Cargo.toml --target-dir target/m5-build --release --locked
python3 benchmarks/bench.py --baseline target/m5-build/release/ulang
```

The runner writes `target/bench.json` and uses a temporary directory for
its binaries. For the recorded run the baseline was built at `564e774`
and saved as `target/m6/baseline` before changing the emitter. The driver
command was `python3 benchmarks/bench.py --baseline target/m6/baseline`.
The equivalent individual build commands below use fixed paths for inspection.

```sh
cc -std=c11 -O2 -Wall -Wextra -Werror benchmarks/measure.c -o target/measure
target/release/ulang build benchmarks/work.ulg --release -o target/bench-ulg
cc -std=c11 -O2 -Wall -Wextra -Werror benchmarks/work.c -o target/bench-c
rustc --edition=2021 -O -C overflow-checks=yes benchmarks/work.rs -o target/bench-rust
target/measure target/bench-ulg 25000 1
```

Use the same arguments for each executable. The five pairs are `0 0`,
`3000000 0`, `12500 1`, `25000 1` and `1000000 1`. The last command
above prints `1443269017` on stdout. The launcher prints elapsed ms and
peak KiB on stderr. Compare ULang's checked arithmetic with Rust's enabled
overflow checks and C's bounded signed calculations. All three programs
grow the list dynamically, use the same recurrence and print one checksum.
