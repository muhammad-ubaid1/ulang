# ULang handbook and library reference

[Install](install.md) · [Guided project](tutorial.md) · [Examples](../examples/README.md) · [Specification](spec.md) · [Diagnostics](errors.md)

Use this page to look up an operation, its return type and what happens at a boundary. In the tables `T` and `V` stand for a value type, `K` for a supported key type, `I` for one integer type and `N` for one numeric type. They are placeholders. Spell the concrete type in your program. Use the [grammar](grammar.ebnf) and [precedence table](spec.md#expressions) for parsing details.

## Writing a source file

Save UTF-8 without a BOM in a `.ulg` file. Use LF or CRLF. Identifiers start with an ASCII letter or underscore, then letters, digits or underscores. Case matters. Unicode belongs in strings, paths and comments. The reserved words are `fn let var const struct enum match if else while for in break continue return import pub print true false`. Use `//` for a comment through end of line.

A file starts with imports and then declarations. One `fn main()` is required for an executable. It takes no parameters and has no result. Use braces for every block. A complete statement ends at a newline, semicolon or closing brace. Continue after an operator or inside parentheses or brackets. Put a returned expression on the same line as `return`. Put an operator at the end of a continued line.

| Form | Scope and effect |
|---|---|
| `let limit = 10` | Infer an immutable local. A declaration must initialize the variable. |
| `var total: Int = 0` | Mutable local with an explicit type. Later `total = total + 1` must keep the type. |
| `const RATE = 2` | Evaluate at compile time. Use earlier scalar constants, literals and scalar operators. Calls, I/O and runtime reads are forbidden. |
| `{ let x = 1 }` | A binding ends with its block. Reuse after the block is allowed. Shadowing a live binding is rejected. |
| `fn twice(x: Int) -> Int { return x * 2 }` | Explicit parameter and return types. Forward calls and recursion work. Every reachable exit must return a value. Parameters are immutable copies. |
| `fn show(n: Int) { print(n) }` | Omitting the return type gives Unit. Use a standalone call, fall through or use bare `return`. |
| `if n < 0 { return } else if n == 0 { print(0) } else { print(n) }` | Conditions require Bool. Only one branch runs. No semicolon before else. |
| `while remaining > 0 { remaining = remaining - 1 }` | Recheck before each iteration. `continue` restarts the nearest loop and `break` leaves it. |
| `for i in 0..3 { print(i) }` | An immutable binding for each value, here 0, 1, 2. Ranges are lazy and half-open. Equal or reversed endpoints give no values. |
| `for item in items { print(item) }` | Evaluate the source once and iterate over a snapshot. Later changes to the original do not affect this traversal. |

Evaluate operands and call arguments once from left to right. Assignment is a statement. When assigning through a path such as `rows[i].count`, the root must be mutable. The destination is checked again if evaluation of the right side changes the container. Values copy independently across bindings, calls, returns and slices. Large or nested values can be expensive. See [scope and resource bounds](limitations.md).

## Expressions and numbers

From tightest to loosest, use field access, calls, indexing and `?`, then unary `-` and `!`, then `* / %`, then `+ -`, then `< <= > >= == !=`, then `&&`, then `||`, then `..`. Group with parentheses. Arithmetic associates left. Comparisons and ranges cannot chain. Use `0 <= i && i < xs.len()`. A false left operand of AND or a true left operand of OR skips the right operand. Both sides must type check. Only Bool can be used for logic. Equality is structural for like types. Ordering requires numbers of the same type.

| Type | Values | Example |
|---|---|---|
| `Bool` | `true` or `false` | `!false` |
| `i8`, `u8` | −128 to 127 and 0 to 255 | `-128i8`, `255u8` |
| `i16`, `u16` | −32,768 to 32,767 and 0 to 65,535 | `-9i16`, `500u16` |
| `i32`, `u32` | −2³¹ through 2³¹−1 and 0 through 2³²−1 | `1i32`, `1u32` |
| `Int` or `i64`, `u64` | −2⁶³ through 2⁶³−1 and 0 through 2⁶⁴−1 | `1_000`, `4i64`, `10u64` |
| `Float` | IEEE binary64 | `-0.5`, `3.0` |
| `Range` | Int endpoints, exclusive upper bound | `let r = -2..2` |
| `Unit` | No value literal | Return type of a procedure |

Integer tokens are decimal. Place a single underscore between digits for readability. A width suffix goes directly after the last digit. Only direct negation of the magnitude can spell a signed minimum. Float requires digits on both sides of the dot and has no exponent syntax. Mixed numeric types require a cast.

Integer `+ - * / %` and signed negation check overflow in every profile. Division truncates toward zero. `-7 / 3` gives −2 and `-7 % 3` gives −1. Minimum divided by or reduced modulo −1 traps with R001. Integer zero divisors trap with R002. A failing constant gives E222 during checking. Float follows binary64, including signed zero, infinities and NaN. NaN compares unequal even to itself. No implicit tolerance is used.

| Call | Returns | Example or boundary |
|---|---|---|
| `abs(Int)` | Int | `abs(-4)` gives 4. The minimum Int overflows. |
| `sqrt(Float)` | Float | `sqrt(9.0)` gives 3. Negative inputs produce NaN. |
| `wrapping_add(I,I)`, `wrapping_sub(I,I)`, `wrapping_mul(I,I)` | I | `wrapping_add(255u8, 1u8)` gives 0u8. Both inputs must have the same width and sign. |
| `bit_and(I,I)`, `bit_or(I,I)`, `bit_xor(I,I)`, `bit_not(I)` | I | `bit_and(6u8, 3u8)` gives 2u8. Signed values use two's complement. |
| `shl(I,Int)`, `shr(I,Int)` | I | Left shifts discard high bits. Right shifts sign extend signed values. A count outside 0 through width−1 traps with R009. |
| `Int(n)`, `Float(n)`, `i8(n)`, `i16(n)`, `i32(n)`, `i64(n)`, `u8(n)`, `u16(n)`, `u32(n)`, `u64(n)` | Chosen type | `Int(-2.9)` gives −2. Invalid casts trap with R008. Lowercase `int` and `float` are also accepted as conversion calls. |
| `to_int`, `to_float`, `to_i8`, `to_i16`, `to_i32`, `to_i64`, `to_u8`, `to_u16`, `to_u32`, `to_u64` | `Result<N,String>` | One numeric argument. `to_u8(256)` yields `Err("conversion out of range")`. `to_Int` and `to_Float` are also recognized. |

Integer-to-Float conversion rounds to nearest with ties to even. Precision can be lost beyond 2⁵³. Converting Float to integer truncates toward zero, then checks range. NaN and infinities cannot be converted to an integer. See [bit flags](../examples/permissions.ulg) and [averaging](../examples/average.ulg).

## Text and raw bytes

A `String` is immutable UTF-8. Join with `+`. Compare the exact sequence with `==` or `!=`. There is no automatic Unicode normalization or integer indexing. Escape forms are `\"`, `\\`, `\n`, `\r`, `\t`, `\0` and `\u{1F600}` with one through six hexadecimal digits naming a Unicode scalar. Use `b"\x00\xff"` for arbitrary bytes. Plain text in byte literals encodes as UTF-8.

| Operation | Result and use |
|---|---|
| `s.is_empty()` | Bool, true for an empty string. |
| `s.byte_len()` or `byte_len(s)` | Int count of UTF-8 bytes. `"π"` uses two. Also accepts Bytes. |
| `s.scalar_count()` or `scalar_count(s)` | Int count of Unicode scalar values. Combining marks count separately. |
| `s.scalars()` | `List<String>` with one scalar per entry. `for c in s` yields the same elements. |
| `s.bytes()` | Bytes holding the text's UTF-8 encoding. |
| `s.split_whitespace()` | `List<String>` of nonempty words separated by Unicode whitespace. Punctuation stays attached. |
| `Bytes([0, 255])` or `let b: Bytes = [65]` | Byte values use Int elements. Values outside 0 through 255 trap with R005. Conversion accepts an Int list or array. |
| `decode_utf8(b)` | `Result<String,String>` with exact decoded text or `Err("invalid UTF-8")`. |

## Sequences and indexing

`let a = [1, 2]` infers `List<Int>`. Use `var xs: List<Int> = []` for an empty list and `let pair: [Int; 2] = [4, 5]` for a fixed array. Type and element count must match the annotation. All three sequence types below use zero-based Int positions.

| Receiver | Operation | Result |
|---|---|---|
| List, array, Bytes | `xs.len()`, `len(xs)`, `xs.is_empty()` | Int element count or Bool. |
| List, array, Bytes | `xs[i]`, `xs[i] = value` | Read or update one element. Outside `0 <= i && i < xs.len()` traps with R004. |
| List, array, Bytes | `xs.get(i)` | `Option<T>` with None for any invalid position, including negative. |
| List, array, Bytes | `xs[a..b]`, `xs.slice(a,b)` | Independent copy from a inclusive through b exclusive. Arrays yield lists. Bytes stays Bytes. Require `0 <= a`, `a <= b` and `b <= xs.len()`. |
| Mutable List or Bytes | `xs.push(x)`, `xs.insert(i,x)` | Unit. Append or insert before i. Insertion at the length appends. |
| Mutable List or Bytes | `xs.pop()` | `Option<T>`. Remove the last entry or give None if empty. |
| Mutable List or Bytes | `xs.remove(i)` | T. Remove the entry and shift following entries left. Invalid positions trap. |
| Mutable List or Bytes | `xs.clear()` | Unit. Remove every entry. |
| `List<Int>` | `sorted(xs)` | New list in ascending order. The original stays unchanged. |
| `List<Int>` | `search(xs,n)` | Int index of first match, or −1. Check that value before indexing. |

## Ordered dictionaries and sets

Use `var counts = Map<String, Int>()` or `var seen = Set<String>()`. The key or set element type must be Int, Bool or String. Both support `len()`, `is_empty()` and mutable `clear()`. Lookup and removal scan linearly. Equality includes insertion order. A new insertion appends, an existing map key keeps its position, and removal followed by reinsertion moves it to the end.

| Collection | Operation | Effect |
|---|---|---|
| `Map<K,V>` | `m.contains_key(k)`, `m.get(k)` | Bool membership or `Option<V>` copy. |
| `Map<K,V>` | `m.insert(k,v)`, `m.remove(k)` | Insert or overwrite with Unit result. Removal returns the old value as `Option<V>`. |
| `Set<K>` | `s.contains(k)`, `s.insert(k)`, `s.remove(k)` | Bool membership, or whether insertion or removal changed the set. |
| Both | `for entry in m`, `for key in s` | Snapshot in insertion order. Map entries are tuples with `entry.0` as key and `entry.1` as value. |

See [word frequency](../examples/word_frequency.ulg) and [first occurrences](../examples/unique_words.ulg).

## Records, variants and generics

- Group two to twelve values in a tuple, for example `let point = (3, 4)`. Its type is `(Int, Int)`. Use `point.0` and `point.1`. Fields can have different types.
- Declare `struct Point { x: Int, y: Int }` and build `var p = Point { y: 2, x: 1 }`. Every field appears once. Initializers run in written order. Use `p.x = 3`. Two differently named records are distinct types even if their fields agree.
- Declare `enum Action { Stop, Move((Int, Int)) }`. A variant has zero or one payload. Pack several values in a tuple. Use `Move((1, 2))`. Destructure the outer tag with `match action { Stop => return, Move(p) => print(p.0) }`. A final `_` can cover remaining tags. Each arm runs one statement or block. Matching is exhaustive. Patterns do not nest and there are no guards.
- Declare `fn id<T>(x: T) -> T { return x }` and `struct Boxed<T> { value: T }`. Use `id<Int>(4)` and `Boxed<String> { value: "ok" }`. Generic functions must be valid for all their type arguments. Copying and equality are available. Do not assume an arbitrary T supports arithmetic. The compiler requires explicit type arguments. User enums are nongeneric.
- Avoid cycles through inline values, including tuples, records, enums, fixed arrays, Option and Result. `struct Tree { children: List<Tree> }` uses a list to break the inline cycle. For graphs and linked data use checked indices into a list. See [inventory](../examples/inventory.ulg), [linked list](../examples/linked_list.ulg) and [graph traversal](../examples/graph.ulg).

## Absence, errors and traps

| Form | How to use it |
|---|---|
| `Option<T>` | `let n: Option<Int> = None` or `let n = Some(3)`. Use `n.is_some()`, `n.is_none()` or `n.unwrap_or(0)`. The fallback is always evaluated. |
| `Result<T,E>` | `let r: Result<Int,String> = Ok(4)` or `Err("missing")` in the same context. Supply an expected type for the other variant. Direct Result locals must use let. |
| `match r { Ok(v) => print(v), Err(e) => print(e) }` | The subject runs once. The payload binding is an immutable copy scoped to one arm. Use analogous Some and None arms for Option. |
| `let v = parse_int(text)?` | Inside a Result function, unpack Ok or return Err immediately. The error type must agree. In an Option function, `?` unwraps Some or returns None. |
| `assert(condition)` | Unit on true. False stops the program with R007 in every profile. |

A direct Result cannot be discarded. Read the binding on every possible path before leaving scope. An optional loop body, a short-circuited operand or a later read following a possible early return may be insufficient. The analysis tracks direct values, with limits for aggregates and generic parameters. A runtime trap stops execution after flushing previous output. It cannot be caught with `?`. See [checked division](../examples/divide.ulg) and the [error catalogue](errors.md).

## Standard input and output

`print(x)` is a statement for numeric values, Bool and String. It writes one line with an LF terminator. Use one print per value. For records, tuples and collections print fields or loop through elements. No automatic prompts are emitted. Read functions consume one whole line, removing LF and any immediately preceding CR. An unterminated final line counts. A missing line is different from an empty line.

| Call | Return type | Contract |
|---|---|---|
| `read_line()` | `Result<Option<String>,String>` | EOF gives Ok(None). A blank line gives Ok(Some("")). Read failures and invalid UTF-8 give Err. |
| `read_int()` | `Result<Option<Int>,String>` | As above, but parse a signed decimal Int. A blank line and overflow give Err. |
| `read_bool()` | `Result<Option<Bool>,String>` | A line must trim to lowercase true or false. |
| `parse_int(s)` | `Result<Int,String>` | Trim whitespace, then parse decimal digits with optional sign. Source suffixes and separators are invalid input. |
| `parse_bool(s)` | `Result<Bool,String>` | Trim whitespace and recognize true or false. |

The [average program](../examples/average.ulg) demonstrates both EOF and propagation. Redirect a file or pipe data for repeatable tests.

## Files, environment and process data

| Call | Result | Usage and limits |
|---|---|---|
| `args()` | `List<String>` | Program arguments only. Use `args().get(0)` to avoid a bounds trap. Invalid Unicode fails before main with ARG001. |
| `env(name)` | `Option<String>` | `env("LANG").unwrap_or("unknown")`. Missing, invalid or unrepresentable values give None. |
| `path_join(base,child)` | String | Build a path with host separators. Absolute children can replace the base. This is not a sandbox. |
| `exists(path)` | Bool | False also covers some access failures. Open the file and handle the actual result. |
| `read_text(path)` | `Result<String,String>` | Read the whole file as UTF-8. Preserve line endings and NUL. No automatic decoding of other encodings. |
| `write_text(path,text)` | `Result<Bool,String>` | Replace a regular file or create a new entry in an existing directory. Ok(true) follows successful rename. Handle permission, storage and path failures. No automatic newline. |
| `unix_time()` | Int | Host clock in whole seconds since the Unix epoch, with zero fallback before the epoch. Unsuitable for measuring elapsed time reliably. |
| `random(seed)` | Int | One repeatable wrapping step, `seed × 6364136223846793005 + 1442695040888963407` modulo 2⁶⁴ viewed as a signed integer. Feed back the result for a sequence. For simulations only. |

Read the [write contract](spec.md#program-arguments-and-file-replacement) before saving important files. Writes can change file identity, ownership and metadata. Use only trusted directories. Files are buffered in memory. Host application privileges apply to interpreted and compiled code.

## Projects and commands

Use a project directory when you need a manifest or dependencies. Import siblings with `import words` and call `words.count(text)`. Mark exported declarations with `pub`. Imports are file-local and precede all declarations. Avoid duplicate names, cycles, paths outside the root and names already in use. The [manifest reference](m5.md#source-units) lists the accepted subset of TOML and local dependency layout.

| Command | Scope |
|---|---|
| `ulang --help`, `ulang -h`, `ulang --version` | Usage or compiler version. Keep the checkout revision for precise reproduction. |
| `ulang new NAME` | Create an unused directory, ULang.toml and src/main.ulg with a sample test. |
| `ulang fmt FILE [--check]` | Normalize indentation and trailing spaces in one source. Check mode reports changes without writing. |
| `ulang check FILE [--json]` | Read and check the entry and imports without executing. JSON source errors go to stderr. |
| `ulang interpret FILE [-- ARGS...]` | Run checked code without invoking rustc. |
| `ulang build FILE -o OUTPUT [--release] [--emit-rust PATH]` | Compile a standalone host executable. Add --release for optimization. The optional export contains generated source. |
| `ulang run FILE [--release] [--emit-rust PATH] [-- ARGS...]` | Compile and execute a fresh native program in temporary storage. |
| `ulang test [FILE]` | Interpret parameterless Unit functions named test_* in the entry module, in declaration order. Omitting FILE selects the current project. No tests is an error. |

For check, interpret, build, run and test, FILE can name a source, a project directory or its ULang.toml. A standalone file only enables sibling imports. Use a writable existing directory for build outputs and keep paths distinct. A compatible standalone binary does not invoke the compiler. Rebuild after runtime fixes.

The process statuses are 0 for success, 1 for source or project failure, 2 for command usage including ARG001, 3 for a language trap and 4 for compiler, output or host failure. Handling an Err by printing its text and returning normally gives status 0. There is no general process-exit function in this version.

For precise limits and unsupported areas see [limitations](limitations.md), [the grammar](grammar.ebnf) and [the coverage table](rules.md).
