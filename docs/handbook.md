# The ULang Handbook

**A guide to writing, understanding and maintaining ULang programs**

ULang 0.1.0 · Muhammad Ubaid · Windows x64 and Linux x86-64

[Installation](install.md) · [Beginner course](tutorial.md) · [For C programmers](c-tutorial.md) · [Examples](../examples/README.md) · [Formal reference](spec.md) · [Error catalogue](errors.md)

## How to use this book

If you are learning to program, begin with [Hello World](learn/01-first-program.md) and keep this book open as a reference. If you already write software, read the first chapter and then choose the chapter for your task. If your program failed, start with the [diagnostic procedure](#diagnostic-workflow). For a quick lookup use the [operation index](#operation-index) or search for the exact spelling with Ctrl+F.

Every complete listing in this handbook begins with a filename comment. Save the text including the comment as a UTF-8 .ulg file in a scratch directory. Use `ulang check bindings.ulg` and `ulang interpret bindings.ulg` for the first listing. Substitute each later filename. `ulang run bindings.ulg --release` builds and runs optimized native code. The chapter on input requires three supplied lines and EOF. The chapter on files writes a named file, so use an empty directory.

In a type signature `T`, `K` and `V` are placeholders for an element, key or value type. `I` stands for one integer type and `N` for one numeric type. In command descriptions, capitalized words such as FILE represent a path you provide. Brackets around an option mean it can be omitted. In ULang code brackets are literal syntax for lists, arrays, indexing and slicing.

## Contents

**Part I · The language**

- [1. Reading and running a program](#reading-and-running-a-program)
- [2. Writing a source file](#writing-a-source-file)
- [3. Bindings and scope](#bindings-and-scope)
- [4. Evaluation order](#evaluation-order)
- [5. Branches and repetition](#branches-and-repetition)
- [6. Functions and recursion](#functions-and-recursion)

**Part II · Values and data structures**

- [7. Expressions and numbers](#expressions-and-numbers)
- [8. Text and raw bytes](#text-and-raw-bytes)
- [9. Choosing a collection](#choosing-a-collection)
- [10. Sequences and indexing](#sequences-and-indexing)
- [11. Ordered dictionaries and sets](#ordered-dictionaries-and-sets)

**Part III · Modeling a problem**

- [12. Records, variants and generics](#records-variants-and-generics)
- [13. Modeling alternatives](#modeling-alternatives)
- [14. Generic programs](#generic-programs)
- [15. Absence, errors and traps](#absence-errors-and-traps)

**Part IV · Input, output and algorithms**

- [16. Standard input and output](#standard-input-and-output)
- [17. Files, environment and process data](#files-environment-and-process-data)
- [18. Bit fields and masks](#bit-fields-and-masks)
- [19. Binary search case study](#binary-search-case-study)
- [20. Trees and search structures](#trees-and-search-structures)
- [21. Graphs and paths](#graphs-and-paths)

**Part V · Build and maintain a project**

- [22. Modules and packages](#modules-and-packages)
- [23. Projects and commands](#projects-and-commands)
- [24. Testing and debugging](#testing-and-debugging)
- [25. Diagnostic workflow](#diagnostic-workflow)
- [26. Practical limits](#practical-limits)

**Appendices**

- [27. Operation index](#operation-index)
- [28. Glossary](#glossary)
- [29. Further reading](#further-reading)

### Find the right starting point

| I need to… | Start with |
|---|---|
| Write my first program and keep the executable | [Setup](install.md) and [lesson 01](learn/01-first-program.md) |
| Decide between let, var and const | [Bindings and scope](#bindings-and-scope) |
| Understand when expressions run | [Evaluation order](#evaluation-order) |
| Parse text without crashing | [Recoverable failures](#absence-errors-and-traps) |
| Convert integers or work with flags | [Numbers](#expressions-and-numbers) and [bit fields](#bit-fields-and-masks) |
| Choose a list, set, queue or table | [Collection selection](#choosing-a-collection) |
| Organize a hierarchy or search keys | [Trees and search structures](#trees-and-search-structures) |
| Compare routes or schedule dependencies | [Graphs and paths](#graphs-and-paths) |
| Read and replace a file safely | [Files](#files-environment-and-process-data) |
| Share code across files and test it | [Modules](#modules-and-packages) and [tests](#testing-and-debugging) |
| Build a small complete application | [The basket project](tutorial.md#build-a-shopping-list-calculator) |
| See exact syntax, limits or implementation status | [Grammar](grammar.ebnf), [limits](limitations.md) and [rule coverage](rules.md) |

# Part I · The language

## Reading and running a program

Start with the smallest complete program, `fn main() { print("Hello, World!") }`. The word fn declares a function. Main is the executable entry. The braces enclose a block, and the statement in that block prints a String. ULang begins at main regardless of its position in the source. Top-level declarations describe the program. A stray print outside a function cannot be used as startup code.

A **source file** is the text you edit. A **program** consists of the entry file and all its imported modules. A **project** adds a manifest that identifies the entry and declares local dependencies. The **compiler** is the program named ulang. The **executable** is the file you choose with the build command. Confusing the last two is a common reason for running the wrong version.

### From text to execution

1. The compiler reads the source as UTF-8 and identifies tokens such as names, literals, operators and braces. A malformed token is rejected before type checking.
2. It parses declarations, statements and expressions, resolves local and imported names, checks types, and analyzes control flow. Invalid names in a branch still count as errors even when that branch would never run.
3. A successful check produces a typed program internally. Check stops here. It does not execute ordinary calls or perform the file operations written in main. Compile-time constants are evaluated under more restrictive rules.
4. Interpret evaluates the checked program directly. Use it to try a small change or investigate a logic error without waiting for native compilation.
5. Build emits Rust, invokes the host compiler and linker, and writes the executable. Run makes a temporary build and launches it. The native executable contains the generated program and its runtime helpers. It does not invoke the reference interpreter.

Use the interpreter for quick feedback. Use a native executable for a repeatable application invocation. Both paths implement the same language rules. A different result for the same deterministic input is a bug worth reporting. Inputs such as time, environment, working directory and file contents must be held constant when comparing paths.

**Two independent optimization choices.** `cargo build --release --locked` optimizes the Rust program that implements the ULang compiler. `ulang build main.ulg -o app --release` optimizes the generated application. Changing the first affects the compiler you launch. Changing the second affects the executable you distribute. Integer checks and language traps apply in all combinations.

## Writing a source file

Save UTF-8 without a BOM in a `.ulg` file. Use LF or CRLF. Identifiers start with an ASCII letter or underscore, then letters, digits or underscores. Case matters. Unicode belongs in strings, paths and comments. The reserved words are `fn let var const struct enum match if else while for in break continue return import pub print true false`. Use `//` for a comment through end of line.

A file starts with imports and then declarations. One `fn main()` is required for an executable. It takes no parameters and has no result. Use braces for every block. A complete statement ends at a newline, semicolon or closing brace. Continue after an operator or inside parentheses or brackets. Put a returned expression on the same line as `return`. Put an operator at the end of a continued line.

### Tokens, lines and comments

The lexer reads the longest matching operator. `<=` is one token. `< =` is two. A minus sign is a prefix or infix operator according to context. The digits in `1_000` still represent decimal one thousand. A dot can introduce a field, separate a floating-point literal or combine with a second dot to form a range. Prefer spaces around binary operators when teaching or reviewing a program.

A newline can be meaningful. Write `let total = first +` followed by the next operand on the following line. A newline after a completed first operand can terminate the declaration before a leading plus on the next line. Use parentheses when a long expression spans several lines. Separate statements on the same line with semicolons. Blank lines and comments can make logical steps easier to see. A double slash inside a quoted String remains part of the String.

The grammar distinguishes expressions that yield values from statements that direct execution. `x + 1` yields a value. `x = x + 1` performs an assignment. You cannot place an assignment inside a condition. `print(x)` is a statement. A match also dispatches statements. To produce a value from several match arms, put the match inside a typed function and return from each arm.

A file has a size and token limit. Split large programs along module boundaries before reaching those limits. See [the formal grammar](grammar.ebnf) for optional separators and delimiters. A visually similar Unicode letter cannot replace an ASCII letter in an identifier.

## Bindings and scope

A **binding** associates a name with a typed value. Its **scope** is the part of the program where that name is available. Select the least changeable form that expresses your intent.

| Keyword | Initializer | Later updates | Typical use |
|---|---|---|---|
| `const` | Compile-time scalar expression | No | Protocol version, fee threshold, flag mask |
| `let` | Checked runtime expression | No | Input text, configuration, a previous value |
| `var` | Checked runtime expression | Yes, same type | Running total, position, collection under construction |

```ulg
// bindings.ulg
fn main() {
    const BASE = 10
    let extra = 2
    var total = BASE + extra
    print(total)
    {
        let increment = 2
        total = total + increment
        print(total)
    }
    let increment = 2
    print(total + increment)
}
```

**Output**

```output
12
14
16
```

The inner block can read BASE, extra and total. It also declares increment. When that block ends its increment goes out of scope. The next declaration with the same spelling introduces a new binding. The assignment to total modified the outer binding. Moving the second declaration inside the block would redeclare an active name and cause E203.

### Initialization and inference

Declare a name with an initializer. A reference to a local has to follow its declaration. There is no implicit initial zero, empty String or null. An annotation constrains the initializer. `let x: Int = 1` succeeds and `let x: Int = 1.0` fails. An annotation does not convert a number. Write `Int(1.0)` for that conversion.

The checker infers most local types from the initializer. When a literal omits information, an expected type can supply it. `let empty: List<Int> = []` specifies the element type. `let none: Option<String> = None` specifies what a present value would contain. `let good: Result<Int,String> = Ok(3)` specifies the unobserved error type. Passing such a literal to a typed parameter or returning it from a typed function can supply the same information.

Parameters and loop bindings are immutable. A var root permits assignments to its own fields and elements. A let root protects the entire value. To update an immutable parameter, bind a mutable local copy and return the updated value. For rules on direct Result bindings see [error handling](#absence-errors-and-traps).

### Constant evaluation

Module constants can be public. Block constants follow lexical scope. A constant can use earlier constants, numeric, Bool or String literals and supported scalar operations. Calls, runtime reads, ranges and mutable state are excluded. A constant that divides by zero fails checking with E222. A division by zero in an ordinary, executed initializer traps at runtime. A computed String constant is limited to 4,096 UTF-8 bytes.

### Statement reference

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

## Evaluation order

A compound expression has two orders to consider. **Precedence** determines how subexpressions group. **Evaluation order** determines when their operands are executed. Multiplication groups before addition, but the left operand of the addition is still evaluated first. Function arguments are evaluated once from left to right. Record initializers execute in the order written, even if the record declaration lists its fields in another order.

```ulg
// logic.ulg
fn probe() -> Bool {
    print("checked")
    return true
}

fn main() {
    print(false && probe())
    print(true || probe())
    print(true && probe())
}
```

**Output**

```output
false
true
checked
true
```

The first print can determine its answer from false. The second can determine its answer from true. Neither calls probe. The third needs its right operand, which prints checked and returns true. Only then can the surrounding print write the last line. This also explains why an expression with a skipped zero divisor can safely run while an unknown function in the same location would be rejected during checking.

### Precedence chart

| Priority | Operators | Grouping |
|---|---|---|
| 1, strongest | field, call, index, slice, `?` | Successive operations on the preceding value |
| 2 | unary `-` and `!` | Right to left |
| 3 | `*`, `/`, `%` | Left to right |
| 4 | `+`, `-` | Left to right |
| 5 | `<`, `<=`, `>`, `>=`, `==`, `!=` | One comparison at a time |
| 6 | `&&` | Left to right, short-circuit |
| 7 | logical OR (two vertical bars) | Left to right, short-circuit |
| 8, weakest | `..` | One range at a time |

Use parentheses to override grouping or clarify intent. `a < b < c` is rejected. Write `a < b && b < c`. If the middle expression is a call, store it once first to avoid repeating work or effects. Equality requires both operands to have the same type. It compares values, including the elements of collections in order. Binary64 NaN remains unequal to itself, even when nested in a list.

### Ordered updates

For `rows[index()].score = compute()` the target and its indices are evaluated before the new value. If evaluating a right-hand expression changes the collection, the destination is validated again before storage. A previously valid position can become invalid and trap. In a read such as `xs[xs.pop().unwrap_or(0)]`, the indexed sequence is the value observed before evaluating the index. With `[10,20,2]` the result is 2 and the remaining length is 2. Prefer separate statements when several effects make an expression difficult to reason about.

## Branches and repetition

An if chooses at most one branch. Its condition must be Bool. A missing else allows control to continue when the condition is false. In a chain, the first true condition wins. An else attaches to the preceding if, including across comments or newlines. A semicolon after the closing brace ends the if.

```ulg
// prices.ulg
fn quote(quantity: Int, price: Int) {
    if quantity < 0 || price < 0 {
        print("invalid")
        return
    }
    let shipping = 5
    print(quantity * price + shipping)
}

fn main() {
    quote(3, 20)
    quote(-1, 20)
}
```

**Output**

```output
65
invalid
```

The function has two possible exits. A negative argument prints invalid and returns immediately. A nonnegative call reaches the local declaration and prints the charge. The code illustrates control flow only. Large inputs can overflow. A real pricing function should document its input range or return a suitable error.

| Loop shape | Use it for | Exit condition to verify |
|---|---|---|
| `for i in 0..n` | Counted work | Stops before n. Starting at or above n is empty. |
| `for item in collection` | Reading every element | Traverses the original snapshot once |
| `while i > 0` | State that changes under a condition | Each continuing path must make progress |
| `while true` with a match | Reading until a signal such as EOF | At least one reachable branch should break or return |

Break leaves the nearest loop. Continue starts its next iteration. Neither can cross a function boundary. A break inside a match still targets a surrounding loop. In a while, continue goes straight to the condition. An update beneath it will be skipped. In a for, advancing to the next element is automatic. A for binding is immutable and exists only for that iteration.

The checker conservatively treats most loops as possibly running zero times. For a non-Unit function, returning only inside a for loop does not establish that a value is always returned. A literal `while true` loop has no ordinary fallthrough unless a break is reachable. Statements after an unconditional transfer are diagnosed with E206.

## Functions and recursion

A signature gives the function name, any generic parameters, typed input parameters and an optional result type. `fn greater(a: Int, b: Int) -> Bool` requires two Int arguments in order. The omitted result type is Unit. A Unit function may finish at the end of the body or use bare return. A function that promises a value must explicitly return a compatible value on all paths that reach an exit.

There is no implicit final-expression return. Use a standalone call for a procedure. An ordinary value-producing call can be used as a statement to discard its result, except for the direct Result rule. Read every called function's return contract. Forgetting to assign a returned updated record is a logical bug that can still pass checking.

### Following the call stack

```ulg
// countdown.ulg
fn count(n: Int) {
    print(n)
    if n > 0 {
        count(n - 1)
    }
}

fn main() {
    count(3)
}
```

**Output**

```output
3
2
1
0
```

Main calls count with 3. Each nonzero call prints and invokes a new count with its own n. At zero the condition fails and count returns to its caller. Each earlier call has no statements left, so control returns through them to main. At the deepest point five invocations are active, including main.

ULang allows direct recursion, mutual recursion and forward calls within the program. Function names cannot be overloaded. Arguments have no defaults. Use a different name for a different interface. The runtime checks a maximum of 64 active calls including main. A 65th call traps with R003 after argument evaluation. Tail calls count. An iterative implementation is preferable when an input can produce an arbitrarily deep chain.

[Practice functions and recursion](learn/03-functions.md) · [Back to contents](#contents)

# Part II · Values and data structures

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

### Select a numeric policy

A type represents a range and a set of operations. Use Int as a default for whole numbers and positions. Use narrower fixed widths when representing a protocol field or when the permitted range is part of the interface. A number fitting in two types does not make those types interchangeable. `1u8 + 1` is invalid because the right operand defaults to Int. Use `1u8 + 1u8` to stay narrow, or widen before adding.

```ulg
// math.ulg
fn main() {
    print(7 / 3)
    print(-7 / 3)
    print(-7 % 3)
    print(wrapping_add(250u8, 10u8))
    match to_u8(260) {
        Ok(byte) => print(byte),
        Err(message) => print(message),
    }
}
```

**Output**

```output
2
-2
-1
4
conversion out of range
```

In the fourth line, adding 250 and 10 mathematically gives 260. The remainder modulo 256 is 4, which is the requested wrapping result. The final conversion asks whether the mathematical value 260 fits. It does not. The match handles the failed conversion and execution ends normally.

| Desired behavior | Expression | What the caller sees |
|---|---|---|
| Keep the mathematical answer if it fits in Int | `Int(250u8) + Int(10u8)` | 260 |
| Treat the narrow overflow as a defect | `250u8 + 10u8` | R001 during execution |
| Reduce modulo 256 | `wrapping_add(250u8, 10u8)` | 4u8 |
| Ask for a narrow value and recover if impossible | `to_u8(260)` | Err with an explanation |
| Require the conversion to succeed | `u8(260)` | R008 during execution |

For money in a single fixed unit, a whole number of the smallest unit usually makes rounding explicit. For measurements, use Float and define the permitted error. A Float has 53 significant binary digits. Every integer from −2⁵³ through 2⁵³ is exactly representable. Beyond that interval consecutive integers can round to the same Float.

### Numeric boundaries worth testing

- The minimum Int is `-9223372036854775808`. Its positive magnitude alone is too large. Negating that minimum or taking its absolute value overflows.
- The maximum u64 is `18446744073709551615u64`. Values larger than the maximum Int need a checked or fallible conversion before use as indices.
- Floating-point division by zero can produce infinity or NaN. `0.0 / 0.0` gives NaN. Use `x != x` if you specifically need to detect NaN. Do not treat a false ordered comparison as evidence that the opposite comparison holds.
- `0.0` and `-0.0` compare equal. Display can still distinguish their signs. Printing a Float uses the host Rust binary64 display convention, including inf, -inf and NaN. The printed representation is not a currency formatter.
- Source integer literals can have separators. `parse_int("1_000")` rejects the underscore. Parsing input text and scanning source code are separate operations.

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

### Choose the unit first

| Text | UTF-8 bytes | Scalars | Reason |
|---|---:|---:|---|
| Empty string | 0 | 0 | There is no terminating byte in the length. |
| `"A"` | 1 | 1 | ASCII uses one byte. |
| `"π"` | 2 | 1 | One scalar encoded in two bytes. |
| `"😀"` | 4 | 1 | One supplementary scalar. |
| `"e\u{301}"` | 3 | 2 | The accent is a separate combining mark. |
| `"\u{E9}"` | 2 | 1 | Precomposed é. |

The last two strings can look the same and still compare unequal. A Map keyed by String can therefore hold both. If your domain needs canonical normalization, define a normalization policy outside this library. Counting scalars is useful for traversing text but will not determine terminal display width.

### Decode a small packet

```ulg
// packet.ulg
fn main() {
    let data: Bytes = [1, 2, 65]
    let number = shl(data[0], 8) + data[1]
    print(number)
    print(data[2])
    match decode_utf8(data[2..3]) {
        Ok(text) => print(text),
        Err(message) => print(message),
    }
}
```

**Output**

```output
258
65
A
```

The first two bytes encode a big-endian number. Shifting the first byte left by eight places yields 256. Adding 2 gives 258. The third element has the integer value 65. The slice isolates its byte representation and the decoder recognizes the UTF-8 letter A.

With input of unknown length, check that at least three bytes exist before indexing. Verify the format independently of the encoding. A valid UTF-8 payload is no guarantee that a header or length field makes sense. Byte values stored in Bytes are Int elements in the range 0 through 255. Native storage need not occupy one byte per element. See [performance limits](limitations.md).

A String cannot be updated character by character. For a transformation, build the desired result from scalars or a sequence of bytes. To modify bytes and recover text, first copy `s.bytes()` into a var, apply changes and match `decode_utf8`. An arbitrary replacement may cut through a multibyte sequence. Decode failures are recoverable.

## Choosing a collection

Start with the operation you need most often. The table describes this implementation, including important costs of preserving independent values.

| Question | Choose | Main cost or constraint |
|---|---|---|
| How do I keep a variable number of ordered, possibly repeated values? | `List<T>` | Removal in the middle shifts later entries. |
| How do I require an exact size? | `[T; N]` | N is fixed and part of the type. |
| How do I represent raw octets? | `Bytes` | Every write must fit 0 through 255. |
| How do I keep two to twelve positional values of different types? | Tuple | Each position is fixed at compile time. |
| How do I name each field of a value? | Struct | All fields are required at construction. |
| How do I store one of several alternatives? | Enum | Every possible tag must be handled. |
| Has this value appeared before? | `Set<K>` | Membership scans the stored elements. |
| What value is associated with this key? | `Map<K,V>` | Lookup scans in insertion order. |
| How do I keep the last edit for undo? | List with push and pop | Empty pop returns None. |
| How do I serve the oldest task first? | List with a head position or a circular queue | Repeated front removals shift many elements. |

For an untyped empty literal, the compiler cannot infer the element type from future pushes. Give the binding a collection type. Use a contextual array annotation when the exact count matters. A list with three elements and an array of length three are different types. A Range can generate indices without constructing a list of every integer.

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

### Copying, slicing and snapshots

```ulg
// slice.ulg
fn main() {
    var whole = [10, 20, 30]
    var part = whole[0..2]
    part[0] = 77
    print(whole[0])
    print(part[0])
    for n in whole {
        if n == 10 {
            whole.clear()
            continue
        }
        print(n)
    }
}
```

**Output**

```output
10
77
20
30
```

The first pair of outputs demonstrates independent storage semantics. The slice captures 10 and 20. Updating its first cell leaves the original first cell equal to 10. In the loop, clearing whole on the first pass makes the original empty. The traversal still owns a snapshot containing 20 and 30, so both are printed. After the loop, `whole.len()` is zero.

There are three useful index contracts. Read with brackets for a required element. Read with get for an optional element. Insert with an index from zero through the length inclusive. On an empty list, inserting at zero succeeds, get at zero returns None and remove at zero traps. Before writing `xs[xs.len() - 1]` confirm the sequence is nonempty. When you want to remove the last element and handle an empty list, pop already expresses that requirement.

### Boundaries and iteration

| Operation on `[10, 20, 30]` | Outcome |
|---|---|
| `xs[0]` | 10 |
| `xs.get(3)` | None |
| `xs[3]` | R004 |
| `xs[0..3]` | Full independent copy |
| `xs[3..3]` | Empty result |
| `xs[2..1]` | R004 for a reversed slice |
| `xs.insert(3, 40)` | Append 40 if the list is mutable |
| `xs.remove(1)` | Return 20, leave 10 and 30 |

The rows assume an unchanged starting list each time. Iterating over a sequence gives elements, not positions. For an index and a value, use `for i in 0..xs.len()` and read `xs[i]`. This captures a range of positions at the start. If you shorten xs in the body, later positions can become invalid. Snapshotting the range does not snapshot the list.

### Sorting and lookup

Sorted accepts List<Int> and returns a new ascending list. Search accepts an Int list and an Int query and gives the first matching position, or −1. Search does not require sorted input. Check for −1 before using its result as a position. For repeated lookups in pre-sorted data, [the binary search case study](#binary-search-case-study) explains a different tradeoff.

## Ordered dictionaries and sets

Use `var counts = Map<String, Int>()` or `var seen = Set<String>()`. The key or set element type must be Int, Bool or String. Both support `len()`, `is_empty()` and mutable `clear()`. Lookup and removal scan linearly. Equality includes insertion order. A new insertion appends, an existing map key keeps its position, and removal followed by reinsertion moves it to the end.

| Collection | Operation | Effect |
|---|---|---|
| `Map<K,V>` | `m.contains_key(k)`, `m.get(k)` | Bool membership or `Option<V>` copy. |
| `Map<K,V>` | `m.insert(k,v)`, `m.remove(k)` | Insert or overwrite with Unit result. Removal returns the old value as `Option<V>`. |
| `Set<K>` | `s.contains(k)`, `s.insert(k)`, `s.remove(k)` | Bool membership, or whether insertion or removal changed the set. |
| Both | `for entry in m`, `for key in s` | Snapshot in insertion order. Map entries are tuples with `entry.0` as key and `entry.1` as value. |

See [word frequency](../examples/word_frequency.ulg) and [first occurrences](../examples/unique_words.ulg).

### Keep stable report order

```ulg
// orders.ulg
fn main() {
    var items = Map<String, Int>()
    items.insert("book", 2)
    items.insert("pen", 1)
    items.insert("pen", 3)
    let removed = items.remove("book")
    items.insert("book", removed.unwrap_or(0))
    for entry in items {
        print(entry.0)
        print(entry.1)
    }
}
```

**Output**

```output
pen
3
book
2
```

The first book insertion creates a slot before pen. Updating the count for pen changes its value without moving its slot. Removing book yields Some(2) and deletes the slot. Inserting book again appends it. The last loop sees pen first even though book was the first key ever inserted.

Map.get and Map.remove return Option. If zero is a meaningful stored value, `m.get(key).unwrap_or(0)` intentionally erases the distinction between absent and present with zero. Use a match if the distinction matters. The same caution applies to an empty String or a false Bool.

Set.insert returns whether the new element changed membership. Use it directly in the condition for first occurrence. Set.remove returns whether an entry was removed. A second removal gives false. Equality includes order in both collections. If your application defines two sets as equal by membership alone, compare their sizes and check each member.

### Keys and performance

Allowed concrete key types are Int, Bool and String. A floating-point key is rejected because NaN makes ordinary equality unsuitable for key identity. Record and list keys are unavailable. Convert only when the conversion preserves the distinctions your application needs. Using a rounded Float to build an integer identifier can collapse distinct inputs.

Lookup, update by key and removal can scan many entries. Counting words with many distinct keys can become quadratic in the number of words. For a small fixed alphabet of integer labels, array positions can avoid those scans. Preserve the externally visible order if the output depends on first occurrence. See [the counting lesson](learn/05-structures.md).

[Back to contents](#contents)

# Part III · Modeling a problem

## Records, variants and generics

- Group two to twelve values in a tuple, for example `let point = (3, 4)`. Its type is `(Int, Int)`. Use `point.0` and `point.1`. Fields can have different types.
- Declare `struct Point { x: Int, y: Int }` and build `var p = Point { y: 2, x: 1 }`. Every field appears once. Initializers run in written order. Use `p.x = 3`. Two differently named records are distinct types even if their fields agree.
- Declare `enum Action { Stop, Move((Int, Int)) }`. A variant has zero or one payload. Pack several values in a tuple. Use `Move((1, 2))`. Destructure the outer tag with `match action { Stop => return, Move(p) => print(p.0) }`. A final `_` can cover remaining tags. Each arm runs one statement or block. Matching is exhaustive. Patterns do not nest and there are no guards.
- Declare `fn id<T>(x: T) -> T { return x }` and `struct Boxed<T> { value: T }`. Use `id<Int>(4)` and `Boxed<String> { value: "ok" }`. Generic functions must be valid for all their type arguments. Copying and equality are available. Do not assume an arbitrary T supports arithmetic. The compiler requires explicit type arguments. User enums are nongeneric.
- Avoid cycles through inline values, including tuples, records, enums, fixed arrays, Option and Result. `struct Tree { children: List<Tree> }` uses a list to break the inline cycle. For graphs and linked data use checked indices into a list. See [inventory](../examples/inventory.ulg), [linked list](../examples/linked_list.ulg) and [graph traversal](../examples/graph.ulg).

### Records containing collections

```ulg
// record.ulg
struct Member {
    name: String,
    marks: List<Int>
}

fn main() {
    let first = Member { name: "Ada", marks: [20] }
    var second = first
    second.marks[0] = 21
    let before_after = (first.marks[0], second.marks[0])
    print(second.name)
    print(before_after.0)
    print(before_after.1)
}
```

**Output**

```output
Ada
20
21
```

The record Member describes a name and a list of marks. `second.marks[0]` reaches a field and then an element under a mutable root. The copy named first keeps its original value, even for this nested update. A tuple is a convenient short report containing the old value at position 0 and the new one at position 1.

Record types are **nominal**. If Teacher also declared name and marks with identical types, a Teacher would still be a different type from Member. Use a shared record for values that should be interchangeable or write a function that constructs the other type field by field. A record literal must supply all fields exactly once. Fields can be supplied in a different order. Duplicate or unknown labels give E211.

A recursive record cannot contain itself directly by value. The compiler would have to allocate another complete instance inside every instance. A collection such as List provides indirection. A construct such as `struct Folder { children: List<Folder> }` therefore has a finite immediate layout. Runtime depth and copy cost still matter. For cyclic graphs, store separate records in a table and connect them with validated integer indices.

## Modeling alternatives

Suppose a sensor sometimes supplies no reading. Zero is a legitimate measurement. A single Int with a special zero value would conflate absence and zero. An enum gives both situations separate constructors.

```ulg
// choice.ulg
enum Reading { Missing, Measured(Int) }

fn describe(r: Reading) -> String {
    match r {
        Missing => return "absent",
        Measured(n) => {
            if n == 0 {
                return "zero"
            }
            if n < 0 {
                return "negative"
            }
            return "positive"
        },
    }
}

fn main() {
    for r in [Missing, Measured(0), Measured(7)] {
        print(describe(r))
    }
}
```

**Output**

```output
absent
zero
positive
```

Construct a payload-free value with its bare tag. Construct a payload tag by providing one expression between parentheses. The argument must have the declared payload type. A match evaluates its subject once and executes a single arm. The name n is valid only inside the Measured arm. No downcast or unchecked extraction is required.

### Exhaustiveness

A useful rule for evolving protocols is to name every variant when adding a new variant should trigger a review. If you extend Reading with Fault(String), this function will stop checking until the new case is handled. A final wildcard is useful when all remaining cases should share behavior. It also means the compiler can no longer remind you to consider a new case individually.

The wildcard has to follow the specific cases. A duplicate variant, a tag from a different enum, a missing payload binding or a case following full coverage is invalid. Commas separate the arms. A block lets an arm perform several steps before returning. A match cannot be assigned directly. Use a helper like describe for a computed result.

### Decide between Option, Result and your own enum

| Meaning | Useful type | Example |
|---|---|---|
| A value may be absent for an ordinary reason | `Option<Int>` | No next node in a chain |
| An operation can fail with an explanation | `Result<Int,String>` | A token cannot be parsed |
| Several domain states need separate handling | `enum Job { Queued, Running(Int), Failed(String) }` | State of a job |
| Input can end or fail or provide a value | `Result<Option<Int>,String>` | Reading the next integer line |

Choose the type that tells callers what they must distinguish. If missing means the file did not exist and a permission failure needs a different response, a single None is insufficient.

## Generic programs

```ulg
// generic.ulg
struct Entry<K, V> {
    key: K,
    value: V
}

fn key_of<K, V>(entry: Entry<K, V>) -> K {
    return entry.key
}

fn main() {
    let a = Entry<String, Int> { key: "Ada", value: 7 }
    let b = Entry<Bool, String> { key: false, value: "off" }
    print(key_of<String, Int>(a))
    print(key_of<Bool, String>(b))
}
```

**Output**

```output
Ada
false
```

A type parameter stands for a type chosen at the use site. In the first call K is String and V is Int. In the second call K is Bool and V is String. The return type follows K. Both invocations have a statically known result, and the compiler rejects a call whose arguments disagree with the concrete Entry.

### Rules for reusable code

1. Declare parameters on the function or record that uses them. Choose distinct parameter names and pass the declared number of arguments in order.
2. Supply explicit type arguments at a generic function call and record construction. The compiler does not infer them from the value alone.
3. Write the body so it works for every permitted type. You can store, copy, return and compare generic values for equality. You cannot assume every type has a length, can be printed or supports arithmetic.
4. In another generic declaration, pass a bare parameter or a type that is already concrete to a user generic. Avoid recursively growing specializations such as a function calling itself at progressively deeper list types.
5. Map and Set keys need supported concrete types. The K in the Entry example is a field type in a user record. Its name does not confer key constraints.

When two versions differ only by the shape of the container, a small generic helper can reduce repetition. When they perform fundamentally different operations, separate functions may be clearer. There are no user-defined trait bounds, method dispatch tables, function overloading or macros in this version.

## Absence, errors and traps

| Form | How to use it |
|---|---|
| `Option<T>` | `let n: Option<Int> = None` or `let n = Some(3)`. Use `n.is_some()`, `n.is_none()` or `n.unwrap_or(0)`. The fallback is always evaluated. |
| `Result<T,E>` | `let r: Result<Int,String> = Ok(4)` or `Err("missing")` in the same context. Supply an expected type for the other variant. Direct Result locals must use let. |
| `match r { Ok(v) => print(v), Err(e) => print(e) }` | The subject runs once. The payload binding is an immutable copy scoped to one arm. Use analogous Some and None arms for Option. |
| `let v = parse_int(text)?` | Inside a Result function, unpack Ok or return Err immediately. The error type must agree. In an Option function, `?` unwraps Some or returns None. |
| `assert(condition)` | Unit on true. False stops the program with R007 in every profile. |

A direct Result cannot be discarded. Read the binding on every possible path before leaving scope. An optional loop body, a short-circuited operand or a later read following a possible early return may be insufficient. The analysis tracks direct values, with limits for aggregates and generic parameters. A runtime trap stops execution after flushing previous output. It cannot be caught with `?`. See [checked division](../examples/divide.ulg) and the [error catalogue](errors.md).

### Understand early return

```ulg
// parse.ulg
fn divide(text: String) -> Result<Int, String> {
    let denominator = parse_int(text)?
    if denominator == 0 {
        return Err("zero denominator")
    }
    return Ok(60 / denominator)
}

fn main() {
    for text in ["5", "x", "0"] {
        match divide(text) {
            Ok(n) => print(n),
            Err(reason) => print(reason),
        }
    }
}
```

**Output**

```output
12
invalid Int
zero denominator
```

| Text | Parser result | Action inside divide | Output |
|---|---|---|---|
| `"5"` | Ok(5) | Compute 60 / 5 and return Ok | 12 |
| `"x"` | Err with invalid Int | Propagate the same Err immediately | invalid Int |
| `"0"` | Ok(0) | Explicitly reject the denominator | zero denominator |

The question mark belongs to the parse expression. On success it yields the payload to the initializer. On failure it returns from divide, skipping every remaining instruction in that call. The caller in main matches the error and continues to the next text. The question mark does not exit main in this program.

For a function returning Option, applying `?` to None returns None from the function. For a function returning Result, the propagated Err must have the same error type as the function result. The success types can differ. A function returning `Result<Bool,String>` can therefore propagate a failure from `parse_int`. To change an error type or add context, use a match and return the desired Err yourself.

### What must be used

A call returning Result cannot be left as an unused standalone call. A local storing a direct Result must be immutable, and the checker expects a read on every possible exit path. A read that occurs only inside a loop that might never execute is insufficient. A read after a potential early return from another question mark may also be insufficient. Handle results close to their source.

The rule is conservative. It checks direct bindings. It cannot prove what a program does with a payload placed inside an aggregate or an abstract type parameter. A read counts as use even if the program's error policy is poor. Decide explicitly whether the caller should retry, show a message, return the error or recover with a default.

### Trap or recover?

A trap stops the current program. It cannot be matched or propagated. Guard arithmetic that can fail for ordinary user input. For example, check zero divisors, the signed minimum divided by −1, shifts outside the width and any positional index supplied by a user. Use get instead of a mandatory index for optional lookup. Use to_u8 instead of u8 when a range failure is expected. Assert is useful for invariants and tests. It is usually a poor way to report a routine input mistake.

[Back to contents](#contents)

# Part IV · Input, output and algorithms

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

### A small input form

Save this listing as input.ulg. Supply exactly three lines containing hello, true and 42 in that order, then end input. On Linux use `printf 'hello\ntrue\n42\n' | ulang interpret input.ulg`. In PowerShell use `@('hello','true','42') | ulang interpret input.ulg`.

```ulg
// input.ulg
fn read_form() -> Result<Bool, String> {
    print(read_line()?.unwrap_or("anonymous"))
    print(read_bool()?.unwrap_or(false))
    print(read_int()?.unwrap_or(0))
    return Ok(read_line()?.is_none())
}

fn main() {
    match read_form() {
        Ok(done) => print(done),
        Err(message) => print(message),
    }
}
```

**Output**

```output
hello
true
42
true
```

The first three reads take text, a Bool and an Int. Each question mark handles failures at the outer Result level. The inner Option is empty only for EOF. The default anonymous applies when no first line was received. A blank first line is a present empty String, so the first print would produce an empty line.

The fourth read checks for EOF. If entering values interactively, the program waits for input until you end the stream. On Linux press Ctrl+D at the start of a new line. In a Windows console try Ctrl+Z then Enter. If your terminal handles these keys differently, use the pipe examples. A fourth nonempty line gives false. A fourth blank line also gives false.

### Input edge cases

| Bytes or text on input | read_line | Typed read |
|---|---|---|
| No bytes left | Ok(None) | Ok(None) |
| LF alone | Present empty String | Invalid Int or invalid Bool |
| Spaces, then 42, then CRLF | Preserves the leading spaces and removes CRLF | read_int accepts 42 |
| Last line without LF | Returns that final line | Parses the last line |
| `TRUE` | Preserves uppercase | read_bool rejects uppercase |
| Invalid UTF-8 | Err with invalid UTF-8 | Error before typed parsing |

Each read consumes a line. If a typed read fails on a malformed line, a loop can handle the error and decide to read another. A persistent operating-system read failure may continue to fail. Avoid an unconditional retry loop that cannot make progress. Lines are buffered completely, so treat input size as a resource consideration.

### Print and process streams

Print accepts one printable value. To display a list, iterate and print one element at a time. To describe an error with a text prefix, concatenate two Strings or print separate fields. There is no implicit integer-to-String concatenation. A String containing an LF will cause an additional line break before print appends its own LF. A handled library error printed by the user's code goes to stdout. Compiler diagnostics and traps go to stderr. Pending program output is flushed before a trap is reported.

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

### Read and verify a saved note

**File effect.** Run in an empty scratch directory. This program creates or replaces `handbook-note.txt` in its current working directory. If you already have a file with this name, choose another directory first.

```ulg
// file.ulg
fn save(path: String) -> Result<Int, String> {
    let saved = write_text(path, "π\n")?
    print(saved)
    let text = read_text(path)?
    return Ok(text.byte_len())
}

fn main() {
    match save("handbook-note.txt") {
        Ok(n) => print(n),
        Err(reason) => print(reason),
    }
}
```

**Output**

```output
true
3
```

The written text is π followed by LF. The two UTF-8 bytes for π and one LF account for the 3. The first question mark ensures that readback is attempted only after a successful save. If the subsequent read fails, the write may still have completed. The two operations have separate outcomes.

### File behavior at a glance

| Situation | What to expect |
|---|---|
| Absent file with writable parent | Create a sibling and publish a new complete file |
| Existing writable regular file | Replace the named directory entry after writing and syncing |
| Missing parent | Return Err. No parent directories are created. |
| Empty contents | A successfully replaced file has length zero. |
| Embedded NUL in the text | Preserved as a data byte |
| NUL in a path | Invalid path, controlled failure |
| Final symbolic link or special file | Refuse the write, including a dangling link |
| Hard-linked destination | Other names continue to refer to the previous contents |
| Competing saves | Last successful rename determines the named contents. There is no merge. |
| Failure before publication | Previous contents remain intact. Cleanup of staging files is attempted. |

The replacement uses an exclusive temporary file beside the destination, complete writes, flush, file synchronization, close and rename. The result does not promise durable directory updates after sudden power loss. New files normally begin with private permissions on Unix. Ordinary permission bits from an existing file are preserved where supported. Ownership, ACLs, timestamps, alternate streams and file identity can change. See [the full integrity limits](limitations.md#file-integrity-and-native-names).

### Paths, environment and security

A relative path starts from the process's working directory. Starting a program using an absolute executable path does not switch to the directory containing the executable. Quote arguments with spaces. For `ulang run read.ulg -- "my note.txt"` the program receives one path. A standalone program receives that argument directly.

An absolute child path can replace the base passed to path_join. Parent components and parent-directory symlinks can also change which entry is reached. Joining paths does not validate untrusted input. Module resolution enforces project containment for source imports. It does not restrict arbitrary file operations performed by a program at runtime.

Environment variables are host data. `env` returns None when a variable is absent or unrepresentable, and for an empty name or a name containing NUL or an equals sign. A present variable can have an empty String value. Avoid printing sensitive variables in logs. Never assume command-line data is secret. Hosts can expose it to process inspection.

### Time and repeatability

`unix_time()` is an epoch clock with second resolution. It can change when the system time is adjusted. Measure performance with an external monotonic timer. `random(0)` returns 1442695040888963407. Calling it again with zero produces the same number. To advance a deterministic sequence, update a mutable seed with `seed = random(seed)`. Do not use it for credentials, secret tokens or security decisions.

## Bit fields and masks

```ulg
// flags.ulg
const READ = 1u8
const WRITE = 2u8

fn main() {
    var flags = bit_or(READ, WRITE)
    print(bit_and(flags, WRITE) != 0u8)
    flags = bit_and(flags, bit_not(WRITE))
    print(bit_and(flags, WRITE) != 0u8)
    print(shl(flags, 3))
}
```

**Output**

```output
true
false
8
```

READ selects the least-significant bit. WRITE selects the next bit. Combining them with bit_or yields 3. Testing WRITE isolates the second bit and compares it with zero of the same type. To clear WRITE, invert its mask within the u8 width and combine with bit_and. The result is 1. Shifting left three places yields 8.

For a protocol use explicit widths at the boundary. Keep the shift count as Int. A count of 8 for u8 is invalid even when the value being shifted is zero. To test whether all bits of a composite mask are present, compare `bit_and(value, mask) == mask`. To test whether any bit is present, compare with zero using the right width. A zero mask satisfies the first test and fails the second.

## Binary search case study

The library search finds the first matching element in any Int list. Suppose the list is already sorted and we want to locate the first of several equal elements with fewer comparisons. Define the contract before implementing it. Inputs are sorted in ascending order. The return value is the first zero-based index of the target, or −1 on absence.

```ulg
// algorithm.ulg
fn lower_match(values: List<Int>, wanted: Int) -> Int {
    var low = 0
    var high = values.len()
    while low < high {
        let mid = low + (high - low) / 2
        if values[mid] < wanted {
            low = mid + 1
        } else {
            high = mid
        }
    }
    if low < values.len() && values[low] == wanted {
        return low
    }
    return -1
}

fn main() {
    print(lower_match([2, 4, 4, 9], 4))
    print(lower_match([2, 4, 4, 9], 7))
    print(lower_match([], 3))
}
```

**Output**

```output
1
-1
-1
```

### Why this loop stops

Treat low as the beginning of the unexamined interval and high as its exclusive end. Every value before low is less than the target. Every value from high onward is greater than or equal to the target. Initially both known regions are empty. When the middle value is smaller than the target, that position and everything before it can be discarded. Otherwise move high down to mid. The width of the unexamined interval decreases on either path.

| low | high | mid | value | Action for target 4 |
|---:|---:|---:|---:|---|
| 0 | 4 | 2 | 4 | Set high to 2. A previous 4 may exist. |
| 0 | 2 | 1 | 4 | Set high to 1. |
| 0 | 1 | 0 | 2 | Set low to 1. |

Now low equals high. The final guarded comparison verifies membership. A target larger than every element would leave low equal to the length. Short-circuit evaluation prevents indexing that position. The same guard protects the empty case.

The algorithm takes logarithmically many element comparisons. That fact alone does not establish the total runtime of this program. Passing a large collection by value, evaluating index expressions and checking data depth can add costs. Compare native and interpreted execution on realistic sizes before making a performance claim.

[Back to contents](#contents)

## Trees and search structures

A hierarchy answers “what belongs under this item?” A search tree answers “which branch could still contain my key?” Both have roots and children, but the operations you need determine the rules you must maintain. This chapter compares six representations built from ordinary ULang types. [Lessons 33–38](learn/08-trees.md) contain the full programs, diagrams and exercises.

### Pick a tree by operation

| Your task | Representation and rule | Working example |
|---|---|---|
| Walk a folder hierarchy | Each record owns a list of children in display order. | [General tree](../examples/learn/33_tree.ulg) |
| Keep two distinct child positions | Two `Option<Int>` fields identify rows. Only a missing link uses `None`. | [Binary tree](../examples/learn/34_binary_tree.ulg) |
| Look up a number by comparing keys | Left descendants are smaller, right descendants larger. Ignore duplicate keys. | [Binary search tree](../examples/learn/35_search_tree.ulg) |
| Repeatedly remove the least value | Pack levels into a list. A parent is no greater than its children. Keep duplicates. | [Min-heap](../examples/learn/36_min_heap.ulg) |
| Share the beginning of several words | Each outgoing map key is one Unicode scalar. Mark terminal nodes independently of their children. | [Trie](../examples/learn/37_trie.ulg) |
| Keep search paths short during insertion | Preserve search order and keep the heights of siblings within one level of each other. | [AVL tree](../examples/learn/38_avl.ulg) |

### Decide who owns each node

In a folder tree you can put `children: List<Folder>` directly in the record. The list gives the recursive type a finite layout. A field of type `Folder` inside `Folder` would need space for another entire folder indefinitely. Wrapping that inline field in `Option` still requires a finite payload layout.

Value semantics matter when the same item appears in several places. Put the same child value into two folders and you have two independent copies. If a change to one item must be visible from every incoming link, put each record in a single table and refer to it by index. Keep that table in a `var` binding. A function that takes a table by value must return any updated version that its caller needs. The caller must retain that return value.

With an indexed tree, a row number identifies a position, independently of the key stored there. In lesson 35 the key −1 is legal because the missing-child marker −1 is used only in the link fields. Never apply a sentinel directly to an index. For new designs, optional links let the type distinguish missing and present children. Recognize these three cases when loading an indexed tree.

| Link | Meaning | Suggested action |
|---|---|---|
| `None` | No child on this side | End that branch. |
| `Some(i)` with `nodes.get(i)` present | Candidate child | Check ownership and cycles before recursion. |
| `Some(i)` with `nodes.get(i)` absent | Corrupt link | Report the parent row and offending index. |

Bounds checks alone cannot establish that a table describes a tree. For a nonempty rooted tree, check that the root has no parent, every other row has exactly one incoming link and every row is reachable from the root. Count duplicate links separately. During validation, keep a visited set so an accidental cycle cannot make the check recurse forever. An empty tree needs an explicit empty-root convention. Appending preserves existing row numbers. Removing or sorting rows can change their meaning even if every index remains in bounds.

### Choose when to visit a node

Take the binary tree in lesson 34. Its root is 4, with children 2 and 6. Node 6 has a left child 5.

| Walk | Rule | Order | Typical use |
|---|---|---|---|
| Preorder | Node, left, right | 4, 2, 6, 5 | Display parents before contents |
| Inorder | Left, node, right | 2, 4, 5, 6 | Read keys in ascending order if the search invariant holds |
| Postorder | Left, right, node | 2, 5, 6, 4 | Combine child totals before computing the parent total |
| Level order | Queue the root and then each visited node's children | 4, 2, 6, 5 | Display one level at a time |

The examples implement preorder on a general tree and inorder on a binary tree. To adapt the latter for postorder, append the current key only after both child calls have returned. To use level order on indexed nodes, start a queue with the root index. Skip `None` links and append each existing child, left before right. Lesson 40 shows how the same queue works when nodes can have multiple parents.

### Balancing, priorities and word boundaries

A binary search tree with n keys may take n comparisons to find the final key in an ascending insertion sequence. The AVL example stores heights and repairs the first changes in balance while recursive calls return. A right rotation promotes the left child. Its right subtree becomes the old root's left subtree. Those keys still fall between the two roots, which explains why the inorder sequence stays sorted. Recompute the demoted node's height before the promoted node's height. Run `ulang test examples/learn/38_avl.ulg` to check both single rotations and both double rotations.

A heap answers a different question. You know the minimum is at index 0, but you cannot eliminate an entire side when searching for an arbitrary key. A heap works well when “take the next smallest item” is the main operation. A trie follows a path of symbols instead of comparing whole keys. In a dictionary containing tea and ten, a lookup for te can reach a node and still report false. To support prefix search, distinguish reaching the prefix node from finding a word marker there. Collect the marked descendants for completions.

### Limits of these examples

Count key comparisons separately from data movement. An AVL insertion follows a logarithmic path, yet returning nested values can copy subtrees. The instructional AVL program implements insertion and traversal only. Its list wrappers for optional children must contain zero or one root. A trie lookup follows one edge per scalar, but each map lookup can scan its entries. The heap uses a separate output list. Do not assume these implementations have the allocation behavior of a mutable pointer-based library.

ULang counts `main` toward the limit of 64 active calls. The separate runtime nesting limit counts aggregate layers, including list wrappers, down to leaves. For a tall or externally supplied hierarchy, a table with an explicit work stack avoids one call per level. [Limits and portability](limitations.md) describes the remaining memory and input constraints.

[Back to contents](#contents)

## Graphs and paths

Start by writing down the meaning of a vertex, the direction of an edge and the quantity you want to minimize. For a prerequisite graph, an edge points from a prerequisite to a task. For a road network, a one-way street and a two-way street require different rows. For a cable network, you might care about the whole construction budget, regardless of the distance from any particular site. [Lessons 39–44](learn/09-graphs.md) work through these decisions.

### Pick a graph algorithm

| Question | Required input | Result and example |
|---|---|---|
| Which sites can reach each other over two-way links? | Symmetric adjacency lists | [DFS](../examples/learn/39_components.ulg) returns component sizes in discovery order. |
| How many steps from a start? | Directed or undirected edges of equal cost | [BFS](../examples/learn/40_bfs.ulg) returns hop counts, with −1 for unreachable vertices. |
| What order respects every dependency? | Directed prerequisite edges | [Kahn's algorithm](../examples/learn/41_dag.ulg) returns a topological order or reports a cycle. |
| Can every conflicting pair be placed in opposite groups? | Undirected edges | [Two-coloring](../examples/learn/42_bipartite.ulg) returns a Bool across all components. |
| What is the cheapest route from a given source? | Directed adjacency lists of nonnegative weighted edges | [Dijkstra](../examples/learn/43_dijkstra.ulg) returns minimum costs from that source. |
| How cheaply can I connect all the sites together? | Connected, undirected network | [Prim](../examples/learn/44_spanning_tree.ulg) returns a parent per vertex and the total cost. |

A connected component of an undirected graph is a maximal group of mutually reachable vertices. Running the component example on one-way edges does not compute strongly connected components. Likewise, an existing visited mark can mean two paths meet. It is not by itself evidence of a directed cycle. The scheduling example checks whether every vertex can be processed after its prerequisites.

### Reading an adjacency list or a matrix

Imagine roads between three towns. The road from 0 to 1 costs 2, from 1 to 2 costs 2, and from 0 to 2 costs 3. All are two-way.

```text
Weighted neighbors                Matrix
0   [(1, 2), (2, 3)]                  0  1  2
1   [(0, 2), (2, 2)]              0   0  2  3
2   [(0, 3), (1, 2)]              1   2  0  2
                                  2   3  2  0
```

A weighted row is a `List<(Int, Int)>`. The first tuple field is the destination and the second is its weight. A list stores only the outgoing edges that exist. A matrix reserves one slot per ordered pair, including absent edges. The matrix example uses −1 for absence. A free road therefore has a distinct representation, 0. A matrix cell can hold only one cost. With parallel roads, keep the cheapest one if you only care about cost, or use a list if individual edge identities matter.

For imported data, give external names stable numeric IDs and keep a separate reverse lookup. Check that every neighbor is in range, including neighbors in disconnected rows. For an undirected list, check reverse entries and their weights. For a matrix, validate **all** row lengths before touching `matrix[j][i]`. Then check symmetry. Decide whether duplicates, self-loops and zero weights make sense for the problem. Lessons 39 and 42 assume valid symmetric input. Lessons 40, 41 and 43 check vertex ranges. Lesson 44 validates its matrix shape and cost encoding before selecting edges.

### Shortest routes or cheapest network

Consider the three towns above. From 0 the shortest routes are the direct roads to 1 and 2. The distance list is 0, 2, 3. If you build those two roads, their combined cost is 5. A minimum spanning tree instead buys 0–1 and 1–2 for a total of 4. That decision raises the cost of traveling from 0 to 2 to 4. No algorithm failed. The two questions have different answers.

You can reproduce the difference by changing only the input data in copies of the last two lessons.

1. In the Dijkstra example replace the initializer for `edges` with `[[(1, 2), (2, 3)], [(0, 2), (2, 2)], [(0, 3), (1, 2)]]`. Keep the start at 0. Expect 0, 2 and 3.
2. In the spanning tree example pass `[[0, 2, 3], [2, 0, 2], [3, 2, 0]]` to the first `show` in `main`. Expect 4, followed by the unchanged disconnected example.
3. Compare the updates. Dijkstra adds the distance accumulated so far to the edge cost. Prim compares just the cost of crossing from the current tree to an unused vertex.

A zero-cost edge is valid in both examples. Dijkstra requires nonnegative weights. Prim's algorithm in general can handle negative weights, but this particular encoding reserves −1 and rejects all smaller off-diagonal entries. Both programs check additions against the maximum Int. The shortest-path program rejects any attempted overflowing relaxation to an unfinished vertex, even if a different route might later be cheaper.

### Recover a path and check an answer

To turn the distance example into a route finder, keep a predecessor list initialized to −1. On each strict improvement of vertex v by way of u, assign `parent[v] = u`. After the search, reject an invalid destination and distinguish an unreachable destination from the start itself. Walk backward until the start and reverse the collected IDs. In lesson 43 the walk from 3 is 3, 1, 2, 0. Reading it forward gives 0 → 2 → 1 → 3, with cost 1 + 2 + 1. For externally supplied predecessor tables, stop on any invalid link or after at most the number of vertices.

Use the following checks when adapting the code.

- **Distances.** The source has distance 0. Every reachable vertex other than the source needs a path realizing its distance. No allowed edge from a reachable vertex can improve the reported answer.
- **Dependency order.** Every vertex appears once. For every edge u → v, the position of u in the order is smaller than the position of v. Tied tasks may have more than one valid order.
- **Coloring.** Every edge joins different colors, even in components disconnected from vertex 0. A self-loop makes that impossible.
- **Spanning tree.** For n vertices there must be n − 1 edges, all connected and acyclic. Sum the chosen weights once each. These checks prove you have a tree of the stated cost. To check minimality on a small fixture, compare all possible spanning trees or use a second algorithm.

### Work and storage

Let V count vertices and E count stored adjacency entries. An undirected edge normally contributes two entries. The BFS, two-color and topological examples scan at most a constant number of passes over V + E entries. The component walk also checks a Set whose membership operations are linear in this implementation. The Dijkstra example scans up to V candidates on each of V rounds, plus the outgoing edges. The Prim example stores and scans a V by V matrix. These counts describe algorithm steps before ULang value copies and runtime checks. For much larger inputs, measure memory use, list copying and lookup costs with representative data.

[Back to contents](#contents)

# Part V · Build and maintain a project

## Modules and packages

Use a standalone .ulg file for a single program and sibling imports. Use a project directory with ULang.toml when you want an explicit entry file, a package name or vendored dependencies. Keep the Rust compiler's Cargo.toml separate from a ULang program's ULang.toml.

### From a single file to a package

1. Run `ulang new ledger` in a working directory where ledger does not exist. Open the new ULang.toml and src/main.ulg.
2. Run `ulang check ledger`, `ulang test ledger` and `ulang run ledger`. The starter contains one test and one main function.
3. Move a reusable calculation into a sibling source file. Prefix the declaration with pub. Add an import at the top of the entry file. Refer to the exported function with its module qualifier.
4. Test the calculation through the entry module. Keep arguments and printing in main so tests can exercise the calculation with fixed values.
5. Build the project directory with `ulang build ledger -o ledger-tool --release`. The output path is relative to the directory in which you issued the command.

The [basket workshop](tutorial.md#build-a-shopping-list-calculator) shows each complete source listing for this process. The [word count application](../examples/word%20count/src/main.ulg) is an existing runnable project.

### Manifest anatomy

The following example describes a package named ledger and a vendored package reachable as math. It illustrates the manifest layout. The dependency directory must exist and contain its own ULang.toml. Omit the entire dependencies table if you do not use a dependency.

```toml
[package]
name = "ledger"
entry = "src/main.ulg"

[dependencies]
math = "vendor/math"
```

```text
ledger/
    ULang.toml
    src/
        main.ulg
        prices.ulg
    vendor/
        math/
            ULang.toml
            src/
                lib.ulg
```

Set the entry of the vendored package to `"src/lib.ulg"` in its own manifest. A library entry provides declarations and must not declare another executable main. In the application use `import prices` for the sibling and `import math` for the dependency. Give each import its own line before other declarations. A sibling file called math.ulg would make the dependency name ambiguous.

The manifest reader supports a restricted TOML subset. Use one package table with quoted name and entry fields. Use simple double-quoted relative paths and one identifier per dependency. A line starting with a hash is a manifest comment. Ordinary ULang comments start with two slashes. The package loader does not download dependencies, execute package scripts or create a registry lockfile. Version vendor sources alongside the application.

### Visibility and names

Declarations are private to a module unless marked pub. Use `prices.total(...)` for an exported function, and a qualified type or constant for other exports. Imports are local to their declaring module. Importing a module does not automatically import its dependencies into the caller. Two different modules can use the same private name without a collision.

An import occupies its name in the current module. Do not redeclare it as a variable, parameter or declaration. Record field labels remain local to their record. The name main is reserved for the executable entry among top-level declarations. Constants must be declared before use and cannot be shadowed while active.

The loader rejects cycles, missing project files, duplicate exports, invalid paths and attempts to leave a declared project root via traversal or symlinks. Passing a standalone source file enables sibling imports only. If a dependency works with `ulang check ledger` but fails with `ulang check ledger/src/main.ulg`, use the project form. See [source units](m5.md#source-units).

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

### Know which command runs user code

| Command | Executes user code? | Writes files? | Needs rustc at invocation? |
|---|---|---|---|
| check | No | No program output file | No |
| interpret | Yes | As requested by the program | No |
| build | No | Native file and optional Rust source | Yes |
| run | Yes | Temporary binary, optional export and program effects | Yes |
| new | No | New directory and starter files | No |
| fmt | No | Updates one file unless using --check | No |
| test | Yes | As requested by test functions | No |

The table assumes you already have the compiler executable. Checking performs static analysis, including required constant evaluation. It never starts main. Test runs selected test functions through the interpreter and does not automatically run the application entry. Run always attempts a fresh native build. If compilation fails, there is no interpreter fallback.

### Build output and distribution

Choose an existing, writable output directory. Separate source files, project inputs, Rust export and executable. A successful build can replace an existing writable destination. Windows appends .exe to extensionless executable outputs. A currently running Windows program may block replacement. An old binary can still exist after a failed build. Check the process exit status before launching any output.

The optional Rust export and binary have separate publication steps. A failed final binary rename can leave an already published export. Generated Rust is for inspection. Its identifiers, structure and runtime interface can change between commits. It can include source paths. Inspect both generated files and binaries before sharing them.

Build on the intended target OS with a compatible toolchain. The generated executable does not need Cargo or ULang to run. It may depend on host system libraries. No portable object layout, cross-compilation, static link or reproducible-byte guarantee is implied. Retest the executable on its destination host. Keep the source revision, compiler version, OS and flags with your build notes.

### Formatting

Use `ulang fmt file.ulg --check` to report whether a file would change. Run `ulang fmt file.ulg` to normalize indentation and trailing horizontal whitespace. Formatting acts on one file. It preserves the recognized tokens, comments and existing line endings. It does not reorganize imports or rewrite expressions. A source symlink is resolved before the formatter replaces its target. A read-only target can be checked without granting write permission.

A successful formatting pass does not imply that names, function arguments and return types are valid. Check the program afterward. To test formatting stability, run fmt a second time with --check and expect a silent success.

## Testing and debugging

Use small test functions with names beginning `test_` in the entry module. Each must take no parameters and return Unit. The runner executes them in declaration order. With no tests, the test command reports a failure. Use one assertion for each observable invariant and start with the smallest input that distinguishes success from failure.

The [delivery example](../examples/learn/32_tests.ulg) contains tests for a threshold of 1,000 cents. Run `ulang test examples/learn/32_tests.ulg`. You should see `ok test_regular` and `ok test_boundary`. Running the file normally uses main and prints 150. A test suite can pass without ever calling main.

### A practical test matrix

| Feature | Ordinary case | Boundary or failure |
|---|---|---|
| Calculation | Known answer such as 12 | Zero divisor, signed minimum, positive overflow |
| Text | ASCII word | Empty, combining marks, NUL, invalid UTF-8 bytes |
| Collection | Several distinct values | Empty, duplicate, negative position and position at length |
| Value semantics | Read an unchanged copy | Mutate a nested element in the copy |
| Conditional | Values on either side | Exact threshold |
| File output | New temporary file | Existing contents, invalid path, unwritable target |
| Project | Public sibling function | Missing export, cycle or incorrect entry |
| Command line | Single ordinary argument | Empty list and a quoted path containing spaces |

A test that recomputes the result with the same algorithm can reproduce the same bug. Prefer a hand-derived answer or an independent model. Use synthetic data and a disposable directory for file tests. A ULang test is ordinary code with the current user's privileges.

### Compare engines while debugging

First run check. Next use interpret with a small, fixed input. Then build an ordinary executable and an optimized one with distinct output paths. Run both from the same directory using identical stdin, arguments and environment. Compare stdout, stderr, exit status and file effects. Recreate any initial files between runs. A command that writes a result can change the input to the next command.

When outputs disagree, reduce the source while preserving the discrepancy. Record the exact command and input that reproduces it. Keep both the expected answer and your reasoning for it. See [contributing](../CONTRIBUTING.md) and the [compiler verification guide](testing.md).

## Diagnostic workflow

1. Read the first error. For source diagnostics the location uses a one-based line and Unicode scalar column. A tab counts as one column. The end of a span is exclusive.
2. Check which file was named. An imported module can fail before main is checked. A related location may identify the earlier declaration involved in a conflict.
3. Find the error identifier in the [catalogue](errors.md). Look one line before the reported location if a closing delimiter or operand may be missing.
4. Make the smallest correction and rerun check. The compiler reports the first source problem. Solving it can expose another.
5. For a runtime trap, reduce the actual input and check the operation that triggered it. Changing optimization level should not change the language's integer checks.

### Common symptoms

| Symptom | First thing to inspect |
|---|---|
| E104 unknown name | Spelling, capitalization, scope and declaration order |
| E107 invalid assignment | The var root and the shape of the destination |
| E202 mixed operands | Numeric suffixes and explicit conversion |
| E208 wrong number of arguments | Function signature or method receiver |
| E210 missing return | Every branch and the zero-iteration loop path |
| E213 missing collection context | An empty literal or incorrect fixed length |
| E215 invalid match | Tag ownership, payload and complete case coverage |
| E217 unhandled Result | A direct call or a binding skipped on one exit path |
| E220 or E221 project problem | Project entry, import graph, paths and public visibility |
| ARG001 | An unrepresentable program argument supplied by the host |

### Runtime trap desk

| Code | Meaning | Design response |
|---|---|---|
| R001 | Integer overflow | Check the bound or choose a wider operation before arithmetic. |
| R002 | Zero divisor | Guard integer division and remainder. |
| R003 | Call depth | Use a loop or explicit work stack. |
| R004 | Invalid index or slice | Check both endpoints or use get. |
| R005 | Invalid byte value | Check the Int is between 0 and 255. |
| R006 | Excessive data nesting | Flatten deep structures into indexed tables. |
| R007 | Failed assertion | Review the asserted invariant and its input. |
| R008 | Invalid numeric cast | Use a fallible conversion and handle Err. |
| R009 | Invalid shift count | Require a nonnegative count below the operand width. |

### JSON diagnostics and process status

Use `ulang check invalid.ulg --json` for integration with an editor or build script. Successful checking is silent. On a source error read the JSON object from stderr. Use code for classification and message for the explanation. File, line, column, end_line and end_column describe the primary range. Related holds secondary ranges and messages. Diagnostic contains the rendered report. The actual keys are lowercase, including `related` and `diagnostic`. Read by field name and tolerate additional fields.

Use `echo "$?"` immediately after a command in a POSIX shell or `$LASTEXITCODE` in PowerShell. Status 0 means normal completion, including recoverable errors that were handled. Status 1 covers source or project failures and unsuccessful checks. Status 2 covers command-line usage and ARG001. A trap gives 3. Detected host, compiler or output failure gives 4. External termination or memory exhaustion can prevent a normal diagnostic or status.

## Practical limits

| Resource | Current bound or policy |
|---|---|
| One source file | 128 KiB UTF-8 and 8,192 tokens including newlines and EOF |
| Project | 128 modules, 32 active import levels, 65,536 tokens total |
| Nested blocks | 32 including the function body |
| Expression parsing | 96 active Pratt calls |
| Type expressions | 24 levels and 512 nodes including arguments |
| Tuple fields | 2 through 12 |
| Record and enum layout paths | 32 levels and a cache of at most 4,096 instantiated layouts |
| Runtime data | 96 levels including leaves |
| Active calls | 64 including main |
| Compile-time String | 4,096 UTF-8 bytes |
| Worker stack | Each engine requests 32 MiB |

These are implementation bounds. They do not set a memory quota for a program or guarantee that all combinations fitting the limits will be fast. Large lists, repeated copying, deep cleanup, whole-file reads and unbounded input can exhaust resources. There is no automatic timeout on ordinary execution.

ULang currently targets ordinary user-space applications. It does not expose raw pointers, C FFI, threads, async tasks, arbitrary process control, a package registry, macros or a stable binary interface. See [limitations](limitations.md) for the detailed exclusions, [compatibility](compatibility.md) for migration expectations and [status](../STATUS.md) for observed test coverage.

[Back to contents](#contents)

# Appendices

## Operation index

Use Ctrl+F with the spelling in the first column. A name can have more than one receiver type. The linked sections give the calling form, result and boundary behavior. Constructor names such as Some and Ok are included alongside functions and methods. The [precedence chart](#precedence-chart) covers symbolic operators.

| Name | Reference |
|---|---|
| `--check` | [Projects and commands](#projects-and-commands) |
| `--emit-rust` | [Projects and commands](#projects-and-commands) |
| `--help` | [Projects and commands](#projects-and-commands) |
| `--json` | [Projects and commands](#projects-and-commands) |
| `--release` | [Projects and commands](#projects-and-commands) |
| `--version` | [Projects and commands](#projects-and-commands) |
| `abs` | [Expressions and numbers](#expressions-and-numbers) |
| `args` | [Files, environment and process data](#files-environment-and-process-data) |
| `assert` | [Absence, errors and traps](#absence-errors-and-traps) |
| `bit_and` | [Expressions and numbers](#expressions-and-numbers) |
| `bit_not` | [Expressions and numbers](#expressions-and-numbers) |
| `bit_or` | [Expressions and numbers](#expressions-and-numbers) |
| `bit_xor` | [Expressions and numbers](#expressions-and-numbers) |
| `Bool` | [Evaluation order](#evaluation-order) |
| `break` | [Branches and repetition](#branches-and-repetition) |
| `build` | [Projects and commands](#projects-and-commands) |
| `byte_len` | [Text and raw bytes](#text-and-raw-bytes) |
| `bytes` | [Text and raw bytes](#text-and-raw-bytes) |
| `Bytes` | [Text and raw bytes](#text-and-raw-bytes) |
| `check` | [Projects and commands](#projects-and-commands) |
| `clear` | [Sequences and indexing](#sequences-and-indexing) · [Ordered dictionaries and sets](#ordered-dictionaries-and-sets) |
| `const` | [Bindings and scope](#bindings-and-scope) |
| `contains` | [Ordered dictionaries and sets](#ordered-dictionaries-and-sets) |
| `contains_key` | [Ordered dictionaries and sets](#ordered-dictionaries-and-sets) |
| `continue` | [Branches and repetition](#branches-and-repetition) |
| `decode_utf8` | [Text and raw bytes](#text-and-raw-bytes) |
| `else` | [Branches and repetition](#branches-and-repetition) |
| `enum` | [Modeling alternatives](#modeling-alternatives) |
| `env` | [Files, environment and process data](#files-environment-and-process-data) |
| `Err` | [Absence, errors and traps](#absence-errors-and-traps) |
| `exists` | [Files, environment and process data](#files-environment-and-process-data) |
| `float` | [Expressions and numbers](#expressions-and-numbers) |
| `Float` | [Expressions and numbers](#expressions-and-numbers) |
| `fmt` | [Projects and commands](#projects-and-commands) |
| `fn` | [Functions and recursion](#functions-and-recursion) |
| `for` | [Branches and repetition](#branches-and-repetition) |
| `get` | [Sequences and indexing](#sequences-and-indexing) · [Ordered dictionaries and sets](#ordered-dictionaries-and-sets) |
| `i16` | [Expressions and numbers](#expressions-and-numbers) |
| `i32` | [Expressions and numbers](#expressions-and-numbers) |
| `i64` | [Expressions and numbers](#expressions-and-numbers) |
| `i8` | [Expressions and numbers](#expressions-and-numbers) |
| `if` | [Branches and repetition](#branches-and-repetition) |
| `import` | [Modules and packages](#modules-and-packages) |
| `in` | [Branches and repetition](#branches-and-repetition) |
| `insert` | [Sequences and indexing](#sequences-and-indexing) · [Ordered dictionaries and sets](#ordered-dictionaries-and-sets) |
| `int` | [Expressions and numbers](#expressions-and-numbers) |
| `Int` | [Expressions and numbers](#expressions-and-numbers) |
| `interpret` | [Projects and commands](#projects-and-commands) |
| `is_empty` | [Text and raw bytes](#text-and-raw-bytes) · [Sequences and indexing](#sequences-and-indexing) · [Ordered dictionaries and sets](#ordered-dictionaries-and-sets) |
| `is_none` | [Absence, errors and traps](#absence-errors-and-traps) |
| `is_some` | [Absence, errors and traps](#absence-errors-and-traps) |
| `len` | [Sequences and indexing](#sequences-and-indexing) · [Ordered dictionaries and sets](#ordered-dictionaries-and-sets) |
| `let` | [Bindings and scope](#bindings-and-scope) |
| `List` | [Sequences and indexing](#sequences-and-indexing) |
| `main` | [Functions and recursion](#functions-and-recursion) |
| `Map` | [Ordered dictionaries and sets](#ordered-dictionaries-and-sets) |
| `match` | [Modeling alternatives](#modeling-alternatives) |
| `new` | [Projects and commands](#projects-and-commands) |
| `None` | [Absence, errors and traps](#absence-errors-and-traps) |
| `Ok` | [Absence, errors and traps](#absence-errors-and-traps) |
| `Option` | [Absence, errors and traps](#absence-errors-and-traps) |
| `parse_bool` | [Standard input and output](#standard-input-and-output) |
| `parse_int` | [Standard input and output](#standard-input-and-output) |
| `path_join` | [Files, environment and process data](#files-environment-and-process-data) |
| `pop` | [Sequences and indexing](#sequences-and-indexing) |
| `print` | [Standard input and output](#standard-input-and-output) |
| `pub` | [Modules and packages](#modules-and-packages) |
| `push` | [Sequences and indexing](#sequences-and-indexing) |
| `random` | [Files, environment and process data](#files-environment-and-process-data) |
| `Range` | [Branches and repetition](#branches-and-repetition) |
| `read_bool` | [Standard input and output](#standard-input-and-output) |
| `read_int` | [Standard input and output](#standard-input-and-output) |
| `read_line` | [Standard input and output](#standard-input-and-output) |
| `read_text` | [Files, environment and process data](#files-environment-and-process-data) |
| `remove` | [Sequences and indexing](#sequences-and-indexing) · [Ordered dictionaries and sets](#ordered-dictionaries-and-sets) |
| `Result` | [Absence, errors and traps](#absence-errors-and-traps) |
| `return` | [Functions and recursion](#functions-and-recursion) |
| `run` | [Projects and commands](#projects-and-commands) |
| `scalar_count` | [Text and raw bytes](#text-and-raw-bytes) |
| `scalars` | [Text and raw bytes](#text-and-raw-bytes) |
| `search` | [Sequences and indexing](#sequences-and-indexing) |
| `Set` | [Ordered dictionaries and sets](#ordered-dictionaries-and-sets) |
| `shl` | [Expressions and numbers](#expressions-and-numbers) |
| `shr` | [Expressions and numbers](#expressions-and-numbers) |
| `slice` | [Sequences and indexing](#sequences-and-indexing) |
| `Some` | [Absence, errors and traps](#absence-errors-and-traps) |
| `sorted` | [Sequences and indexing](#sequences-and-indexing) |
| `split_whitespace` | [Text and raw bytes](#text-and-raw-bytes) |
| `sqrt` | [Expressions and numbers](#expressions-and-numbers) |
| `String` | [Text and raw bytes](#text-and-raw-bytes) |
| `struct` | [Records, variants and generics](#records-variants-and-generics) |
| `test` | [Projects and commands](#projects-and-commands) |
| `to_float` | [Expressions and numbers](#expressions-and-numbers) |
| `to_Float` | [Expressions and numbers](#expressions-and-numbers) |
| `to_i16` | [Expressions and numbers](#expressions-and-numbers) |
| `to_i32` | [Expressions and numbers](#expressions-and-numbers) |
| `to_i64` | [Expressions and numbers](#expressions-and-numbers) |
| `to_i8` | [Expressions and numbers](#expressions-and-numbers) |
| `to_int` | [Expressions and numbers](#expressions-and-numbers) |
| `to_Int` | [Expressions and numbers](#expressions-and-numbers) |
| `to_u16` | [Expressions and numbers](#expressions-and-numbers) |
| `to_u32` | [Expressions and numbers](#expressions-and-numbers) |
| `to_u64` | [Expressions and numbers](#expressions-and-numbers) |
| `to_u8` | [Expressions and numbers](#expressions-and-numbers) |
| `u16` | [Expressions and numbers](#expressions-and-numbers) |
| `u32` | [Expressions and numbers](#expressions-and-numbers) |
| `u64` | [Expressions and numbers](#expressions-and-numbers) |
| `u8` | [Expressions and numbers](#expressions-and-numbers) |
| `Unit` | [Functions and recursion](#functions-and-recursion) |
| `unix_time` | [Files, environment and process data](#files-environment-and-process-data) |
| `unwrap_or` | [Absence, errors and traps](#absence-errors-and-traps) |
| `var` | [Bindings and scope](#bindings-and-scope) |
| `while` | [Branches and repetition](#branches-and-repetition) |
| `wrapping_add` | [Expressions and numbers](#expressions-and-numbers) |
| `wrapping_mul` | [Expressions and numbers](#expressions-and-numbers) |
| `wrapping_sub` | [Expressions and numbers](#expressions-and-numbers) |
| `write_text` | [Files, environment and process data](#files-environment-and-process-data) |

## Glossary

| Term | Meaning in ULang |
|---|---|
| Adjacency list | A list with one outgoing neighbor list per vertex. |
| Argument | An expression supplied at a call, or a program data item passed by the shell. The context distinguishes them. |
| Arity | Number of required function arguments, generic parameters or components. |
| Binding | A name associated with a typed value in a scope. |
| Block | A brace-delimited group of statements and declarations. |
| Byte | One octet, represented as an Int from 0 through 255 in Bytes. |
| Checked arithmetic | An ordinary integer operation that traps when its mathematical result is outside the target range. |
| Constructor | Syntax that produces a value such as Some(3) or a record literal. |
| DAG | A directed acyclic graph. Edges cannot form a directed loop. |
| Declaration | A source construct that introduces a name and its meaning. |
| Entry | The root source file of a project, or the main function where execution starts. |
| EOF | End of input. No more bytes are available from that stream. |
| Expression | Code evaluated to obtain a value, potentially with effects. |
| Generic | A declaration parameterized by one or more types. |
| Half-open interval | An interval including the start and excluding the end. |
| Heap | A complete tree with a parent-child priority rule, represented in lesson 36 by a list. |
| Host | The operating system, architecture, libraries and tools on the machine running the compiler or program. |
| Inference | Determining a type from an initializer and its expected context. |
| Initializer | The expression that supplies a binding's first value. |
| Interpreter | The engine that executes checked programs without a native compilation step. |
| Manifest | ULang.toml, the file naming a package, its entry and local dependencies. |
| Module | A source unit whose public declarations can be imported. |
| Native executable | A host program produced by the build command. |
| Operand | The value or expression an operator acts on. |
| Parameter | A typed name declared by a function, or a type variable declared by a generic. |
| Payload | The value stored inside one variant of an enum, Option or Result. |
| Place | A binding, field or indexed location that can be selected as the target of an update. |
| Propagation | Returning a None or Err immediately with the postfix question mark. |
| Receiver | The expression to the left of the dot in a method call. |
| Scope | The region of source where a particular name can be used. |
| Short-circuit | Skipping the second operand when the first determines the logical result. |
| Slice | An independent sequence containing a selected interval of another sequence. |
| Snapshot | The value captured at the start of traversal, independent of later changes to the source. |
| Span | A half-open range locating source text for diagnostics. |
| Statement | A step such as a declaration, assignment, branch, loop, call, print or return. |
| Trap | A defined runtime failure that stops execution. |
| Trie | A tree whose paths represent prefixes. Marked nodes identify complete keys. |
| Unicode scalar | A single Unicode code point other than a surrogate, possibly one part of a displayed character. |
| Variant | One named alternative in a tagged type. |
| Wrapping | Explicit reduction of an integer operation to the chosen width. |

## Further reading

- [44 lessons and a final project](tutorial.md) for structured practice.
- [C developer guide](c-tutorial.md) for ten side-by-side ports and a module workshop.
- [All examples](../examples/README.md) for complete programs and expected answers.
- [Language specification](spec.md), [projects and numeric semantics](m5.md) and [EBNF](grammar.ebnf) for precise syntax and semantics.
- [Error catalogue](errors.md), [rules and tests](rules.md) and [verification instructions](testing.md) for diagnosing unexpected behavior.
- [Compiler architecture](architecture.md), [design decisions](decisions.md) and [benchmarks](benchmarks.md) for contributors.
- [Current status](../STATUS.md), [changelog](../CHANGELOG.md), [security reporting](../SECURITY.md) and [MIT license](../LICENSE).

[Back to contents](#contents)
