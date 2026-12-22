# Testing ULang

Run from the repository root with stable Rust, the host linker and Python
3.9 or newer. Install the Rust components once with
`rustup component add clippy rustfmt`. No crates or Python packages need
downloading during verification. On Linux the C comparisons require
a C11 compiler available as `cc` (included with Debian's build-essential).

| Platform | Full suite | Larger generated sample |
|---|---|---|
| Linux | `sh verify.sh` | `sh verify.sh --extended` |
| Windows PowerShell | `python verify.py` | `python verify.py --extended` |

The shell wrapper delegates to the same Python runner used by CI. The
runner fixes Cargo's target directory to this checkout, checks formatting
(including the separately emitted runtime), treats Clippy warnings as errors,
tests both compiler profiles, builds the release compiler, runs independent
Python checks and executes the standalone hello program. Every required tool
must be installed. Empty or ignored Rust suites fail verification. Do not
set PYTHONOPTIMIZE because the original oracle uses assertions.

## Focused commands

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
cargo test --workspace --release --locked
cargo build --release --locked
python3 tests/oracle.py target/release/ulang
python3 tests/properties.py target/release/ulang
python3 tests/properties.py target/release/ulang --extended
```

On Windows use `python` and `target/release/ulang.exe` for the Python checks.
Use `cargo test --locked --test acceptance` for only the new black-box tests.
Run `cargo fmt --all` before committing changes to Rust modules.
The standalone template uses `rustfmt --edition 2021 src/runtime.rs`.

## Recheck the book and example programs

Build the release compiler first with `cargo build --release --locked`.
Run these from the repository root. On Windows substitute `python` for
`python3` and append `.exe` to the compiler path.

```sh
python3 tests/lessons.py target/release/ulang
python3 tests/handbook.py target/release/ulang
python3 tests/porting.py target/release/ulang
python3 tests/guide.py target/release/ulang
```

- [Lessons](tutorial.md) must have the same source as their numbered files
  and display the independently specified answer. There are 44 programs
  and 50 combinations of arguments, files and input, including malformed
  input, EOF and missing files. Lessons 32–44 also run through `ulang test`.
  The tree and graph programs each define `test_edges`. These checks include
  empty inputs, duplicate keys, all four AVL rotations, cycles, unreachable
  vertices, invalid costs and exact spanning-tree parents. Lesson 37 also
  runs with command-line queries including Unicode and an empty string.
- The [handbook](handbook.md) has 16 named programs. The runner matches
  each displayed output, supplies the input form and checks the saved
  note byte for byte.
- The [C guide](c-tutorial.md) pairs ten C11 files with ten ULang files.
  Linux compiles each C file with warnings as errors and tests its normal
  case. Both platforms run all ULang ports and six additional cases for
  the report program. Windows verification does not require compiling C.
- The [gallery](../examples/README.md) runner checks six examples and
  builds the final basket project from the tutorial. The earlier README
  and C workshop checks remain in the M5 and M6 suites.

The three new runners check source and formatting, then compare exit
status, stdout and stderr in the interpreter and in both standalone modes.
They use temporary directories and a 90-second timeout per command.
The full suite runs lessons and gallery with debug and release compilers.
It runs handbook and port comparisons with the release compiler. Keep
answers independent of compiler output when editing a chapter.

## What the checks prove

- Unit tests in src exercise offsets, Pratt trees, scoped IDs, types, IR,
  escaping, widening, resource limits and temporary-directory cleanup.
- `tests/compiler.rs` is the original integration suite. `tests/acceptance.rs`
  adds independent exact bytes, diagnostic positions, status codes, atomic
  replacement checks, invalid UTF-8 and real standalone processes. Both
  locate the current compiler using Cargo's CARGO_BIN_EXE_ulang.
- `tests/oracle.py` uses seed 12345 and 128 cases. `tests/properties.py`
  uses seed 72041, Python integers, signed bounds after each operation
  and an explicit sign on the quotient of absolute values. The latter
  generates 160 distinct nested expressions in batches of 80, each with
  a second spelling using redundant parentheses and a fresh local. It
  compares both spellings and seven boundary traps against the interpreter
  and unoptimized and optimized binaries. The extended run uses 1,600
  expressions and the same seven traps.
- Rejection tests insert an invalid character at each of 30 positions,
  then try 128 arbitrary byte strings and 128 randomized expression
  fragments with an invalid terminator. The extended run uses 1,280 of
  each random category. Reproduce a failure with the logged seed and
  case index, then reduce the program and add a fixed regression test.
- Generated sources and executables use temporary directories. Python
  subprocess checks have 60-second per-command timeouts, the runner
  limits most stages to five minutes and the property suite to ten.
  GitHub Actions limits each OS job to 20 minutes. Inputs and outputs
  are bounded. These tests do not sandbox arbitrary native programs.

The CI matrix runs on pushes and pull requests, plus the extended suite
nightly. A configured job alone supplies no platform evidence. Consult
[STATUS.md](../STATUS.md) for observed results. Both engines use the same
frontend, so differential agreement alone cannot establish correct parsing.
Use the [rule table](rules.md) to find independent examples and boundaries.

## M2 checks

`tests/control_flow.rs` executes both example files via interpret and run.
The verification command also runs `tests/m2.py` with each compiler profile.
The suite compares exact stdout, stderr and exit statuses for interpretation,
native run and direct execution of debug and optimized binaries. Every
subprocess has a 45-second timeout. Reproduce just this suite with
`python3 tests/m2.py target/release/ulang` after a release build.

The suite exercises lexical blocks, nested loops, early returns, copies,
branching, mutual recursion, left-to-right evaluation, short-circuiting,
depth limits, required traps and 36 rejection cases. Seed 20402 generates
64 input pairs for GCD and primality, or 640 with `--extended`. Expected
values come from Python's math.gcd and a separate divisibility check.
A failing case includes its source or exact output difference. Compilation
errors must leave the destination empty.

## M3 checks

After a release build, run `python3 tests/m3.py target/release/ulang` or
append `--extended`. Use `cargo test --locked --test data` to run the short
Rust checks for the six examples. The full runner exercises both compiler
profiles. The M3 Python suite allows ten minutes per profile and 60 seconds
per subprocess.

The 14 groups compare exact stdout, stderr and exit codes from the interpreter
and standalone unoptimized and optimized binaries. They include all six
examples, Unicode escapes, embedded NUL, arbitrary bytes, snapshot iteration,
empty ranges, nested writes, independent copies and nine trap cases. One
regression shrinks the destination during a byte assignment. Both engines
must report the invalid index before conversion of the invalid byte.
The 38 negative programs must fail compilation with a located diagnostic
and leave no executable.

Seed 30303 generates 100 list insertions with random removals. Python lists
supply the expected sequence of removed values and final contents. Extended
mode runs ten batches of 100 insertions. Reproduce the inputs using the
same seed and mode in `test_generated_lists`.

## M4 checks

Run `cargo test --locked --bin ulang robust_types` for the focused Rust
tests. They check token spans, typed tree structure, exhaustiveness,
Result use across branches, layout cycles, generic parsing, truncations
and the diagnostic codes E215 through E219.

After building the compiler, run `python3 tests/m4.py target/release/ulang`.
The standard verification command runs all 15 groups with both compiler
profiles. Each subprocess has a 60-second timeout and each M4 suite gets
ten minutes. The suite fails on zero discovered tests or any skip.

- Test the plan's division program with 20 / 4, 1 / 0 and MIN / -1.
  Check option links, word counts, payload scope, generic copies, early
  propagation and skipped side effects. Compare exact process results for
  the interpreter and directly executed unoptimized and optimized binaries.
- Pipe raw bytes to exercise CRLF, empty lines, EOF, signed boundaries,
  invalid UTF-8 and conversion failures. Test the CLI run path separately
  with a pipe. Check 37 invalid builds for rejection and absent executables.
  An additional check pins the complete unused-Result diagnostic.
- Seed 40404 generates 80 ordered map inserts and removals. An independent
  Python dictionary gives the expected final key and value sequence.
  With `--extended` the suite runs ten batches of 80 operations.

## M5 checks

Run `python3 tests/m5.py target/release/ulang` on Linux or
`python tests/m5.py target/release/ulang.exe` on Windows.
The verification runner uses both compiler profiles with a 600-second
suite timeout. Each child gets 60 seconds. Missing tests and skips fail.

- Compare interpreter, run and standalone debug and optimized executables
  in temporary directories with spaces. Exercise sibling modules, local
  dependencies, public types, private names, duplicate exports, cycles,
  invalid paths and diagnostic locations. Symlink escape probes run on Unix.
- Check the word counter on Unicode and CRLF input, missing files and
  invalid UTF-8. Run every Rust-highlighted ULang snippet in the README
  against independently specified output in the interpreter and native run.
- Check LF and CRLF formatting twice, including comments and braces in
  strings. Check project creation, test discovery, failures and JSON.
- Exercise all integer widths with Python-derived boundary values,
  checked traps and wrapping arithmetic. Cover binary64 signed zero,
  NaN, infinity, comparisons and fallible conversions.

The M5 integer model computes 11 results for each of eight widths using
unbounded Python integers, explicit truncation toward zero and modular
reduction. Separate cases cover Float ties to even, nonfinite casts and
NaN within lists. Module tests exercise a diamond dependency graph,
qualified generic types, same-named fields and functions, incomplete
files, constant purity and duplicate bindings. JSON tests check one-based
primary and related ranges after CRLF and Unicode text. Unix additionally
checks format-through-symlink behavior.

## M6 candidate checks

The standard runner checks the benchmark Rust source with rustfmt, runs
`tests/m6.py` against both compiler profiles and runs a separate fault
check. For a focused run after building the release compiler, use

```sh
python3 tests/m6.py target/release/ulang
python3 tests/fault_injection.py
```

On Windows use `python` and `target/release/ulang.exe`. The six M6 groups
check tutorial programs, executable naming, diagnostic codes and catalogue
coverage, benchmark outputs and copy behavior. Standalone programs run
with and without optimization, including a read whose index removes an
element from the original list. Each child has a 60-second timeout.

The fault check builds a clean control and a modified copy offline under
a private temporary directory in target. It changes one emitter mapping
from checked addition to checked subtraction. The hello interpreter must
still print 14 and true. The modified native program must print -10 and
false. The ordinary 128-expression oracle must pass on the control and
fail on the native comparison in the modified build. Missing tools,
unrelated failures and an undetected fault all fail verification.
The outer runner allows 900 seconds for the check.

For candidate validation, use a fresh Git checkout on Linux and Windows
and inspect the completed CI jobs for the same revision. The standard
command exercises both compiler profiles and both native optimization
modes. See [measurements](benchmarks.md) for the separate Linux timing
command. Avoid running benchmarks alongside verification or other builds.

## Integrity and guide suites

The runner also invokes these scripts with the debug and release compilers.

```sh
python3 tests/integrity.py target/release/ulang
python3 tests/guide.py target/release/ulang
cargo test --locked replace::tests
```

Use `python` and the .exe suffix in PowerShell. Each Python suite has a
600-second budget per compiler profile. It uses independent temporary
directories and subprocess timeouts. The gallery checks six examples and
11 cases against the interpreter and both standalone optimization levels.

The integrity suite places distinct raw-byte and Unicode names side by side
on Linux, compares all file bytes and rejects an invalid argument even
after valid ones. Windows passes an unpaired surrogate to the process.
Both exercise interpret, run, optimized run and both standalone builds.
Linux limits only the interpreting or standalone child with RLIMIT_FSIZE
and ignores SIGXFSZ in that child. The limit never applies to a compiler
building an executable. Unix also covers symlinks and FIFOs. Windows checks
device names and streams. Further checks cover permissions, hard links,
concurrent writers, hostile environment encoding, NULs and output paths.

The Rust tests inject partial writes, storage exhaustion, sync failure and
publication failure with both missing and existing targets. They check exact
contents and directory listings. The Linux size limit also exercises a real
kernel write failure. Failure injection does not model power loss.

GitHub Actions runs the standard and extended configurations on pushes to
main on both systems. Pull requests run the standard suite and the nightly
schedule runs the larger sample. Use `python3 verify.py --extended` to
reproduce it on Linux.

The gallery runner also extracts the three ULang blocks from the project
tutorial, creates a new project, runs its tests and checks four calculator
inputs in all three execution modes. It checks that public built-in names
appear in the handbook and each example has a gallery entry. These checks
detect missing names and examples. They do not establish that every
sentence in the reference is correct.
