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

## M5 correctness review

The original M5 revision `6e01068` passed its 18 M5 groups. Additional
cases exposed incorrect binding, diagnostics and tooling behavior.

- `src/project.rs`, `src/parser.rs`, `src/token.rs` and `src/lexer.rs`
  now preserve identifier spelling separately from the module symbol.
  Import names cannot be rebound. Qualified names cannot declare locals
  or fields. Typed parameters can no longer silently read a constant of
  the same name. A name comparison such as `f < 2` and a function call
  `f()` can coexist. End-of-file tokens keep incomplete declarations
  from consuming the next module. Invalid characters are diagnosed before
  export lookup. Manifest keys reject reserved words.
- `src/diagnostic.rs`, `src/source.rs`, `src/tooling.rs` and `src/cli.rs`
  preserve primary and related ranges in JSON. Formatting follows a source
  symlink without replacing the link. Only run and build accept --release.
  The parser and type checker also give updated numeric type hints.
- `tests/m5.py` adds 14 groups. The grammar, specification, M5 reference,
  architecture, rule table and testing guide describe the behavior.
  An intermediate test run caught a missing Int example in the E101
  type hint. That message was corrected and the original test retained.
  Rename bindings that conflict with imported modules or constants.
  Existing JSON fields remain available.

## Verification

The reviewed code was tested from a clean copy of tracked files in
Codex Cloud on Debian 13 x86-64 with Rust and Cargo 1.100.1, Python 3.12.14,
GCC 14.2.0 and GNU ld 2.44 installed. The following extended counts
are for Linux. The [original M5 workflow](https://github.com/muhammad-ubaid1/ulang/actions/runs/51018093760)
covered Windows and Ubuntu before this review. See the workflow on the
current revision for its separate standard CI results.

| Extended suite on Cloud Linux | Passed | Failed | Skipped |
|---|---:|---:|---:|
| Debug Rust unit / acceptance / original / control flow / data | 43 + 13 + 4 + 1 + 2 | 0 | 0 |
| Release Rust, same breakdown | 43 + 13 + 4 + 1 + 2 | 0 | 0 |
| M2 groups, debug / release | 13 + 13 | 0 | 0 |
| M3 groups, debug / release | 14 + 14 | 0 | 0 |
| M4 groups, debug / release | 15 + 15 | 0 | 0 |
| M5 groups, debug / release | 32 + 32 | 0 | 0 |
| Original arithmetic oracle | 128 | 0 | 0 |
| Arithmetic expressions / equivalents / traps | 1,600 + 1,600 + 7 | 0 | 0 |
| Rejected mutations / byte inputs / parser fragments | 30 + 1,280 + 1,280 | 0 | 0 |
| Standalone hello | 1 | 0 | 0 |

The 126 Rust tests and 148 Python groups count both compiler profiles.
Native and interpreted checks within a group are counted once. The M5
model checks 88 integer operations against Python and additional Float
rounding and conversion boundaries. A separate one-off check using seed
55011 rejected 560 malformed imported modules with JSON locations in
the library. Unix symlink checks do not run on Windows.

## Reproduction

Run the following commands at the repository root with stable Rust,
Clippy, rustfmt, a host linker and Python 3.9 or newer.

```sh
cargo fmt --all
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
sh verify.sh --extended
```

The extended runner also executed the following commands, then ran
tests/m2.py through tests/m5.py with both compiler profiles and --extended.

```sh
rustfmt --edition 2021 --check src/runtime.rs
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test --workspace --release --locked
cargo build --release --locked
python3 tests/oracle.py target/release/ulang
python3 tests/properties.py target/release/ulang --extended
```

The standalone hello binary printed `14` and `true` on separate lines.
For a multi-file example, the debug compiler built an optimized word counter.
The two standalone invocations printed `5` and `file not found` respectively.

```sh
mkdir -p target/review
printf 'hello cloud\nHello ULang\tπ\n' > 'target/review/input file.txt'
target/debug/ulang build 'examples/word count' -o 'target/review/word count' --release
'target/review/word count' 'target/review/input file.txt'
'target/review/word count' 'target/review/missing.txt'
```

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
