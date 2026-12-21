# ULang 0.1.0 development snapshot

M0 and M1 core path works on Linux x86_64 using Rust 1.100.1. Run sh verify.sh. Formatting and Clippy passed. Four unit tests and four integration tests passed in each profile. The independent Python suite checked 128 expressions in the interpreter and both native modes. The standalone example printed 14 and true on separate lines. Windows and GitHub Actions are unverified.

Remaining before M2: separate AST and checking stages, expand diagnostics and malformed-input testing, add rule traceability, and confirm remote CI. See docs/limitations.md.
