# ULang 0.1.0 — learning materials and verification

The [installation guide](docs/install.md), [44 lessons and basket project](docs/tutorial.md),
[handbook](docs/handbook.md) and [C migration guide](docs/c-tutorial.md)
cover the post-M6 language. This update changes documentation, examples
and verification. Compiler behavior and the source-based release status are unchanged.

## Trees and graphs in lessons 33–44

[Part 8](docs/learn/08-trees.md) and [Part 9](docs/learn/09-graphs.md)
add six tree programs and six graph programs to `examples/learn`.
The README, handbook, course, gallery, C guide, index, changelog and test
documentation point to the new material. The basket project follows
lesson 44. These programs use existing language features.

On Cloud Debian 13 x86-64, the expanded `tests/lessons.py` cases passed
with both compiler profiles. The counts below are per profile. Each case
ran in the interpreter and in unoptimized and optimized standalone binaries.
The test command runs the embedded checks separately.

| Focused check | Passed | Failed | Skipped |
|---|---:|---:|---:|
| Example cases across 44 lessons | 50 | 0 | 0 |
| Of those, new tree and graph cases | 13 | 0 | 0 |
| New files passing `ulang test` | 12 | 0 | 0 |

Run `cargo fmt --all` and `sh verify.sh` for the standard suite.
For a focused check after building both compiler profiles, run

```sh
python3 tests/lessons.py target/debug/ulang
python3 tests/lessons.py target/release/ulang
mkdir -p target/structures
./target/release/ulang test examples/learn/38_avl.ulg
./target/release/ulang build examples/learn/44_spanning_tree.ulg --release -o target/structures/network
./target/structures/network
```

The AVL test printed `ok test_edges`. The optimized network program printed
`4` and `disconnected` on separate lines. A separate Cloud check compared
the graph functions against independent answers on all 64 undirected
simple graphs with four vertices and all 64 directed graphs with three
vertices and no self-loops. For weighted checks it assigned one bounded
nonnegative cost per edge in each fixture. All three execution modes passed.
This extra enumeration was a one-time check. CI runs the numbered examples
and their embedded tests.

The graph lessons use small in-memory inputs. Lessons 39 and 42 assume
valid undirected adjacency lists. The AVL example covers insertion and
rotation. Deletion and a library API remain outside the examples.
A useful next exercise is reconstructing paths from the distance tables
using the [handbook procedure](docs/handbook.md#recover-a-path-and-check-an-answer).
See [Actions](https://github.com/muhammad-ubaid1/ulang/actions) for results
on each pushed revision.

## README verification

These results describe the previous README update at `1b20ca6`.

The [README](README.md) now walks through setup, control flow, data
structures, error handling and project development. This documentation
update also records coverage in [the rule table](docs/rules.md). It leaves
the language, compiler and test suite unchanged.

On Cloud Debian 13 x86-64, all 17 complete README listings passed with
the release compiler in each of three modes (51 executions, 0 failed,
0 skipped). The focused check extracted each listing into a scratch file,
ran `ulang check` and `ulang interpret`, then built and executed it both
with and without `--release`. It compared status, stdout and stderr against
independent expectations. The tree printed 10, 5 and 15. The cyclic graph
printed 0 through 4 once each. All 100 relative links and anchors resolved.

The project walkthrough passed with the generated project and with the
replacement fee example. Changing the comparison to strict greater-than
triggered R007 at the boundary. The immutable balance edit produced E107,
and 21 factorial triggered R001. The eight original examples retain their
automated M5 checks. The all-listings check was a separate Cloud walkthrough.

After `cargo fmt --all`, both Rust profiles in `sh verify.sh`
passed 67 tests each with 0 failed and 0 ignored. See the
[workflow runs](https://github.com/muhammad-ubaid1/ulang/actions)
for standard and extended checks on pushed revisions. To reproduce
the standalone demonstration after building the release compiler, run

```sh
mkdir -p target/readme
./target/release/ulang build examples/hello.ulg -o target/readme/arithmetic --emit-rust target/readme/arithmetic.rs
./target/readme/arithmetic
```

The executable printed `14` and `true` on separate lines. The remaining
installation check is a manual walkthrough on a fresh Windows machine.

## Earlier 32-lesson course verification

On Debian 13 x86-64, ran `cargo fmt --all` and `sh verify.sh`. The first
complete run included the course and ports. It passed 134 Rust tests and
182 Python test groups across the debug and release profiles with 0 failures
and 0 ignored or skipped tests. The arithmetic, generated input, gallery,
basket, fault detection and standalone checks also passed. The separate
handbook run below passed and is now part of the same verification command.
See [testing](docs/testing.md#recheck-the-book-and-example-programs) for
the profile and platform differences. The counts below are independent
cases before repeating them across execution modes.

| Material | Passed | Failed | Skipped |
|---|---:|---:|---:|
| 32 numbered lessons, per compiler profile | 37 | 0 | 0 |
| Handbook programs, release compiler | 16 | 0 | 0 |
| Ten ULang ports including six additional report inputs | 16 | 0 | 0 |
| C11 programs with Linux cc | 10 | 0 | 0 |

Each ULang case passed in the interpreter, an unoptimized binary and an
optimized binary. A separate installation rehearsal used the following
commands in a checkout with the prerequisite tools already installed.

```sh
cargo build --release --locked
python3 tests/handbook.py target/release/ulang
mkdir -p target/course
./target/release/ulang build examples/learn/01_hello_world.ulg -o target/course/first --release
./target/course/first
cargo install --path . --locked --root target/course/try-ulang
export PATH="$PWD/target/course/try-ulang/bin:$PATH"
ulang --version
```

The binary printed `Hello, World!` and the installed command reported
`ulang 0.1.0`. In a scratch directory the installed compiler checked,
interpreted and ran a copy of lesson 01. A project created with `ulang new`
passed `ulang check` and `ulang test` and printed `Hello, ULang!` with `ulang run`.

See [Actions](https://github.com/muhammad-ubaid1/ulang/actions) for the
Ubuntu and Windows jobs on each revision. CI uses configured toolchains.
The remaining onboarding task is a clean-machine walkthrough including
the interactive Windows installation steps.

---

# Previous review of post-M6 integrity and usability

The [M6 record](https://github.com/muhammad-ubaid1/ulang/blob/9c834ee/STATUS.md)
covers the original candidate. This revision keeps the same language syntax.
**Rebuild existing native programs.** Older executables contain the old
runtime. No release has been packaged, tagged or published.

## Baseline and repairs

On Cloud Debian 13 at `9c834ee`, `python3 tests/integrity.py` against each
of `target/debug/ulang` and `target/release/ulang` exposed 13 failing
subcases per compiler profile before production changes.

- With a four-byte Linux file limit the interpreter and both standalone
  modes reported `file error` and left `repl` instead of `old`. The old
  write opened the destination for truncation. The repaired operation
  writes a new sibling and publishes it after flush and sync. All three
  children now leave `old` byte-for-byte, with no temporary entry.
- In interpret, run, optimized run and both standalone builds, an invalid
  byte in a name was replaced with U+FFFD. The raw file retained `raw`
  and the separate Unicode file changed from `Unicode` to
  `replacement contents`. A later invalid argument also permitted side
  effects. The same ten subcases now produce ARG001 with status 2, no
  stdout and identical directory contents, including the unrelated file.
- Further checks reproduced read-only files being replaced by fmt,
  executable output and Rust export on Linux. All three now reject those
  writes. Formatting still resolves an existing source symlink first.

## Implementation and handoff

- `src/replace.rs`, `src/replace_tests.rs`, `src/input.rs` and `src/main.rs`
  implement and test regular-file checks, exclusive staging, permissions,
  cleanup, complete writes and single-rename publication.
- `src/cli.rs`, `interpreter.rs`, `values.rs`, `emit_data.rs`, `emitter.rs`,
  `runtime.rs`, `native.rs` and `tooling.rs` validate arguments before
  execution, reuse the helpers and protect compiler outputs. Lossy
  conversions remaining in source diagnostics and rustc failure
  classification do not supply program data or filesystem targets.
- `tests/integrity.py`, `tests/guide.py`, `verify.py` and the CI workflow
  exercise the repairs, six new programs, both compiler profiles and both
  native optimization modes. Existing tests remain intact.
- See the [handbook](docs/handbook.md), [installation guide](docs/install.md),
  [tested tutorial](docs/tutorial.md), [gallery](examples/README.md),
  [reference index](docs/index.md), updated spec, rules, diagnostics,
  architecture, decisions, compatibility, limitations and testing notes.
  README, AGENTS, Cargo metadata, changelog, MIT license, contributor
  guidance, security reporting instructions and a bug template are included.

## Observed verification

All four jobs in [the repair workflow](https://github.com/muhammad-ubaid1/ulang/actions/runs/51118070424)
passed on fresh checkouts of [57bd6c0](https://github.com/muhammad-ubaid1/ulang/commit/57bd6c09bb8cfcc365854b1067694c4b3b86a93b).
Both systems ran `python verify.py` and `python verify.py --extended`.
The documentation follow-up adds handbook coverage checks and the basket
tutorial test without changing the runtime. See [Actions](https://github.com/muhammad-ubaid1/ulang/actions)
for separate runs on subsequent revisions.

| Environment | Toolchain | Python |
|---|---|---|
| Cloud Debian 13 x86-64 | Rust and Cargo 1.100.1, GCC 14.2.0 | 3.12.14 |
| Ubuntu 26.04 x86-64 | Rust and Cargo 1.100.1, GCC 15.2.0 | 3.12.16 |
| Windows Server 2025 x64 VS 2026 | Rust and Cargo 1.100.1, MSVC | 3.12.10 |

Counts are per CI job. Rows with two numbers for compiler profiles count
debug and release. Generated cases, sample executions and the fault check
are separate from the Rust and Python group totals.

| Suite | Standard passed | Extended passed | Failed | Skipped |
|---|---:|---:|---:|---:|
| Rust debug, unit / acceptance / compiler / control flow / data | 47 + 13 + 4 + 1 + 2 | 47 + 13 + 4 + 1 + 2 | 0 | 0 |
| Rust release, same breakdown | 67 | 67 | 0 | 0 |
| M2 groups | 13 + 13 | 13 + 13 | 0 | 0 |
| M3 groups | 14 + 14 | 14 + 14 | 0 | 0 |
| M4 groups | 15 + 15 | 15 + 15 | 0 | 0 |
| M5 groups | 32 + 32 | 32 + 32 | 0 | 0 |
| M6 groups | 6 + 6 | 6 + 6 | 0 | 0 |
| Integrity groups on Linux | 11 + 11 | 11 + 11 | 0 | 0 |
| Integrity groups on Windows | 10 + 10 | 10 + 10 | 0 | 0 |
| Gallery cases in three modes | 11 + 11 | 11 + 11 | 0 | 0 |
| Arithmetic oracle | 128 | 128 | 0 | 0 |
| Trees / variants / traps | 160 + 160 + 7 | 1,600 + 1,600 + 7 | 0 | 0 |
| Mutations / byte inputs / parser fragments | 30 + 128 + 128 | 30 + 1,280 + 1,280 | 0 | 0 |
| Disposable fault detection / standalone hello | 1 + 1 | 1 + 1 | 0 | 0 |

Each run passed 134 Rust tests and 182 Python groups on Linux or 180
groups on Windows. Linux exercises child-only RLIMIT_FSIZE, symlinks
and a FIFO. Windows covers special path syntax and unpaired UTF-16.
Unix-specific M5 symlink probes do not run on Windows. The deliberate
arithmetic fault was detected in a disposable copy as expected.

Cloud Linux also passed both compiler profiles' focused integrity and guide
checks. The tutorial project passed its tests and all four input cases in
the interpreter and both standalone modes per compiler. A separate check
matched all 21 gallery outputs using the release interpreter.

## Reproduce

Use the [testing setup](docs/testing.md). These are the Cloud Linux commands
from the repository root. The Python runners repeat formatting, linting,
both Rust profiles and release compilation before the black-box tests.

```sh
cargo fmt --all
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test --workspace --release --locked
cargo build --release --locked
python3 verify.py
python3 verify.py --extended
cargo build --offline --release --locked
cargo install --path . --locked --root target/try-ulang
./target/try-ulang/bin/ulang --version
./target/try-ulang/bin/ulang run examples/hello.ulg
```

The isolated installation reported `ulang 0.1.0` and printed `14` and
`true` on separate lines. The following demonstration used a scratch path.

```sh
mkdir -p target/audit
target/release/ulang build examples/save_note.ulg --release -o target/audit/save-note
target/audit/save-note target/audit/probe.txt π
od -An -tx1 target/audit/probe.txt
```

Observed output was `saved bytes` and `3` on separate lines. The file held
exactly `cf 80 0a`, the UTF-8 encoding of π followed by LF.

## Remaining risks and next work

Replacement needs a trusted, writable parent and space for a second copy.
Atomic rename does not promise power-loss durability. Open handles, file
identity, hard links and metadata require care. Cleanup can fail after a
crash. No protection is promised against directory races or filesystem
failures with ambiguous results. See [file limits](docs/limitations.md#file-integrity-and-native-names).
A native path type, metadata-preserving updates and release distribution
remain deferred. Tests cover bounded programs and cannot prove absence of
bugs. The next useful check is an install and upgrade rehearsal on clean
end-user machines with representative filesystem permissions and backups.
