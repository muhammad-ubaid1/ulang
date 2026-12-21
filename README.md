# ULang

ULang is a statically typed programming language created by **Muhammad Ubaid**.
The compiler supports typed functions, recursion, branches, loops, mutable
and immutable locals, checked 64-bit arithmetic, booleans and printing. It
can interpret a file or compile it into a standalone native program for the
current host. The current milestone is M2.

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

## Functions and loops

Use `var` for a value that changes and `let` for one that stays fixed.
The compiler infers local types. Write parameter and result types explicitly.

```rust
fn main() {
    print(sum_to(5))
}

fn sum_to(n: Int) -> Int {
    var i = 1
    var total = 0
    while i <= n {
        total = total + i
        i = i + 1
    }
    return total
}
```

This prints `15`. Functions can call later declarations. Conditions require
Bool, and `&&` and `||` skip the right operand when the left decides the result.
A program can have 64 active calls including main.

Run `ulang run examples/algorithms.ulg` for recursive factorial, Euclid's GCD
and prime checking. It prints `720`, `21`, `true` and `false` on separate lines.
[The loop example](examples/loops.ulg) demonstrates break, continue and how
to skip a division by zero.

## Development

Run `sh verify.sh` on Linux or `python verify.py` on Windows with Python 3.9+
and the Rust components rustfmt and Clippy installed. The [testing guide](docs/testing.md)
explains the independent oracle, generated cases and CI. See [status](STATUS.md)
for observed results and the [limitations](docs/limitations.md) before relying on
this experimental subset.

[Grammar](docs/grammar.ebnf) · [Architecture](docs/architecture.md) ·
[Decisions](docs/decisions.md) · [Rule coverage](docs/rules.md) ·
[Roadmap](LANGUAGE_PLAN.md)
