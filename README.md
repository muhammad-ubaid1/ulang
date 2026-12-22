# ULang

ULang is a statically typed programming language for learning algorithms,
building data structures and writing command-line tools. It was created by
**Muhammad Ubaid**. Write a UTF-8 `.ulg` file, try it in the reference
interpreter, then compile the same source to a native Windows or Linux executable.

[Install](#get-started) · [Language tour](#language-tour) · [Trees and graphs](#trees-and-graphs) ·
[Projects](#create-a-project-and-run-tests) · [Commands](#command-reference) ·
[Troubleshooting](#troubleshooting) · [Documentation](#learn-ulang)

[44 lessons](docs/tutorial.md) · [Handbook](docs/handbook.md) · [For C developers](docs/c-tutorial.md) · [Examples](examples/README.md)

**Current status** · M6 release candidate · `ulang 0.1.0` · Windows x64 and Linux x86-64 ·
[MIT](LICENSE) · [Build and test results](https://github.com/muhammad-ubaid1/ulang/actions)

ULang is available from source. The version number can stay the same across
development builds, so include `git rev-parse HEAD` when reporting a problem.
See the [changelog](CHANGELOG.md) and [compatibility policy](docs/compatibility.md).

## Hello, World!

```ulg
fn main() {
    print("Hello, World!")
}
```

Every executable starts in `fn main()`. Braces enclose its statements.
`print` writes one value followed by a newline. You can find this program in
[01_hello_world.ulg](examples/learn/01_hello_world.ulg). With `ulang` already
on your PATH, run it from the repository root with

```sh
ulang interpret examples/learn/01_hello_world.ulg
```

The terminal should display `Hello, World!`. If you are starting with an empty
folder, save the listing as `hello.ulg` and use `ulang interpret hello.ulg`.

## Get started

The steps below build the compiler and run the greeting three ways. If you
need to install the tools themselves, follow the step-by-step
[Windows setup](docs/install.md#windows-x64-powershell) or
[Linux setup](docs/install.md#linux-x86-64). If you already cloned the
repository, open a terminal at the directory containing `Cargo.toml` and
start at `cargo build`.

| Prerequisite | What to install | Quick check |
|---|---|---|
| Source download | Git | `git --version` |
| Compiler toolchain | [Stable Rust with Cargo](https://rustup.rs/) | `rustc -Vv` and `cargo -V` |
| Linux native builds | Host C development tools, such as `build-essential` on Debian or Ubuntu | `cc --version` |
| Windows native builds | Visual Studio Build Tools with **Desktop development with C++**, a Windows SDK and x64 MSVC Rust | Look for `x86_64-pc-windows-msvc` in `rustc -Vv` |

Choose the commands for your operating system. Python is only needed for
the repository verification scripts.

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

### Check the results

1. `cargo build --release --locked` builds the **ULang compiler** using the
   dependency versions in `Cargo.lock`. The version command prints `ulang 0.1.0`.
2. `check` validates the source without running it. Success is silent.
3. `interpret` runs the checked program directly. `run` builds and executes
   a temporary native program. Expect one greeting from each.
4. `build` saves an executable. The final line runs that executable and prints
   the third greeting. Here `--release` optimizes **your ULang program**.

Try editing a copy of the source. Change the greeting and rerun `interpret`.
Your saved executable still prints the old text until you rebuild it.

### Make the command available everywhere

From the checkout run `cargo install --path . --locked`. Open a fresh terminal
and run `ulang --version`. If the shell cannot find it, check that Cargo's
bin directory is on PATH. Its usual location is `$HOME/.cargo/bin` on Linux
or `$HOME\.cargo\bin` in PowerShell. See [installation troubleshooting](docs/install.md#troubleshooting).

**The rest of this README** uses `ulang` for the installed command. To keep
everything in the checkout, substitute `./target/release/ulang` on Linux
or `.\target\release\ulang.exe` on Windows. Paths starting with `examples/`
are relative to the repository root.

## Learn ULang

The [beginner course](docs/tutorial.md) has 44 programs with expected output,
exercises and solutions. The [example gallery](examples/README.md) links
each lesson to its source. For quick answers, use the [handbook](docs/handbook.md),
[operation index](docs/handbook.md#operation-index) or [error catalogue](docs/errors.md).

| Learn in order | What you will do |
|---|---|
| [01–04 First steps](docs/learn/01-first-program.md) | Print a message, bind values and calculate |
| [05–09 Decisions and loops](docs/learn/02-control-flow.md) | Write if, else, while, for, break and continue |
| [10–13 Functions and recursion](docs/learn/03-functions.md) | Pass arguments, return results and trace calls |
| [14–18 Data](docs/learn/04-data.md) | Work with lists, fixed arrays, slices, records, tuples and grids |
| [19–23 Data structures](docs/learn/05-structures.md) | Handle missing entries, use stacks, queues, sets and maps |
| [24–28 Input and output](docs/learn/06-io.md) | Process Unicode, errors, stdin, arguments and files |
| [29–32 Program design](docs/learn/07-design.md) | Use enums, generic types, linked lists and tests |
| [33–38 Trees](docs/learn/08-trees.md) | Walk a hierarchy, search by key, sort with a heap, share prefixes and rebalance an AVL tree |
| [39–44 Graphs](docs/learn/09-graphs.md) | Find components, distances, schedules, two-colorings, shortest paths and spanning trees |
| [Final project](docs/tutorial.md#build-a-shopping-list-calculator) | Build and test a two-module calculator |

Coming from C? [From C to ULang](docs/c-tutorial.md) compares ten C11
programs with their ULang versions, including integer conversions, string
lengths, pointer-based structures and a file-processing utility.

## Language tour

Each program below stands on its own. Save one at a time as `practice.ulg`
in a scratch directory. Try `ulang check practice.ulg` first, then
`ulang run practice.ulg`. Complete statements usually end at a newline.
Use `//` for a comment. Save source as UTF-8 without a byte order mark.

| If you want to learn about | Start with |
|---|---|
| Calculations and branches | [Arithmetic](#arithmetic-and-comparisons) and [decisions](#variables-and-decisions) |
| Repeating work | [Loops](#repeat-a-calculation), [functions](#functions-and-loops) and [recursion](#recursion) |
| Organizing data | [Collections](#collections-and-records), [records](#records-and-tuples) and [graphs](#trees-and-graphs) |
| Missing values and failures | [Option and Result](#handling-errors) |
| Reusable code | [Generics and enums](#reusing-a-function-across-types) |
| Input, files and modules | [Text, input and files](#text-input-and-files) and [a multi-file utility](#build-a-command-line-tool) |

### Arithmetic and comparisons

The [arithmetic example](examples/hello.ulg) prints a calculation and
then checks whether it has the expected value.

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

Multiplication runs before addition here. Change the expression to
`(2 + 3) * 4` and the two lines become `20` and `false`.
The type of `x` is inferred as `Int`, a signed 64-bit integer. The result of
`==` is a `Bool`. Ordinary integer arithmetic checks overflow in both native
build modes and in the interpreter.

For smaller or unsigned values, choose `i8`, `i16`, `i32`, `i64`, `u8`,
`u16`, `u32` or `u64` explicitly. For example, `255u8` is the largest
unsigned byte. Use `Float` for binary64 values such as `2.5`. ULang requires
explicit numeric conversions. A cast like `u8(256)` traps, while
`to_u8(256)` returns a recoverable error. See [numeric operations](docs/m5.md#numeric-operations).

### Split a duration into minutes and seconds

Save this as `time.ulg` and run `ulang run time.ulg`.

```rust
fn main() {
    // Split a duration into whole minutes and leftover seconds.
    let seconds = 125
    print(seconds / 60)
    print(seconds % 60)
}
```

Integer division gives the whole minutes. Remainder gives the seconds left
over. The output is `2` followed by `5`. Try changing `125` to `true` and running
`ulang check time.ulg` to see a type error. Replacing the divisor with zero
passes checking and traps when executed. Use the [language reference](docs/spec.md)
for precedence, numeric boundaries and exit codes.

### Variables and decisions

A ticket costs 200 cents. Only deduct the price if the balance covers it.
[Run lesson 05](examples/learn/05_if_else.ulg) or try this program.

```ulg
fn main() {
    var balance = 250
    let price = 200
    if balance >= price {
        balance = balance - price
        print("Ticket purchased")
    } else {
        print("Insufficient funds")
    }
    print(balance)
}
```

`let` keeps the price fixed. `var` allows the balance to change. With 250
cents this prints `Ticket purchased` and `50`. Try 199 and you get
`Insufficient funds` and `199`. At exactly 200 the purchase succeeds
because the comparison includes equality. Conditions require a `Bool`.

### Repeat a calculation

Use `for` when you have a range or a collection. In [lesson 08](examples/learn/08_for.ulg)
the upper endpoint of `1..6` is excluded, so the last value of `n` is 5.

```ulg
fn main() {
    var total = 0
    for n in 1..6 {
        total = total + n
        print(total)
    }
}
```

The running totals are `1`, `3`, `6`, `10` and `15`. To print only the final
total, move the print statement below the closing brace of the loop.
Use `continue` to skip the remaining work for one iteration and `break`
to leave the nearest loop.

### Functions and loops

Move the sum into a function that a caller can reuse. Here `while` checks
its condition before every iteration. The parameter `n: Int` and result
`-> Int` make the function's contract explicit. Omit the arrow for a
function that returns no value.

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
A program can have up to 64 active calls including `main`.

### Recursion

[Factorial](examples/learn/12_factorial.ulg) reduces the input by one on
each call. The base case handles zero without making another call.

```ulg
fn factorial(n: Int) -> Int {
    assert(n >= 0)
    if n == 0 {
        return 1
    }
    return n * factorial(n - 1)
}

fn main() {
    print(factorial(4))
    print(factorial(0))
}
```

`factorial(4)` waits for `factorial(3)`, then multiplies its answer by 4.
On the way back up the calls return 1, 1, 2, 6 and 24. The program prints
`24` then `1`. Try a negative argument to see the assertion fail. With
`Int`, 20 factorial fits and 21 factorial overflows. A base case alone
cannot guarantee the result fits its type.

Run `ulang run examples/algorithms.ulg` for recursive factorial, Euclid's GCD
and prime checking. It prints `720`, `21`, `true` and `false` on separate lines.
[The loop example](examples/loops.ulg) demonstrates break, continue and how
to skip a division by zero.

## Collections and records

### Choosing a representation

| When you need | Use | Example |
|---|---|---|
| A growable sequence | `List<Int>` | [Collect and total values](examples/learn/14_lists.ulg) |
| Exactly three counters | `[Int; 3]` | [Fixed arrays](examples/learn/15_arrays.ulg) |
| Two related results | A tuple such as `(Int, Int)` | [Circular queue](examples/circular_queue.ulg) |
| Fields with names | A `struct` | [Player scores](examples/learn/17_records.ulg) |
| Counts by name | `Map<String, Int>` | [Count orders](examples/learn/23_map.ulg) |
| First occurrence of each name | `Set<String>` | [Deduplicate words](examples/unique_words.ulg) |
| Text or arbitrary byte values | `String` or `Bytes` | [Unicode and decoding](examples/learn/24_unicode.ulg) |

Maps and sets preserve insertion order. Their keys or elements can be
`Int`, `Bool` or `String`. Lookup currently scans the entries, which matters
for large inputs. See [collection trade-offs](docs/handbook.md#choosing-a-collection).

### Assignments and iteration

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

### Records and tuples

```ulg
struct Player {
    name: String,
    score: Int
}

fn main() {
    var player = Player { name: "Ada", score: 7 }
    let original = player
    player.score = player.score + 2
    let scores = (original.score, player.score)
    print(player.name)
    print(scores.0)
    print(scores.1)
}
```

[Lesson 17](examples/learn/17_records.ulg) prints `Ada`, `7` and `9`. The
record stores named fields, while the tuple groups the before and after
scores by position. Changing `player.score` leaves `original.score` alone.
Function parameters also receive independent values.

## Trees and graphs

The following examples introduce the two representations. To study an
algorithm in detail, open its lesson for the full source, a hand trace,
an exercise and a test. These are programs written in ULang using records
and collections. They require no additional libraries.

| Tree lessons | Graph lessons |
|---|---|
| [33 · General tree and preorder](docs/learn/08-trees.md#33-walk-a-folder-tree) | [39 · Undirected components](docs/learn/09-graphs.md#39-find-connected-components-with-dfs) |
| [34 · Binary tree and inorder](docs/learn/08-trees.md#34-traverse-a-binary-tree-in-order) | [40 · Directed distances](docs/learn/09-graphs.md#40-measure-directed-distances-with-bfs) |
| [35 · Binary search tree](docs/learn/08-trees.md#35-build-and-query-a-binary-search-tree) | [41 · DAG scheduling](docs/learn/09-graphs.md#41-order-a-dag-and-detect-cycles) |
| [36 · Binary min-heap](docs/learn/08-trees.md#36-sort-with-a-binary-min-heap) | [42 · Bipartite graphs](docs/learn/09-graphs.md#42-test-whether-a-graph-is-bipartite) |
| [37 · Unicode trie](docs/learn/08-trees.md#37-share-prefixes-with-a-trie) | [43 · Dijkstra shortest paths](docs/learn/09-graphs.md#43-find-weighted-shortest-paths-with-dijkstra) |
| [38 · AVL rotations](docs/learn/08-trees.md#38-rebalance-an-avl-search-tree) | [44 · Prim minimum spanning tree](docs/learn/09-graphs.md#44-connect-a-network-with-a-minimum-spanning-tree) |

```sh
ulang run examples/learn/38_avl.ulg
ulang test examples/learn/38_avl.ulg
ulang run examples/learn/43_dijkstra.ulg --release
```

The AVL program prints root 20, height 2, then keys 10, 20 and 30 in order.
The test prints `ok test_edges`. The last program prints distances 0, 3, 1,
4 and −1. Vertex 4 is unreachable. See the [handbook](docs/handbook.md#graphs-and-paths)
for input assumptions and a comparison of path and network costs.

### A tree with nested children

Use a list of children when each child belongs to a single parent.
Save this as `tree.ulg` and run `ulang run tree.ulg`.

```ulg
struct Tree {
    value: Int,
    children: List<Tree>
}

fn visit(node: Tree) {
    print(node.value)
    for child in node.children {
        visit(child)
    }
}

fn main() {
    let left = Tree { value: 5, children: [] }
    let right = Tree { value: 15, children: [] }
    let root = Tree { value: 10, children: [left, right] }
    visit(root)
}
```

The root holds 10. Its left and right children hold 5 and 15. Each leaf
has an empty list, so the loop ends without another recursive call.
Printing before visiting the children gives **preorder traversal**.

```text
10
5
15
```

The list lets a record contain smaller trees without requiring an infinite
record layout. This particular type allows any number of children. For a
binary tree with distinct left and right positions, use two `Option<Int>`
fields pointing to positions in a list of nodes. `None` represents a missing
child. The [linked list example](examples/linked_list.ulg) uses this technique
for a single link.

### A graph with a cycle

[graph.ulg](examples/graph.ulg) stores one list of neighbors per vertex.
Row 0 contains 1 and 2, so there are edges from 0 to both vertices.
Row 2 points back to 0, creating a cycle.

```ulg
fn main() {
    // Breadth-first traversal of a directed graph with a cycle.
    let edges: List<List<Int>> = [[1, 2], [3], [0, 3, 4], [4], []]
    var visited = [true, false, false, false, false]
    var queue = [0]
    var head = 0
    while head < queue.len() {
        let node = queue[head]
        head = head + 1
        print(node)
        for neighbor in edges[node] {
            if visited[neighbor] { continue }
            visited[neighbor] = true
            queue.push(neighbor)
        }
    }
}
```

Run `ulang run examples/graph.ulg`. The breadth-first traversal prints
`0`, `1`, `2`, `3` and `4`, one per line. Marking a vertex when it enters
the queue keeps the cycle from enqueuing 0 again. Moving `head` reads the
next item without shifting the remaining entries.

For data supplied by a user, validate every neighbor index before traversal.
Keep one row and one visited flag per vertex. To represent an undirected
edge between two different vertices, add each vertex to the other's row.

### More data structures and algorithms

| Example | What to look for | Output, one value per line |
|---|---|---|
| [Copy](examples/copy.ulg) | Independent indexed updates | 10, 99 |
| [Binary search](examples/binary_search.ulg) | Found, absent and empty cases | 3, -1, -1 |
| [Matrix multiplication](examples/matrix.ulg) | Nested fixed arrays and ranges | 58, 64, 139, 154 |
| [Stack](examples/stack.ulg) | Push, pop and empty detection | 3, 2, 1, true |
| [Circular queue](examples/circular_queue.ulg) | Record fields, wraparound and tuple returns | 1, 2, 3, 4, -1 |
| [Graph traversal](examples/graph.ulg) | Breadth-first search using list indices | 0, 1, 2, 3, 4 |

## Handling errors

### A missing value with Option

When an index may be out of range, use `.get(index)`. [Lesson 19](examples/learn/19_option.ulg)
handles both possibilities without a separate bounds check.

```ulg
fn show_color(colors: List<String>, index: Int) {
    match colors.get(index) {
        Some(color) => print(color),
        None => print("no color"),
    }
}

fn main() {
    let colors = ["red", "blue"]
    show_color(colors, 1)
    show_color(colors, 2)
}
```

Index 1 produces `blue`. Index 2 produces `no color`. Directly indexing
`colors[2]` would stop this program with a bounds trap. Use direct indexing
when an invalid index means a bug in your program.

### A failed operation with Result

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

In a function returning a compatible `Result`, you can write
`let quantity = parse_int(text)?`. On success you get the integer. On
failure the function immediately returns the error to its caller. Try
[lesson 25](examples/learn/25_result.ulg) to see how a caller distinguishes
a malformed number from a negative quantity. Use the
[error-handling guide](docs/handbook.md#absence-errors-and-traps) to choose
between absence, recoverable failure and a runtime trap.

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

## Text, input and files

A `String` holds valid UTF-8. The string `"Aπ😀"` contains three Unicode
scalars encoded in seven bytes. Use `.scalar_count()` for the first count
and `.byte_len()` for the second. Iterating a string visits one scalar at a
time. Use `Bytes` for arbitrary input and `decode_utf8` to check an encoding.
Try [lesson 24](examples/learn/24_unicode.ulg) to see both counts and the
round trip back to text.

### Command-line arguments

```sh
ulang interpret examples/learn/27_arguments.ulg -- "Ada Lovelace" Lin
```

The [greeting program](examples/learn/27_arguments.ulg) prints
`Hello, Ada Lovelace!` and `Hello, Lin!`. The quotes keep two words together.
Everything after `--` is supplied to the program. Its `args()` list excludes
the executable name. Remove the separator and both arguments to see the
default greeting.

### Count words from standard input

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

The pipe sends one line of input, then closes the stream. When reading
interactively, finish input with Ctrl+D on an empty line in a Linux terminal
or Ctrl+Z followed by Enter in a Windows console. A blank line is still a
line. [Typed input](docs/spec.md#typed-input) explains how `read_line`,
`read_int` and related functions distinguish end of input from a bad value.

### Read and save files

| Task | Operation | Handling the result |
|---|---|---|
| Read UTF-8 text | `read_text(path)` | Match `Ok(text)` or `Err(message)` |
| Save UTF-8 text | `write_text(path, text)` | Check the returned Result before assuming success |
| Combine path components | `path_join(folder, name)` | Uses the host path separator |
| Read an environment variable | `env(name)` | Handle absence with `Option<String>` |

Run `ulang run examples/learn/28_files.ulg -- examples/learn/input.txt`
to count four words. Change the argument to a nonexistent file to see
`file not found`. Relative paths start at the process working directory.
The [save example](examples/save_note.ulg) writes a note and reads it back.
Give it a fresh path in a scratch directory because a successful save
can replace an existing file.

## Create a project and run tests

Start in a writable directory where `demo` does not already exist.

```sh
ulang new demo
ulang check demo
ulang test demo
ulang run demo
```

The generated test prints `ok test_example`. Running the application prints
`Hello, ULang!`. The project separates its manifest from its entry file.

```text
demo/
├── ULang.toml
└── src/
    └── main.ulg
```

`ULang.toml` tells the compiler where execution begins.

```toml
[package]
name = "demo"
entry = "src/main.ulg"
```

Replace `demo/src/main.ulg` with the [delivery fee example](examples/learn/32_tests.ulg).
It charges 150 cents below a subtotal of 1,000 cents and nothing at or above
that boundary.

```ulg
fn delivery(subtotal: Int) -> Int {
    if subtotal >= 1000 {
        return 0
    }
    return 150
}

fn test_regular() {
    assert(delivery(999) == 150)
}

fn test_boundary() {
    assert(delivery(1000) == 0)
    assert(delivery(1001) == 0)
}

fn main() {
    print(delivery(750))
}
```

```sh
ulang fmt demo/src/main.ulg --check
ulang test demo
ulang run demo
```

Expect `ok test_regular`, `ok test_boundary` and `150`, on separate lines.
The test runner finds parameterless `test_*` functions returning Unit in
the entry module. It runs them in declaration order without calling `main`
automatically. Change `>=` to `>` and rerun the tests. The case at exactly
1,000 now fails. Restore the original comparison before continuing.

## Build a command-line tool

Open the [word count project](examples/word%20count) for a complete example
of moving reusable code into its own file.

| File | Responsibility |
|---|---|
| [ULang.toml](examples/word%20count/ULang.toml) | Names the package and points to the entry file |
| [src/main.ulg](examples/word%20count/src/main.ulg) | Imports `words`, reads a file, handles errors and defines a test |
| [src/words.ulg](examples/word%20count/src/words.ulg) | Exports `pub fn count` for use as `words.count(text)` |

Place imports before declarations. Top-level names are private by default.
Import a sibling source file by its name without `.ulg`. For a local package
dependency, declare its directory under `[dependencies]` in the manifest
and pass the project directory or manifest to the compiler. The
[module guide](docs/m5.md#source-units) explains path and visibility rules.

From the repository root on Linux, create a sample file and run the test
and program. The commands replace `target/words.txt`, so use a fresh path if you need to keep that file.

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
For a guided project of your own, build the [basket calculator](docs/tutorial.md#build-a-shopping-list-calculator)
with two modules, argument validation, tests and a standalone executable.

## Command reference

| Command | Behavior |
|---|---|
| `ulang --help` | Show command syntax and available flags |
| `ulang --version` | Show the compiler version |
| `ulang check FILE` | Validate a source file or project without executing it |
| `ulang interpret FILE` | Execute checked code in the reference interpreter |
| `ulang build FILE -o OUTPUT` | Compile to a native executable without running it |
| `ulang run FILE` | Compile a fresh executable, run it and clean up |
| `ulang new NAME` | Create a project with an example and a test |
| `ulang fmt FILE [--check]` | Format one source file or check it without writing |
| `ulang test [FILE]` | Interpret the entry module's tests, defaulting to the current project |
| `ulang check FILE --json` | Report a source error as a JSON object on stderr |

Replace `FILE`, `NAME` and `OUTPUT` with your own paths or project name.
Square brackets indicate optional arguments. For check, interpret, build,
run and test you can use a project directory or its `ULang.toml` as FILE.
Pass program arguments after `--` for run or interpret.

For build and run, add `--release` to optimize the generated program or
`--emit-rust target/program.rs` to save the generated Rust. Both need
`rustc` on PATH and a linker. The output directory must already exist.
Windows adds `.exe` to an extensionless output. A successful build replaces
an existing output. Use separate paths for source, binary and Rust export.

A built program needs only a compatible OS and runtime libraries.
For example, copy `target/hello` to another compatible Linux x64 machine to
run it without Cargo, rustc or ULang.

### How the compiler works

```text
.ulg source
    ↓
lexer → parser → name and type checks
    ↓
checked IR
    ├── interpret → reference interpreter
    └── build or run → generated Rust → rustc + linker → executable
```

The interpreter and native compiler share the same checked intermediate
representation (IR). `check` stops after front-end validation. `interpret`
evaluates that representation directly. Native builds emit Rust, compile it
and include the runtime in the executable. To inspect a generated program
after setting up the repository, run

```sh
ulang build examples/hello.ulg -o target/arithmetic --emit-rust target/arithmetic.rs
```

Run `./target/arithmetic` on Linux or `.\target\arithmetic.exe` in
PowerShell. It prints `14` and `true`. The generated Rust is useful for
investigating compiler behavior. Make changes to the original ULang file
and rebuild to keep the two in sync.

## Troubleshooting

If a command fails, start with the first diagnostic. It identifies the
source location when available. For a reproducible example, replace
`var balance` with `let balance` in a copy of the ticket example and check
the file. The assignment in the successful branch now produces `E107`.
Restore `var` because that branch needs to change the balance.

| Symptom | What to check |
|---|---|
| The shell cannot find `ulang` | Try the repository executable path and inspect PATH in a fresh terminal. |
| `check` succeeds but `run` fails to compile | Check `rustc -Vv`, the host linker and permissions on the temporary directory. |
| The executable still prints old output | Rebuild the saved binary with `build`. `run` uses a separate temporary program. |
| A project import fails | Check the project entry, spelling, dependency paths and `pub` visibility. |
| Input appears to hang | A read may still be waiting for a line or end of input. |
| A program exits with `R004` | Inspect the index and collection length, or use `.get()` when absence is valid. |

For scripts, `ulang check FILE --json` reports a source error on stderr
with a code, message and location. Exit codes distinguish success (0),
source or validation failures (1), invalid command usage (2), runtime
traps (3) and compiler or host failures (4). A program that handles
`Err` and returns normally can still exit with 0. See the
[diagnostic catalogue](docs/errors.md) for details.

## Performance and current limits

- The native target is the current host. Windows MSVC applications may
  need the Visual C++ runtime. Linux systems need compatible libraries.
- The limit of 64 active calls includes `main`. Runtime data has a separate
  depth limit of 96 levels including leaves. For deep graphs, use an
  explicit stack or queue and store links as indices.
- Copying nested collections can be expensive. File reads buffer the whole
  file. Run trusted programs only. They have access to the host user's
  files and environment.
- Local dependencies stay inside the project. The compiler has no public
  package registry, C FFI or cross-compilation option.

[Native benchmarks](docs/benchmarks.md) include build time, startup,
memory, executable size and runtime for the same ULang, C and Rust
workloads. They also show where direct list access previously copied
the entire list and which operations still copy.

**Upgrading from M6?** Rebuild existing programs to include the updated
runtime. It rejects malformed Unicode arguments before execution and
stages file writes before replacing the destination. Review the
[file rules](docs/spec.md#program-arguments-and-file-replacement) and
[known limits](docs/limitations.md) for metadata and durability details.

## Development

To work on the compiler, install Python 3.9 or newer and run
`rustup component add clippy rustfmt`. On Linux, the C comparisons also
need a C11 compiler available as `cc`.

| Platform | Standard suite | Extended suite |
|---|---|---|
| Linux | `sh verify.sh` | `sh verify.sh --extended` |
| Windows PowerShell | `python verify.py` | `python verify.py --extended` |

Verification checks formatting, Clippy, Rust tests in both profiles,
generated programs, interpreter and native output, error paths, example
listings and a deliberate compiler fault in an isolated copy. The extended
suite increases the generated sample size. See the [testing guide](docs/testing.md)
for focused commands and [status](STATUS.md) for observed results.

[Specification index](docs/index.md) · [Grammar](docs/grammar.ebnf) ·
[Architecture](docs/architecture.md) · [Decisions](docs/decisions.md) ·
[Rule coverage](docs/rules.md) · [Roadmap](LANGUAGE_PLAN.md)

## Community and license

Read the [contributor guide](CONTRIBUTING.md) before proposing a change.
For a bug report include a minimal `.ulg` program, the exact command,
the expected and actual output, your operating system and the Git revision.
Follow the [security reporting instructions](SECURITY.md) for sensitive issues.

ULang is distributed under the [MIT license](LICENSE).
