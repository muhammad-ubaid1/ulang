# ULang 0.1.0 — M2

Implementation revision `f8d5095` on `main`, based on `1d35ade`.
The language now supports control flow and functions in the interpreter
and the Rust native backend. See the [specification](docs/spec.md),
[rule coverage](docs/rules.md) and [examples](examples/algorithms.ulg).

## Delivered

- Mutable var bindings, assignments, lexical blocks and immutable parameters.
  Reject active shadowing and assignments to let or parameters.
- If, else if, else, while, break, continue and short-circuit boolean operators.
  Conditions require Bool. Skipped expressions are still checked.
- Int and Bool parameters, Unit or scalar results, forward calls, direct
  and mutual recursion, explicit returns and structural return-path analysis.
  Unreachable statements are errors. R003 reports call depth at the call site.
- The earlier check, interpret, build, run, version, optimized output and Rust
  export paths remain available. The supplied acceptance tests, original
  numeric oracle, Cargo project, lockfile and LANGUAGE_PLAN.md are unchanged.

Modified the AST, token, lexer, parser, resolver, type checker, IR, frontend,
interpreter, CLI, runtime and emitter modules under src/. Added
examples/algorithms.ulg, examples/loops.ulg, tests/control_flow.rs and
tests/m2.py. Updated verify.py, AGENTS.md, README.md, STATUS.md and docs/.

## Verification

Cloud Linux x86_64, Debian 13, rustc and Cargo 1.100.1, GCC 14.2.0,
GNU ld 2.44, Python 3.12.14. Formatting, Clippy with warnings denied and
the locked release build passed.

[GitHub Actions run 50858840507](https://github.com/muhammad-ubaid1/ulang/actions/runs/50858840507)
passed on ubuntu-latest and windows-latest at `f8d5095`. The job logs showed
these results on each platform.

| Standard suite | Passed | Failed | Skipped |
|---|---:|---:|---:|
| Debug Rust tests, unit / acceptance / original / control flow | 24 + 13 + 4 + 1 | 0 | 0 |
| Release Rust tests, same breakdown | 24 + 13 + 4 + 1 | 0 | 0 |
| M2 black-box groups, debug compiler | 13 | 0 | 0 |
| M2 black-box groups, release compiler | 13 | 0 | 0 |
| Original independent oracle | 128 | 0 | 0 |
| Generated arithmetic / equivalent spelling / boundary traps | 160 + 160 + 7 | 0 | 0 |
| Mutated programs / bytes / parser fragments | 30 + 128 + 128 | 0 | 0 |

The M2 groups include 36 rejected programs and 64 generated GCD / prime
input pairs. They compare the interpreter, native run and standalone
unoptimized and optimized builds. Counts refer to cases or groups,
without multiplying by the number of engines. All three README programs
also produced their documented output in Cloud Linux via interpret and run.

Cloud Linux also passed both the standard and extended verification
commands. The extended run had zero failures and zero skips. It covered
1,600 arithmetic trees, 1,600 equivalent spellings, seven traps, 30
mutations, 1,280 byte inputs and 1,280 expression fragments. Both debug
and release compilers passed all 13 M2 groups with 640 GCD / prime pairs.
Extended samples overlap the standard tests. Extended Windows coverage
has not been observed.

## Reproduction

Commands executed from the repository root include the following.
The verification command runs the locked Cargo tests in both profiles,
the numeric oracle, the generated programs, the M2 suite against both
compiler builds and the standalone hello example.

```sh
cargo fmt --all
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
cargo test --workspace --release --locked
cargo build --release --locked
sh verify.sh
sh verify.sh --extended
cargo run --locked --bin ulang -- check examples/algorithms.ulg
cargo run --locked --bin ulang -- interpret examples/algorithms.ulg
cargo run --locked --bin ulang -- run examples/algorithms.ulg --release
cargo run --locked --bin ulang -- build examples/algorithms.ulg -o target/algorithms --emit-rust target/algorithms.rs
./target/algorithms
```

Check returned 0 without program output. Interpretation, optimized run and
the standalone Linux x86-64 ELF each returned 0 with empty program stderr
and this exact stdout including a final newline.

```text
720
21
true
false
```

An offline installation from a clean Git archive used
`cargo install --locked --offline --path . --root "$PWD/installed"`.
The installed compiler built examples/loops.ulg with optimization.
Its executable ran with an empty environment and printed `25\nfalse\n`.
Additional Linux checks exercised 31 nested inner blocks and a recursive
function with 3,700 additions. Both engines trapped with R003 at matching
source positions.

## Limits and next task

One file, scalar parameters and locals, 64 active calls including main,
32 block levels and 96 active expression parser calls. The return checker
is conservative. The execution engines use a worker thread and user programs
can run indefinitely. See [limitations](docs/limitations.md) for details.

**M3 is next.** Specify homogeneous list literals, index checks and
independent copies. Pin the plan's `var b = a` example to output
`10\n99\n` in both engines before implementing indexed assignment.
Strings, bytes, arrays, tuples, records, ranges, collection operations
and the rest of M3–M6 remain pending.
