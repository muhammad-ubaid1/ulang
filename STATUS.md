# ULang 0.1.0 — post-M6 integrity review

The baseline at `9c834ee` failed 13 integrity subcases per compiler profile
on Cloud Debian 13. The Linux four-byte limit changed `old` to `repl`
and an invalid argument redirected a successful save to a different file.
The focused repairs passed 11 integrity groups and six gallery programs
with both compiler profiles. Full standard, extended and fresh checkout
verification is in progress. The record below describes the earlier M6
revision only.

# ULang 0.1.0 — M6 release candidate complete

## Scope

This untagged source candidate retains the CLI version and source syntax.
The [M5 handoff](https://github.com/muhammad-ubaid1/ulang/blob/564e774/STATUS.md)
records the earlier compiler and library work. No release has been packaged,
tagged or published.

- `src/emitter.rs` now borrows a directly named sequence for eligible
  accesses. The new emitter regression failed on M5. It now passes, and
  potentially mutating indices still read the original snapshot.
- `tests/m6.py`, `tests/fault_injection.py` and `verify.py` exercise both
  compiler profiles, standalone binaries, tutorial examples, catalogue
  coverage and deliberate fault detection. Existing test suites remain
  intact. No new Cargo dependencies were introduced.
- `benchmarks/` contains the workload in ULang, C and Rust, a Linux
  measurement launcher, a Python driver and the raw measurements.
  [Benchmark results](docs/benchmarks.md) include exact commands and limits.
- [Changelog](CHANGELOG.md), [reference index](docs/index.md),
  [installation](docs/install.md), [C tutorial](docs/c-tutorial.md),
  [errors](docs/errors.md) and [compatibility](docs/compatibility.md)
  accompany updates to README, contributor guidance, architecture,
  decisions, rule coverage, testing and limitations.

## Verification

The standard suite passed on Cloud Linux and in both fresh checkouts of
[the candidate](https://github.com/muhammad-ubaid1/ulang/commit/f373afd189f38227a3d8b7cae5712576fd297aee).
Both jobs in [GitHub Actions run 51112606311](https://github.com/muhammad-ubaid1/ulang/actions/runs/51112606311)
ran `python verify.py`. All three environments used Rust and Cargo 1.100.1.

| Environment | Host | Python | Toolchain |
|---|---|---|---|
| Cloud Debian 13 | x86-64 Linux | 3.12.14 | GCC 14.2.0 |
| [Ubuntu 26.04](https://github.com/muhammad-ubaid1/ulang/actions/runs/51112606311/job/157836654538) | x86-64 Linux | 3.12.16 | GCC 15.2.0 |
| [Windows 2025 VS 2026](https://github.com/muhammad-ubaid1/ulang/actions/runs/51112606311/job/157836655082) | x64 Windows | 3.12.10 | MSVC |

| Standard suite per environment | Passed | Failed | Skipped |
|---|---:|---:|---:|
| Debug Rust unit / acceptance / compiler / control flow / data | 45 + 13 + 4 + 1 + 2 | 0 | 0 |
| Release Rust, same breakdown | 45 + 13 + 4 + 1 + 2 | 0 | 0 |
| M2 groups, debug / release | 13 + 13 | 0 | 0 |
| M3 groups, debug / release | 14 + 14 | 0 | 0 |
| M4 groups, debug / release | 15 + 15 | 0 | 0 |
| M5 groups, debug / release | 32 + 32 | 0 | 0 |
| M6 groups, debug / release | 6 + 6 | 0 | 0 |
| Arithmetic oracle | 128 | 0 | 0 |
| Arithmetic trees / variants / traps | 160 + 160 + 7 | 0 | 0 |
| Rejected mutations / byte inputs / parser fragments | 30 + 128 + 128 | 0 | 0 |
| Fault detection / standalone hello | 1 + 1 | 0 | 0 |

The 130 Rust tests and 160 Python groups include both compiler profiles.
Within a group we count comparisons across the interpreter and debug and
optimized native programs once. Unix symlink probes run on Linux only.
The disposable control compiled a clean copy and then replaced native
addition with subtraction. The interpreter still printed 14 and true,
the faulty native program printed -10 and false, and the independent
oracle failed at the native comparison as required.

## Reproduction and demonstration

Commands run at the repository root on Cloud Linux follow.

```sh
cargo fmt --all
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
sh verify.sh
```

The shell wrapper invokes `python3 verify.py`. The runner executes the
following checks, using the platform executable suffix on Windows.

```sh
cargo fmt --all -- --check
rustfmt --edition 2021 --check src/runtime.rs benchmarks/work.rs
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test --workspace --release --locked
cargo build --release --locked
python3 tests/oracle.py target/release/ulang
python3 tests/properties.py target/release/ulang
for profile in debug release; do
    for suite in m2 m3 m4 m5 m6; do
        python3 "tests/$suite.py" "target/$profile/ulang"
    done
done
python3 tests/fault_injection.py
target/release/ulang build examples/hello.ulg -o target/hello
target/hello
```

The final standalone binary exited successfully with this stdout.

```text
14
true
```

Additional checks used larger arithmetic, rejection and collection samples
on Cloud Linux with the release compiler. These separate runs include cases
from the standard suite and are excluded from the totals above.

```sh
python3 tests/properties.py target/release/ulang --extended
python3 tests/m3.py target/release/ulang --extended
```

| Additional Linux suite | Passed | Failed | Skipped |
|---|---:|---:|---:|
| Trees / variants / traps, seed 72041 | 1,600 + 1,600 + 7 | 0 | 0 |
| Mutations / byte inputs / parser fragments | 30 + 1,280 + 1,280 | 0 | 0 |
| M3 groups, including 10 list batches with seed 30303 | 14 | 0 | 0 |

The full nightly configuration was not run for this candidate.

## Performance and risk

The optimized 25,000-element list workload took a median 5.087 ms,
down from 249.431 ms at `564e774` on the measured Linux VM. The driver
verified output on every timed build and run. No Windows performance
measurements are claimed. The interpreter, complex indices, nested copies
and depth checks can remain expensive. See [limits](docs/limitations.md).

## Next work

M6 is the last milestone in the current plan. Before any distribution,
select a revision and rerun the [extended checks](docs/testing.md) on
both target hosts. Packaging, signing, tagging and publishing remain
deferred until requested.
