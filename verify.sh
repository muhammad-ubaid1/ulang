#!/bin/sh
set -eu
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test --workspace --release --locked
cargo build --release --locked
python3 tests/oracle.py target/release/ulang
target/release/ulang build examples/hello.ulg -o target/hello
target/hello
