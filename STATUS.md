# ULang 0.1.0 — M4

Implementation [63a51cd](https://github.com/muhammad-ubaid1/ulang/commit/63a51cd5665ba4ea57d2221eb360acd529716c5a)
on `main`, based on `b1956fa`. See the [specification](docs/spec.md#tagged-values),
[rule coverage](docs/rules.md) and [tutorial](README.md#handling-errors).

## Delivered

- Tagged enums, Option and Result constructors, exhaustive statement matches
  and postfix `?`. The type checker rejects incompatible propagation,
  unreachable or missing arms and discarded or unread direct Results.
- Generic functions and records with explicit type arguments, symbolic
  body checking and cycle detection through instantiated fields.
- Map and Set with stable insertion order, snapshot iteration, typed keys
  and independent copies. Map updates preserve position. Removal followed
  by reinsertion appends.
- Typed line, integer and boolean input. EOF, an empty line, invalid data
  and I/O failure are separate outcomes. Added integer and boolean parsing,
  fallible UTF-8 decoding and splitting strings on whitespace.
- The interpreter and native backend support the same checked programs.
  New examples cover [division](examples/divide.ulg), an
  [index-based linked list](examples/linked_list.ulg) and a
  [word-frequency counter](examples/word_frequency.ulg).

New modules `src/tagged.rs` and `src/input.rs` contain type operations and
input primitives. Updates under `src/` cover the AST, lexer, tokens, parser,
resolver, type checker, data layout, frontend tests, interpreter, values,
Rust emitters, runtime and module declarations. Added the three examples
above and `tests/m4.py`. Updated `verify.py`, AGENTS.md, README.md, STATUS.md
and the grammar, specification, architecture, decisions, limitations,
testing and rule documents in `docs/`. The original integration tests,
Cargo configuration, lockfile and LANGUAGE_PLAN.md are unchanged.

## Verification

Cloud Linux x86_64, Debian 13, rustc and Cargo 1.100.1, GCC 14.2.0,
GNU ld 2.44 and Python 3.12.14. Formatting, Clippy with warnings denied
and the locked release build passed.

[GitHub Actions run 50910510956](https://github.com/muhammad-ubaid1/ulang/actions/runs/50910510956)
passed at `63a51cd` on ubuntu-latest and windows-latest. Both job logs
showed the same standard suite counts as Cloud Linux.

| Standard suite per platform | Passed | Failed | Skipped |
|---|---:|---:|---:|
| Rust debug, unit / acceptance / original / control flow / data | 40 + 13 + 4 + 1 + 2 | 0 | 0 |
| Rust release, same breakdown | 40 + 13 + 4 + 1 + 2 | 0 | 0 |
| M2 groups, debug / release compiler | 13 + 13 | 0 | 0 |
| M3 groups, debug / release compiler | 14 + 14 | 0 | 0 |
| M4 groups, debug / release compiler | 15 + 15 | 0 | 0 |
| Original independent oracle | 128 | 0 | 0 |
| Arithmetic expressions / equivalent spellings / boundary traps | 160 + 160 + 7 | 0 | 0 |
| Rejected mutations / byte inputs / parser fragments | 30 + 128 + 128 | 0 | 0 |
| Standalone hello example | 1 | 0 | 0 |

Counts refer to groups or cases without multiplying by execution modes.
Each M4 run includes 37 rejected builds with no executable, a separate
exact diagnostic check and an 80-operation ordered map model. Cases
compare hand-written expected results with interpretation and standalone
unoptimized and optimized binaries. The eight README snippets and the
invalid integer variant passed interpret and run on Cloud Linux. Omitting
the Stop arm in the enum example produced E215 at the match subject.

An additional Cloud Linux check with seed 44100 tried 100 invalid byte
substitutions and 100 syntax mutations per M4 example. Both compiler
profiles rejected all 600 inputs without a panic or timeout. These were
check-only probes, separate from the standard suite.

Regression checks cover comparisons that resemble generic calls, valid
recursive types behind an indirect generic field, illegal by-value cycles
and Result reads skipped by a branch, return or propagation.

A clean Cloud Linux copy of the implementation also passed
`sh verify.sh --extended` with zero failures and zero skips. The Rust
suites, original oracle, seven boundary traps and standalone hello check
had the same counts as above. The extended run covered 1,600 arithmetic
expressions, 1,600 equivalent spellings, 30 mutations, 1,280 byte inputs
and 1,280 parser fragments. Both compiler profiles passed all 13 M2,
14 M3 and 15 M4 groups, including 640 GCD / prime pairs, 1,000 list
insertions with random removals and 800 map operations per profile.
Samples overlap the standard run. Extended Windows tests were not run.

## Reproduction

Commands executed from the repository root, directly or through the
[verification runner](docs/testing.md), include the following.

```sh
cargo fmt --all
cargo fmt --all -- --check
rustfmt --edition 2021 --check src/runtime.rs
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --locked --bin ulang robust_types
cargo test --workspace --locked
cargo test --workspace --release --locked
cargo build --release --locked
sh verify.sh
sh verify.sh --extended
cargo run --locked --bin ulang -- check examples/divide.ulg
cargo run --locked --bin ulang -- interpret examples/divide.ulg
cargo run --locked --bin ulang -- run examples/divide.ulg --release
cargo run --locked --bin ulang -- build examples/divide.ulg -o target/divide --emit-rust target/divide.rs
env -i ./target/divide
file target/divide
printf 'red blue red\n' | target/release/ulang run examples/word_frequency.ulg --release
target/release/ulang run examples/linked_list.ulg --release
```

Check returned 0 with no program output. Interpretation, optimized native
run and the standalone Linux x86-64 ELF each returned 0 with stdout
`5\n` and empty program stderr. The two error fixtures printed
`zero divisor\n` and `overflow\n`. The word counter printed
`red\n2\nblue\n1\n`. The linked list printed `Sam\nLin\nAda\n`.

A clean Git archive of `63a51cd` installed offline under a path containing
spaces. The installed compiler reported `ulang 0.1.0`. Its optimized
standalone word counter repeated the expected counts, reported
`invalid UTF-8` for an invalid byte and produced no output on immediate EOF.

```sh
cargo install --locked --offline --path . --root "$PWD/installed"
installed/bin/ulang --version
installed/bin/ulang build examples/word_frequency.ulg -o words --release
printf 'red blue red\n' | env -i ./words
printf '\377\n' | env -i ./words
env -i ./words </dev/null
```

## Limits and next task

Match patterns are flat. Type arguments are explicit. Maps and sets
use linear scans. Reads and assignments can copy entire nested values.
Input buffers a whole line. The compiler accepts one source file.
See [limitations](docs/limitations.md) for bounds and known costs.

**M5 is next.** Specify local module and manifest resolution first.
Add failing fixtures for a multi-file word counter, duplicate exports,
import cycles, paths with spaces and escapes through parent paths or
symlinks. Implement resolution before adding the remaining M5 numeric
types, conversions, const, library APIs, project tools and JSON diagnostics.
Release validation and benchmarks remain in M6.
