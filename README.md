# ULang

ULang is a statically typed programming language created by **Muhammad Ubaid**.
The M0/M1 compiler supports one `main` function, immutable variables, checked
64-bit arithmetic, comparisons, booleans and printing. It can interpret a
file or compile it into a standalone native program for the current host.

Try [examples/hello.ulg](examples/hello.ulg).

```rust
fn main() {
    let x = 2 + 3 * 4
    print(x)
    print(x == 14)
}
```

Expected output

```text
14
true
```

## Get started

Install [stable Rust](https://rustup.rs/) with Cargo and a host linker.
On Linux install your distribution's C build tools, such as
`build-essential` on Debian or Ubuntu. On Windows use the x64 MSVC Rust
toolchain and Visual Studio Build Tools with **Desktop development with C++**
and a Windows SDK. Open a new terminal after installation.

### Linux x64

```sh
git clone https://github.com/muhammad-ubaid1/ulang.git
cd ulang
cargo build --release --locked
./target/release/ulang --version
./target/release/ulang check examples/hello.ulg
./target/release/ulang interpret examples/hello.ulg
./target/release/ulang run examples/hello.ulg
./target/release/ulang build examples/hello.ulg -o target/hello --release
./target/hello
```

### Windows x64 PowerShell

```powershell
git clone https://github.com/muhammad-ubaid1/ulang.git
Set-Location ulang
cargo build --release --locked
.\target\release\ulang.exe --version
.\target\release\ulang.exe check examples\hello.ulg
.\target\release\ulang.exe interpret examples\hello.ulg
.\target\release\ulang.exe run examples\hello.ulg
.\target\release\ulang.exe build examples\hello.ulg -o target\hello.exe --release
.\target\hello.exe
```

To put the compiler on your PATH, run `cargo install --path . --locked`
from the checkout and ensure Cargo's bin directory is on PATH. Then try
`ulang run examples/budget.ulg` or `ulang interpret examples/duration.ulg`.

## Command reference

| Command | Behavior |
|---|---|
| `ulang --version` | Show the compiler version |
| `ulang check FILE` | Validate the whole file without executing it |
| `ulang interpret FILE` | Execute checked code in the reference interpreter |
| `ulang build FILE -o OUTPUT` | Compile to a native executable without running it |
| `ulang run FILE` | Compile a fresh executable, run it and clean up |

For build and run, add `--release` to optimize the generated program or
`--emit-rust target/program.rs` to save the generated Rust. Both need
`rustc` on PATH and a linker. The output directory must already exist.
Windows adds `.exe` to an extensionless output. A successful build replaces
an existing output. Use separate paths for source, binary and Rust export.

A built program needs only a compatible OS and runtime libraries.
For example, copy `target/hello` to another compatible Linux x64 machine to
run it without Cargo, rustc or ULang.

## Writing your first program

Save this as `time.ulg` and run `ulang run time.ulg`.

```rust
fn main() {
    // Split a duration into whole minutes and leftover seconds.
    let seconds = 125
    print(seconds / 60)
    print(seconds % 60)
}
```

The output is `2` followed by `5`. Try changing `125` to `true` and running
`ulang check time.ulg` to see a type error. Replacing the divisor with zero
passes checking and traps when executed. Use the [language reference](docs/spec.md)
for precedence, numeric boundaries and exit codes.

## Development

Run `sh verify.sh` on Linux or `python verify.py` on Windows with Python 3.9+
and the Rust components rustfmt and Clippy installed. The [testing guide](docs/testing.md)
explains the independent oracle, generated cases and CI. See [status](STATUS.md)
for observed results and the [limitations](docs/limitations.md) before relying on
this experimental subset.

[Grammar](docs/grammar.ebnf) · [Architecture](docs/architecture.md) ·
[Decisions](docs/decisions.md) · [Rule coverage](docs/rules.md) ·
[Roadmap](LANGUAGE_PLAN.md)
