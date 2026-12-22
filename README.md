# ULang

ULang is a statically typed programming language created by **Muhammad Ubaid**.
The M6 release candidate supports typed functions, recursion, branches, loops, checked
signed and unsigned integers, binary64 floats, booleans, UTF-8 strings, bytes, lists, fixed arrays, tuples
and records. It also includes generic functions and records, enums, Option,
Result, pattern matching, ordered maps and sets, and typed input. Use the
interpreter to try a program or compile a standalone native executable for
your host. Programs can import modules, read files and accept command-line arguments.

[Install from source](docs/install.md) · [Learn ULang in 32 lessons](docs/tutorial.md) ·
[Handbook and library](docs/handbook.md) · [Operation index](docs/handbook.md#operation-index) · [Examples](examples/README.md) ·
[From C to ULang in ten ports](docs/c-tutorial.md) ·
[Specification index](docs/index.md) · [Error catalogue](docs/errors.md)

This is an unreleased candidate. The compiler reports `ulang 0.1.0`.
Use the Git revision to identify an exact build. See the
[changelog](CHANGELOG.md) and [compatibility policy](docs/compatibility.md).

**Upgrading from M6?** Rebuild your standalone programs. The updated runtime
rejects invalid Unicode arguments before execution and stages file writes
before replacing their destination. Review the [file rules](docs/spec.md#program-arguments-and-file-replacement).

## Hello, World!

Start with [lesson 01](docs/learn/01-first-program.md). Save this as
`practice/hello.ulg` in a new practice folder, or open the
[complete file](examples/learn/01_hello_world.ulg).

```ulg
fn main() {
    print("Hello, World!")
}
```

After [installing ULang](docs/install.md), run
`ulang interpret examples/learn/01_hello_world.ulg` from the repository root.
It prints `Hello, World!` and ends the line.

| Learn in order | What you will do |
|---|---|
| [01–04 First steps](docs/learn/01-first-program.md) | Print a message, bind values and calculate |
| [05–09 Decisions and loops](docs/learn/02-control-flow.md) | Write if, else, while, for, break and continue |
| [10–13 Functions and recursion](docs/learn/03-functions.md) | Pass arguments, return results and trace calls |
| [14–18 Data](docs/learn/04-data.md) | Work with lists, fixed arrays, slices, records, tuples and grids |
| [19–23 Data structures](docs/learn/05-structures.md) | Handle missing entries, use stacks, queues, sets and maps |
| [24–28 Input and output](docs/learn/06-io.md) | Process Unicode, errors, stdin, arguments and files |
| [29–32 Program design](docs/learn/07-design.md) | Use enums, generic types, linked lists and tests |
| [Final project](docs/tutorial.md#build-a-shopping-list-calculator) | Build and test a two-module calculator |

## Arithmetic and comparisons

The original [compiler smoke test](examples/hello.ulg) uses a different program.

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
./target/release/ulang check examples/learn/01_hello_world.ulg
./target/release/ulang interpret examples/learn/01_hello_world.ulg
./target/release/ulang run examples/learn/01_hello_world.ulg
./target/release/ulang build examples/learn/01_hello_world.ulg -o target/hello --release
./target/hello
```

### Windows x64 PowerShell

```powershell
git clone https://github.com/muhammad-ubaid1/ulang.git
Set-Location ulang
cargo build --release --locked
.\target\release\ulang.exe --version
.\target\release\ulang.exe check examples\learn\01_hello_world.ulg
.\target\release\ulang.exe interpret examples\learn\01_hello_world.ulg
.\target\release\ulang.exe run examples\learn\01_hello_world.ulg
.\target\release\ulang.exe build examples\learn\01_hello_world.ulg -o target\hello.exe --release
.\target\hello.exe
```

To put the compiler on your PATH, run `cargo install --path . --locked`
from the checkout and ensure Cargo's bin directory is on PATH. Then try
`ulang run examples/budget.ulg` or `ulang interpret examples/duration.ulg`.

The interpreter, run command and saved binary each print `Hello, World!` once.

## Command reference

| Command | Behavior |
|---|---|
| `ulang --version` | Show the compiler version |
| `ulang check FILE` | Validate a source file or project without executing it |
| `ulang interpret FILE` | Execute checked code in the reference interpreter |
| `ulang build FILE -o OUTPUT` | Compile to a native executable without running it |
| `ulang run FILE` | Compile a fresh executable, run it and clean up |
| `ulang new NAME` | Create a project with an example and a test |
| `ulang fmt FILE [--check]` | Format one source file or check it without writing |
| `ulang test [FILE]` | Interpret the entry module's tests, defaulting to the current project |
| `ulang check FILE --json` | Report a source error as a JSON object on stderr |

Use a project directory or its `ULang.toml` as FILE for project commands.
Pass program arguments after `--` for run or interpret.

For build and run, add `--release` to optimize the generated program or
`--emit-rust target/program.rs` to save the generated Rust. Both need
`rustc` on PATH and a linker. The output directory must already exist.
Windows adds `.exe` to an extensionless output. A successful build replaces
an existing output. Use separate paths for source, binary and Rust export.

A built program needs only a compatible OS and runtime libraries.
For example, copy `target/hello` to another compatible Linux x64 machine to
run it without Cargo, rustc or ULang.

## Split seconds into minutes and seconds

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

## Handling errors

`parse_int` returns either an integer or a message. Match the two cases
explicitly. Save this example as `parse.ulg` and try `ulang run parse.ulg`.

```rust
fn main() {
    match parse_int("42") {
        Ok(n) => print(n + 1),
        Err(message) => print(message),
    }
}
```

It prints `43`. Change the input to `"forty"` to see `invalid Int`.
[Checked division](examples/divide.ulg) shows how to return a Result from
your own function. It prints `5` for 20 divided by 4 and handles both
division by zero and signed overflow before performing division.

The [word counter](examples/word_frequency.ulg) uses `read_line()?` to
propagate input errors. It counts words in a `Map<String, Int>` and prints
each word and count in first-seen order. Run it from the repository root
after following the build instructions above.

**Linux**

```sh
printf 'red blue red\n' | ./target/release/ulang run examples/word_frequency.ulg --release
```

**Windows PowerShell**

```powershell
'red blue red' | .\target\release\ulang.exe run examples\word_frequency.ulg --release
```

Expected output

```text
red
2
blue
1
```

The [linked list](examples/linked_list.ulg) uses generic nodes and
`Option<Int>` links. Run `ulang run examples/linked_list.ulg` to follow
the indices from the head and print Sam, Lin and Ada on separate lines.
See [Tagged values](docs/spec.md#tagged-values) for match syntax and
the rules for error propagation.

## Reusing a function across types

Type parameters go in angle brackets on both the declaration and the
call. A generic function can use the operations available for every
value, including copying and equality.

```rust
fn twice<T>(value: T) -> List<T> {
    return [value, value]
}

fn main() {
    let words = twice<String>("hi")
    print(words[1])
    let numbers = twice<Int>(21)
    print(numbers[0] + numbers[1])
}
```

This prints `hi` and `42`. To represent alternatives, declare an enum
and match each variant. A payload binding is visible only inside its arm.

```rust
enum Event { Count(Int), Stop }

fn main() {
    for event in [Count(2), Stop] {
        match event {
            Count(n) => print(n),
            Stop => print("done"),
        }
    }
}
```

This prints `2` and `done`. Removing the Stop arm produces a missing-case
diagnostic during `ulang check`.

## Build a command-line tool

The [word counter](examples/word%20count) reads a UTF-8 file and calls
a second module to count words. After the build above, try it from the
repository root on Linux.

```sh
printf 'one two\nthree\n' > target/words.txt
./target/release/ulang test "examples/word count"
./target/release/ulang run "examples/word count" -- target/words.txt
```

In Windows PowerShell use the same project and a plain ASCII input.

```powershell
Set-Content -Encoding ascii target/words.txt 'one two three'
.\target\release\ulang.exe test "examples/word count"
.\target\release\ulang.exe run "examples/word count" -- target/words.txt
```

Expect `ok test_count` and then `3`. A missing input prints `file not found`.
Use `ulang new demo` to create your own project, then `ulang test demo`
and `ulang run demo`. See [projects, numbers and tools](docs/m5.md) for
the manifest format, local dependencies and library functions.

## Performance

[Native benchmarks](docs/benchmarks.md) include build time, startup,
memory, executable size and runtime for the same ULang, C and Rust
workloads. They also show where direct list access previously copied
the entire list and which operations still copy.

## Development

Run `sh verify.sh` on Linux or `python verify.py` on Windows with Python 3.9+
and the Rust components rustfmt and Clippy installed. The [testing guide](docs/testing.md)
explains the independent oracle, generated cases and CI. See [status](STATUS.md)
for observed results and the [limitations](docs/limitations.md) before relying on
this experimental subset.

[Grammar](docs/grammar.ebnf) · [Architecture](docs/architecture.md) ·
[Decisions](docs/decisions.md) · [Rule coverage](docs/rules.md) ·
[Roadmap](LANGUAGE_PLAN.md)

## Community and license

[Contributing](CONTRIBUTING.md) · [Reporting sensitive issues](SECURITY.md) ·
[MIT license](LICENSE)
