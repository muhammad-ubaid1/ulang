# ULang

ULang is a statically typed programming language created by **Muhammad Ubaid**.
The M3 compiler supports typed functions, recursion, branches, loops, checked
64-bit integers, booleans, UTF-8 strings, bytes, lists, fixed arrays, tuples
and records. Use the interpreter to try a program or compile a standalone
native executable for your host.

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

## Collections and records

Run `ulang run examples/copy.ulg` to see how copies work.

```rust
fn main() {
    let a = [10, 20, 30]
    var b = a
    b[0] = 99
    print(a[0])
    print(b[0])
}
```

The output is `10` then `99`. The assignment changes only the copy.
A nonempty list gets its element type from its contents. Give an empty list
a type, as in `var scores: List<Int> = []`. Use `[Int; 3]` for a fixed array.

```rust
fn main() {
    var names = ["Ada", "Lin"]
    for name in names {
        print(name)
        names.push(name)
    }
    print(names.len())
}
```

This prints `Ada`, `Lin` and `4` on separate lines. The loop visits a snapshot
of the original two names. See [Practical data](docs/spec.md#practical-data)
for indexing, optional lookups, slices and Unicode scalar iteration.

| Example | What to look for | Output, one value per line |
|---|---|---|
| [Copy](examples/copy.ulg) | Independent indexed updates | 10, 99 |
| [Binary search](examples/binary_search.ulg) | Found, absent and empty cases | 3, -1, -1 |
| [Matrix multiplication](examples/matrix.ulg) | Nested fixed arrays and ranges | 58, 64, 139, 154 |
| [Stack](examples/stack.ulg) | Push, pop and empty detection | 3, 2, 1, true |
| [Circular queue](examples/circular_queue.ulg) | Record fields, wraparound and tuple returns | 1, 2, 3, 4, -1 |
| [Graph traversal](examples/graph.ulg) | Breadth-first search using list indices | 0, 1, 2, 3, 4 |

## Development

Run `sh verify.sh` on Linux or `python verify.py` on Windows with Python 3.9+
and the Rust components rustfmt and Clippy installed. The [testing guide](docs/testing.md)
explains the independent oracle, generated cases and CI. See [status](STATUS.md)
for observed results and the [limitations](docs/limitations.md) before relying on
this experimental subset.

[Grammar](docs/grammar.ebnf) · [Architecture](docs/architecture.md) ·
[Decisions](docs/decisions.md) · [Rule coverage](docs/rules.md) ·
[Roadmap](LANGUAGE_PLAN.md)
