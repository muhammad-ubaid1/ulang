# ULang 0.1.0 — M5

## Scope

The compiler now resolves sibling modules and vendored dependencies,
checks visibility and cycles, evaluates scalar constants and supports
signed and unsigned 8/16/32/64-bit integers, binary64 Float, explicit
casts, wrapping and bit operations. The library adds file I/O, paths,
arguments, environment, time, seeded random, sorting, search, math and
assertions. The CLI adds project creation, formatting, test discovery
and JSON source diagnostics. See [the M5 reference](docs/m5.md).

- Added `src/project.rs`, `src/numeric.rs`, `src/tooling.rs`,
  `tests/m5.py` and `examples/word count/`.
- Updated the frontend, type checker, interpreter, native emitter, runtime,
  source locations, CLI, `verify.py`, README, AGENTS and documentation.
  Cargo dependencies, lockfile, existing test suites, CI configuration and
  LANGUAGE_PLAN.md are unchanged.

## Verification

[GitHub Actions run 51017288350](https://github.com/muhammad-ubaid1/ulang/actions/runs/51017288350)
checked revision `0e87435` on Ubuntu and Windows. The only subsequent edits
for handoff are this status and the [rule table](docs/rules.md).

Both runners used x86-64 rustc and Cargo 1.100.1. Ubuntu 26.04 used
the GNU target with cc 15.2.0 and Python 3.12.16. Windows Server 2025
used the MSVC target on windows-2025-vs2026 with Python 3.12.10.
The exact linker versions were not logged. Formatting checks, Clippy
with warnings denied and the release build passed on both systems.

| Standard checks per platform | Passed | Failed | Skipped |
|---|---:|---:|---:|
| Debug Rust unit / acceptance / original / control flow / data | 43 + 13 + 4 + 1 + 2 | 0 | 0 |
| Release Rust, same breakdown | 43 + 13 + 4 + 1 + 2 | 0 | 0 |
| M2 groups, debug / release | 13 + 13 | 0 | 0 |
| M3 groups, debug / release | 14 + 14 | 0 | 0 |
| M4 groups, debug / release | 15 + 15 | 0 | 0 |
| M5 groups, debug / release | 18 + 18 | 0 | 0 |
| Original arithmetic oracle | 128 | 0 | 0 |
| Arithmetic expressions / equivalents / traps | 160 + 160 + 7 | 0 | 0 |
| Rejected mutations / byte inputs / parser fragments | 30 + 128 + 128 | 0 | 0 |
| Standalone hello | 1 | 0 | 0 |

The 126 Rust tests and 120 Python test groups per OS count both compiler
profiles. Individual assertions and program invocations inside a group
are not extra tests. Symlink creation probes are Unix-specific.
The scheduled extended suite was not run for this milestone.

Regression runs caught a missing sibling when invoked with a bare
filename, constant shadowing, annotated export resolution and a panic
when a rewritten identifier's length crossed a UTF-8 character boundary.
These cases now have passing tests. The M5 suite also runs the eight
README programs through interpretation and native execution.

## Commands and demonstration

Validation used GitHub-hosted runners after Cloud workspace startup failed.
During development the staging checkout ran `cargo fmt --all` and
`rustfmt --edition 2021 src/runtime.rs`. Reproduce the verified checks with
`python verify.py` on Windows or `sh verify.sh` on Linux. CI ran
`python verify.py` on both. It invoked the following checks.

```text
cargo fmt --all -- --check
rustfmt --edition 2021 --check src/runtime.rs
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test --workspace --release --locked
cargo build --release --locked
python tests/oracle.py target/release/ulang
python tests/properties.py target/release/ulang
```

The runner also executes `python tests/mN.py COMPILER` for N = 2, 3,
4 and 5 with both target/debug/ulang and target/release/ulang, adding
.exe on Windows. It builds and runs the hello example directly.
The observed Linux demonstration from the repository root was

```sh
./target/release/ulang build examples/hello.ulg -o target/hello
./target/hello
```

```text
14
true
```

In a temporary directory, the copied word counter built with
`ulang build "word count" -o "native app.exe" --release` printed `4`
for the UTF-8 bytes of `x π\r\nthird\tfourth\n` and `file not found`
for a missing input. Both the interpreter and native engines used the
same checked frontend.

## Limits and next work

The manifest uses a restricted syntax and local dependencies only.
There is no registry, sandbox or cross-compiler. File reads load complete
files. The formatter handles whitespace in one file, and the test command
discovers functions in the entry module. Consult [limits](docs/limitations.md)
for recursion, data and source bounds. The suite samples behavior and does
not establish correctness for arbitrary programs.

**Next is M6.** Begin with clean Windows and Linux checkouts and record
compiler time, startup, peak memory, binary size and runtime on documented
hardware. Investigate copying costs, verify the fault-injection test in a
disposable checkout and prepare the release documentation and compatibility
policy. No release artifacts have been published.
