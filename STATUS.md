# ULang 0.1.0 — M3

Implementation revision [e2044a9](https://github.com/muhammad-ubaid1/ulang/commit/e2044a9a476b1bc31a21e5a049440b0b5fe831b6)
on `main`, based on `2fb390f`. See the [language reference](docs/spec.md),
[rule coverage](docs/rules.md) and [examples](README.md#collections-and-records).

## Delivered

- UTF-8 String literals, escapes, concatenation, printing, exact equality,
  scalar iteration and byte counts. Bytes accepts arbitrary octets and
  checks the range of Int elements at runtime.
- Homogeneous lists, fixed arrays, tuples, records, type annotations,
  nested writes, structural equality and independent value copies. Reject
  by-value record cycles. Recursive records can use List for indirection.
- Half-open ranges, snapshot for loops, checked indexing, copy slices,
  optional get and pop, push, insert, remove and clear. R004, R005 and R006
  report invalid bounds, byte values and excessive nesting respectively.
- Both engines now recheck a destination invalidated by right-side mutation
  before checking the stored byte. A regression test pins that trap order.
- Six programs demonstrate copying, binary search, matrix multiplication,
  a stack, a circular queue and breadth-first graph traversal with indices.
  M0–M2 commands, checked arithmetic, control flow and functions remain
  available. The Cargo project, lockfile and original tests are unchanged.

Added `src/literal.rs`, `src/data.rs`, `src/values.rs` and `src/emit_data.rs`.
Updated the AST, lexer, tokens, parser, resolver, checker, frontend,
interpreter, emitter, runtime and module declarations under `src/`.
Added `examples/{copy,binary_search,matrix,stack,circular_queue,graph}.ulg`,
`tests/data.rs` and `tests/m3.py`. Updated `verify.py`, the grammar,
specification, architecture, decisions, limitations, testing and rule
documents, AGENTS.md, README.md and STATUS.md.

## Verification

Cloud Linux x86_64 on Debian 13 with rustc and Cargo 1.100.1, GCC 14.2.0,
GNU ld 2.44 and Python 3.12.14. The standard suite passed, including
formatting, Clippy with warnings denied and the locked release build.

[GitHub Actions run 50906576273](https://github.com/muhammad-ubaid1/ulang/actions/runs/50906576273)
passed on ubuntu-latest and windows-latest at `e2044a9`. Both job logs
showed the same standard counts as Cloud Linux.

| Standard suite per platform | Passed | Failed | Skipped |
|---|---:|---:|---:|
| Debug Rust tests, unit / acceptance / original / control flow / data | 32 + 13 + 4 + 1 + 2 | 0 | 0 |
| Release Rust tests, same breakdown | 32 + 13 + 4 + 1 + 2 | 0 | 0 |
| M2 groups, debug / release compiler | 13 + 13 | 0 | 0 |
| M3 groups, debug / release compiler | 14 + 14 | 0 | 0 |
| Original independent oracle | 128 | 0 | 0 |
| Arithmetic expressions / equivalent spellings / boundary traps | 160 + 160 + 7 | 0 | 0 |
| Rejected mutations / byte inputs / parser fragments | 30 + 128 + 128 | 0 | 0 |
| Standalone hello example | 1 | 0 | 0 |

Counts describe cases or groups without multiplying by execution modes.
Each M2 suite includes 36 rejections and 64 generated GCD / prime pairs.
Each M3 suite includes the six examples, 38 rejected programs, nine traps
and a generated batch of 100 insertions with random removals. Expected
outputs are checked in the interpreter and standalone unoptimized and
optimized programs. All five README snippets also passed interpret and run
on Cloud Linux.

Cloud Linux also passed `sh verify.sh --extended` with zero failures and
zero skips. The Rust suites, original oracle, seven boundary traps and
standalone example had the same counts as above. The extended run covered
1,600 arithmetic expressions and 1,600 equivalent variants, 30 mutations,
1,280 byte inputs and 1,280 parser fragments. Each compiler passed all
13 M2 groups with 640 GCD / prime pairs and all 14 M3 groups with 1,000
insertions and random removals. Extended samples overlap the standard
samples. Extended Windows coverage has not been observed.

## Reproduction

Commands executed from the repository root, directly or through the
[verification runner](docs/testing.md), include the following.

```sh
cargo fmt --all
cargo fmt --all -- --check
rustfmt --edition 2021 --check src/runtime.rs
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test --workspace --release --locked
cargo build --release --locked
sh verify.sh
sh verify.sh --extended
cargo run --locked --bin ulang -- check examples/copy.ulg
cargo run --locked --bin ulang -- interpret examples/copy.ulg
cargo run --locked --bin ulang -- run examples/copy.ulg --release
cargo run --locked --bin ulang -- build examples/copy.ulg -o target/copy --emit-rust target/copy.rs
env -i ./target/copy
file target/copy
target/release/ulang run examples/matrix.ulg --release
```

Check returned 0 without program output. Interpretation, optimized run and
the standalone Linux x86-64 ELF returned 0 and printed the exact required
output with a final LF.

```text
10
99
```

The optimized matrix program printed 58, 64, 139 and 154 on separate lines.
An offline installation from a clean Git archive of `e2044a9` in a directory
with spaces used the following commands. The compiler reported `ulang 0.1.0`.
The executable printed 0, 1, 2, 3 and 4 on separate lines.

```sh
cargo install --locked --offline --path . --root "$PWD/installed"
installed/bin/ulang --version
installed/bin/ulang build examples/graph.ulg -o graph --release
env -i ./graph
```

## Limits and next task

Deep copies and depth checks can make repeated indexing quadratic. The
compiler supports one file and a conservative return analysis. Programs
can exhaust resources or loop indefinitely. Limits include 64 active calls,
12 tuple fields and 96 levels of runtime data. See [limitations](docs/limitations.md).

**M4 is next.** First specify and test the plan's `divide` example with
`Result<Int, String>` and exhaustive matching, including zero and MIN / -1.
Tagged enums, general Option and Result, fallible UTF-8 decoding, match,
error propagation, generics, Map, Set and typed input remain pending.
Modules, additional tooling and release validation follow in M5 and M6.
