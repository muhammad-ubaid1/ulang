# ULang

ULang is an experimental compiled language. This first slice supports a single main function with immutable integer and Boolean bindings, arithmetic, comparisons and printing.

```rust
fn main() {
    let x = 2 + 3 * 4
    print(x)
    print(x == 14)
}
```

The output is 14 followed by true on a new line. The cloud workflow in .github/workflows/ci.yml runs on pushes and pull requests. It builds and tests both debug and release versions and compares 128 expressions against independent Python results. Check the Actions tab for actual results.

## Reproducing a build in a development environment

Use stable Rust with a host linker. The tests also use Python 3. On Linux run `sh verify.sh` to check everything. For Windows and Linux, the following commands use the repository binary.

```sh
cargo run --locked -- check examples/hello.ulg
cargo run --locked -- interpret examples/hello.ulg
cargo run --locked -- run examples/hello.ulg
cargo run --locked -- build examples/hello.ulg -o target/hello.exe --release
```

On PowerShell run `.\\target\\hello.exe`. On Linux run `./target/hello.exe`. The native binary runs independently of the compiler. See docs/spec.md for the supported subset and STATUS.md for remaining work.
