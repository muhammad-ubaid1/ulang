# Contributing to ULang

Read the [installation guide](docs/install.md), [architecture](docs/architecture.md)
and [language reference](docs/index.md). Check [current status](STATUS.md)
and [known limits](docs/limitations.md). Use a recent stable Rust toolchain
with rustfmt, Clippy, a host linker and Python 3.9 or newer.

## Reporting problems

For ordinary bugs, give a small .ulg program, expected output, observed
stdout and stderr, exit code and exact commands. Include the operating
system, Git revision and output of `rustc -Vv`. Use disposable data for
file tests. Follow [security guidance](SECURITY.md) for sensitive issues.

## Making a change

1. Work on a branch in your fork. Preserve existing regression tests.
2. For a bug, reproduce it with independent expected results before editing
   the implementation. For syntax or semantics, propose a small example,
   its typing and evaluation rules, diagnostics and compatibility impact.
3. Keep the frontend shared. Test interpreter, native debug and native
   optimized output independently. Use temporary directories for I/O.
4. Update the grammar, handbook, examples and [coverage table](docs/rules.md)
   where applicable. Add a changelog entry for user-visible changes.
5. Run `cargo fmt --all`, then `sh verify.sh` on Linux or `python verify.py`
   on Windows. Run the [extended suite](docs/testing.md) for runtime or
   type system changes. Report which platforms were actually tested.
6. Open a pull request explaining the issue, changes, tests and remaining
   risks. Keep generated binaries, private paths and temporary files out
   of the patch. Address review comments with focused follow-up commits.

Contributions are distributed under the repository's [MIT license](LICENSE).
Only submit material you have permission to contribute.
