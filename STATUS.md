# ULang 0.1.0 — M0 and M1

Implementation revision `946eb1a` on `main`. Based on `80f59ee`.
The compiler, interpreter and native execution path implement the
[M0/M1 subset](docs/spec.md). See the [rule table](docs/rules.md)
for test coverage.

## Delivered

- Source and positions, spanned lexer, recursive-descent statements, Pratt
  expressions, separate AST, local resolution, type checking and typed IR.
- One main, immutable inferred let bindings, Int, Bool, decimal separators,
  comments, multiline expressions, parentheses, unary minus, checked
  arithmetic, comparisons and print. Source diagnostics and runtime traps
  identify the file, line, column and code.
- Version, check, interpret, build and run commands, plus optimized output
  and Rust export. Native programs use generated Rust and a small runtime.
- Changes in src/, examples/, tests/acceptance.rs, tests/properties.py,
  verify.py, verify.sh, .github/workflows/ci.yml, AGENTS.md, README.md,
  STATUS.md and docs/. The Cargo manifest and lockfile, LANGUAGE_PLAN.md,
  original CLI acceptance tests and original Python oracle are unchanged.

## Observed verification

Cloud Linux x86_64, Debian 13, rustc and Cargo 1.100.1, GCC 14.2.0,
GNU ld 2.44, Python 3.12.14. The release compiler was built successfully.
Formatting and Clippy passed with warnings denied.

| Suite | Passed | Failed | Skipped |
|---|---:|---:|---:|
| Debug unit / acceptance / original integration | 16 + 13 + 4 | 0 | 0 |
| Release unit / acceptance / original integration | 16 + 13 + 4 | 0 | 0 |
| Original independent oracle | 128 | 0 | 0 |
| Generated arithmetic / equivalent spelling | 160 + 160 | 0 | 0 |
| Independent numeric trap cases | 7 | 0 | 0 |
| Mutated programs / bytes / parser fragments | 30 + 128 + 128 | 0 | 0 |
| Extended arithmetic / variants / traps | 1,600 + 1,600 + 7 | 0 | 0 |
| Extended mutations / bytes / fragments | 30 + 1,280 + 1,280 | 0 | 0 |

Python counts are input cases. Arithmetic and trap cases each pass in
the interpreter and two standalone native modes. Extended samples overlap
the regular suite. Repeated runs do not increase these counts.

[GitHub Actions run 50855842176](https://github.com/muhammad-ubaid1/ulang/actions/runs/50855842176)
passed on **ubuntu-latest and windows-latest** at `946eb1a`. Both job logs
show 33 debug and 33 release tests passed, zero failures and zero ignored.
Both also passed the regular Python checks and standalone hello. The
extended checks were run in Cloud Linux only. The earlier Windows job
at `7def3bc` failed Clippy on a Unix-only mutable binding. The fix keeps
the binding immutable on Windows and adds a cleanup test. No warnings
were suppressed.

## Reproduction

Commands executed from the repository root include the following.

```sh
cargo fmt --all
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
cargo test --workspace --release --locked
cargo build --release --locked
sh verify.sh
python3 tests/properties.py target/release/ulang --extended
cargo run --locked --bin ulang -- check examples/hello.ulg
cargo run --locked --bin ulang -- interpret examples/hello.ulg
cargo run --locked --bin ulang -- run examples/hello.ulg
cargo run --locked --bin ulang -- build examples/hello.ulg -o target/hello
./target/hello
```

Check returned 0 without program output. Interpret, native run and the
standalone Linux x86-64 ELF each returned 0 and printed exactly
`14\ntrue\n` with empty program stderr. Cargo writes its own progress
to stderr. The executable linked to libc and libgcc, with no Rust compiler
needed at execution. Optimized runs of budget.ulg and duration.ulg
printed `3950\ntrue\n1050\n` and `1\n2\n5\n` respectively.

## Known limitations and next task

One file, one function, two scalar types and no control flow. See
[limits](docs/limitations.md) for input bounds, runtime dependencies,
filesystem assumptions and resource risks. No release packaging,
performance claims or exhaustive correctness claims.

Next is M2. First specify and test lexical blocks, mutable var and assignment,
including rejection of let reassignment and shadowing. Then implement
branching, loops, short-circuit booleans, typed functions and return analysis.
The first short-circuit regression must skip division by zero in
`false && (1/0 == 0)`. M3–M6 remain planned.
