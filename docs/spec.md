# ULang 0.1 language reference

[Projects, numbers and tools](m5.md) · [Grammar](grammar.ebnf) · [Rule coverage](rules.md) · [Limits](limitations.md)

## Source

Read UTF-8 without a BOM. Invalid encoding is E100 at the first invalid byte.
Spans are half-open byte ranges. Reports use one-based lines and Unicode
scalar columns. A tab counts as one column. LF and CRLF each end one line.
Spaces and tabs separate tokens. A double slash comments out the remainder
of a line. Identifiers are case-sensitive ASCII. Reserve `fn let print true
false var const struct enum match if else while for in break continue return
import pub`. The name `main` is contextual.

## Programs

An executable has exactly one parameterless `fn main()` returning Unit.
Top level allows imports followed by function, constant, enum and record
declarations. See [M5](m5.md) for visibility and constant evaluation. Within braces a complete statement ends at newline,
semicolon or the closing brace. A semicolon can separate statements on one
line. Blank lines are harmless. Newlines inside parentheses or brackets and after `=`,
a prefix operator or an infix operator continue a statement. A newline
before an infix operator outside parentheses and brackets ends a complete statement.

Each block has lexical scope. `let name = expression` and `var name = expression`
evaluate an initializer once, infer its type or check an annotation and introduce a local for
subsequent statements. Reject duplicate declarations, shadowing of active
locals or parameters, self references and forward uses. A name may be reused
after its block ends. Only var permits an update with `name = expression`.
The type must stay the same. Assignment is a statement. Evaluate even unused
bindings. `print(expression)` takes a number, Bool or String. It writes decimal
integers, binary64 display text, lowercase true/false
or the exact string, then LF. It has no expression form.

## Control flow

Conditions require Bool. An if executes exactly one matching arm. The optional
else belongs to the immediately preceding if, even across newlines or comments.
A semicolon ends the if. Braces are mandatory except for else if.
A while evaluates its condition before each iteration. Break exits the nearest
enclosing loop and continue starts its next iteration. Neither can cross
a function boundary.

## Functions

Declare parameters with explicit types, as in
`fn larger(a: Int, b: Int) -> Bool { return a > b }`. Parameter bindings are
immutable copies. Functions occupy a separate namespace, must have unique
names and may call later declarations or recurse. Calls evaluate arguments
once from left to right, checking exact arity and types. Multiline arguments
and parameters are allowed inside parentheses, with no trailing comma.
A standalone call may discard a value except a Result.

An omitted result type means Unit. Unit functions may fall through or use
bare return. A newline after return ends it immediately. Unit has no literal
and a Unit call is only valid as a statement. Non-Unit functions must explicitly
return a value of the declared type on every path reaching an exit.
Both if arms count for this analysis. Loops may execute zero times except
for literal `while true` loops, which can fall through only via break.
Reject statements after unconditional transfers, including after branches
whose arms both transfer control. Limit active calls to 64 including main.
Attempting the 65th traps at the call site with R003 after argument evaluation.

## Expressions

From strongest to weakest binding power, parentheses group explicitly.

| Operators | Associativity | Inputs | Result |
|---|---|---|---|
| field, method, index, slice and postfix `?` | left | see Practical data | depends on receiver |
| unary `-` | right | signed integer or Float | same as input |
| unary `!` | right | Bool | Bool |
| `* / %` | left | same numeric type | same as inputs |
| `+ -` | left | same numeric type, or two Strings for `+` | same as inputs |
| `< <= > >=`, `== !=` | no chaining | ordering requires the same numeric type, equality requires two values of the same type | Bool |
| `&&` | left | Bool | Bool |
| `\|\|` | left | Bool | Bool |
| `..` | no chaining | Int | Range |

Logical AND skips its right operand when the left is false. Logical OR skips
it when the left is true. Both operands are still statically checked.
No implicit conversions or truthiness. Operands evaluate once, left to right.
Int spans −9223372036854775808 through 9223372036854775807. Literals
are decimal with optional single underscores between digits. Leading zeros
do not change the base. Only an immediately negated integer token may have
magnitude 9223372036854775808. Parentheses around the positive magnitude
alone do not qualify. Reject larger magnitudes at compile time.

Integer division truncates toward zero. Remainder has the dividend's sign or is zero.
Check every integer result, including unary negation, in all profiles.
Overflow, MIN / -1 and MIN % -1 trap with R001. Division or remainder
by zero traps with R002. These are execution errors even for literal operands outside `const`.
Flush preceding stdout before reporting the first trap at its operator.

## Diagnostics and tools

Report only the first error on stderr. Locations begin with
`file:line:column CODE`. Source errors include a primary span and where
relevant a related location. E100–E111 cover encoding, syntax, unknown
names and limits. E112 reports malformed text or byte literals and E113
reports invalid tuple arity. E107 also reports writes to immutable bindings.
E201–E204 cover types and duplicate bindings. E205 flags loop controls
outside a loop and E206 flags unreachable statements. E207–E210 report
unknown functions, argument count, Unit value misuse and incomplete returns,
respectively. E211 reports invalid records and fields, E212 invalid methods,
E213 missing collection context or array length mismatches and E214
unsupported indexing or iteration. E215 covers variants and match arms,
E216 incompatible propagation, E217 unhandled Results, E218 generic
arguments and E219 invalid key types. E220 covers project structure and imports,
E221 private or unknown exports and E222 constant expressions. R001, R002 and R003 denote overflow, zero divisor and call depth.
Neither check nor build executes the source. Interpret and native execution
have identical observable language semantics.

| Exit | Meaning |
|---|---|
| 0 | Success |
| 1 | Invalid source or unreadable source file |
| 2 | Invalid command or conflicting paths |
| 3 | Defined ULang program trap |
| 4 | Compiler, output, toolchain or detected host failure |

External termination and resource exhaustion may prevent any diagnostic
or normal exit. Recoverable failures use Result.
R004, R005 and R006 denote bounds, byte range and excessive data nesting.
Use `ulang check FILE --json` for machine-readable source errors. See
[JSON fields and ranges](m5.md#tool-behavior). Invalid characters outside
strings and comments are lexical errors (E104) before import lookup.
R007 reports assertion failure, R008 invalid casts and R009 invalid shifts.

## Practical data

Locals may specify a type after a colon. Parameters, fields and results can use
all value types. Assignment, binding, argument passing, returns, field reads
and slices produce independent values. Mutating a field or element requires a
var root. Evaluate the target and its indices once, left to right, before the
right side. Check the destination again on write if the right side mutated
the collection. An invalidated destination traps before byte conversion.
Equality compares like-typed values structurally.

The [copy example](../examples/copy.ulg) must print `10` then `99`, each
followed by LF. Both variables initially hold the same three integers.

```rust
fn main() {
    let a = [10, 20, 30]
    var b = a
    b[0] = 99
    print(a[0])
    print(b[0])
}
```

### Text and bytes

Double quotes delimit UTF-8 String values. Escape a quote with `\"` and a
backslash with `\\`. Accept `\n`, `\r`, `\t`, `\0` and `\u{1F600}` with
one to six hex digits naming a Unicode scalar. Raw line breaks, incomplete
escapes, surrogates and unknown escapes are errors. String is immutable.
Use + for concatenation. Equality uses the exact UTF-8 sequence. Print writes
the string verbatim, including embedded NUL, followed by LF. Integer indexing
is forbidden. Use `.byte_len()`, `.scalar_count()`, `.is_empty()`,
`.scalars()` for a list of one-scalar strings or `.bytes()` for UTF-8 Bytes.
A scalar is one Unicode code point, which can be part of a grapheme cluster.
Iteration yields one-scalar Strings. There is no implicit byte decoding.

Bytes accepts a bracket literal in Bytes context, `Bytes([0, 255])` or a
byte literal like `b"\x00\xff"`. Byte literals encode ordinary text as UTF-8,
allow the same escapes as strings and also accept two-digit hex byte escapes.
Bytes elements are Int, restricted to 0 through 255 at runtime (R005).
`Bytes(values)` checks each Int in a list or array. Bytes supports
`.byte_len()`. The functions `len(x)`, `byte_len(x)` and `scalar_count(x)`
call the corresponding methods. User functions take precedence over these
built-ins and the Bytes constructor.

### Collections and iteration

Nonempty bracket literals default to homogeneous `List<T>`. Empty literals
require an expected type, such as `var xs: List<Int> = []`. Annotations,
assignments, parameters, return types, record fields and collection element
arguments can supply that type, including inside nested literals. An expected
`[T; N]` selects a fixed array of exactly N elements. Array length is a
nonnegative decimal literal. Arrays, lists and Bytes support .len(),
.is_empty(), .get(i), .slice(start, end), [i] and [start..end]. Slices
copy a half-open interval into a new list or Bytes. Equal endpoints are
valid through the length. Negative, reversed or past-end slice bounds trap
with R004. Single indices require Int in [0, length), otherwise R004.
The .get(i) method returns an optional copy, absent for any invalid index.
Test .is_some() or .is_none(), or use .unwrap_or(fallback) with an eagerly
evaluated value of the element type. See Tagged values below.

List and Bytes allow .push(value), .pop(), .insert(i, value), .remove(i)
and .clear() on mutable places. Pop returns an optional last value, absent
on empty. Remove returns the removed element. Insert accepts indices through
the length. Push, insert and clear are statements. Mutations happen after
argument evaluation. Both list and array length count elements.

`for x in source { ... }` binds a fresh immutable element for each iteration.
Evaluate source once and iterate over a snapshot in order, even when the
body changes the original. A Range `a..b` has Int endpoints and yields a
through b exclusive, with no elements when a >= b. Ranges are lazy. The
range operator binds below logical OR and cannot chain. Break and continue
target the nearest loop. A for loop may execute zero times.

### Tuples and records

Tuples contain two to twelve fields. A tuple such as `(1, true)` has type `(Int, Bool)`. Use .0, .1 and so on
for constant fields. Declare a named record with
`struct Point { x: Int, y: Int }`, construct it with `Point { x: 1, y: 2 }`
and access fields with `p.x`. Each field must be supplied exactly once,
in any order. Initializers run in written order. Field types are explicit.
Records use nominal typing. By-value cycles are illegal. A List can provide
indirection for recursive records. Excessive runtime nesting traps with R006.
Numbers, Bool and String are directly printable.

## Tagged values

Declare a closed type with `enum Event { Stop, Count(Int) }`. Variants
have unique names within their defining module and zero or one payload. Write `Stop` or
`Count(4)`. A tuple can hold multiple payload components. `Option<T>` has
Some(T) and None. `Result<T,E>` has Ok(T) and Err(E). Supply the missing
type information for None, Ok and Err via an expected type such as a
return type, parameter or local annotation.

A match statement examines its subject once. Each comma-separated arm
uses a variant name, a payload binding in parentheses when required,
`=>` and a statement or block. The payload is an immutable copy local to
that arm. A final `_` covers the remaining variants. Reject missing,
duplicate, foreign and unreachable cases. No guards or nested patterns.
Only the selected arm runs. All arms must transfer control for the whole
match to do so.

Postfix `?` binds like field access. It yields the payload of Some or Ok.
None immediately returns None from an Option function. Err immediately
returns the same error from a Result function with the same error type.
Later operands are skipped. Arithmetic traps remain traps. A standalone
Result call and unused direct Result bindings are errors. Bind a Result
with let, then match, propagate, return or pass it on. The checker requires
a read of each direct Result binding on every branch before exit. It
treats short-circuited operands and loops that may execute zero times as
optional. A possible early return from `?` can skip later reads. This
check concerns direct values, without tracking payloads after storage
inside an aggregate or through an abstract type parameter.

## Generic declarations

Write `fn id<T>(x:T)->T { return x }` and `struct Boxed<T> { value:T }`.
Supply explicit type arguments at each call and construction, as in
`id<Int>(3)` and `Boxed<String>{value:"abc"}`. Type parameters must be
distinct. The body must type check for arbitrary value types, with copying
and equality available. Generic functions and record declarations can pass
a parameter directly as a type argument or supply a closed type. No
expanding recursive specialization. By-value cycles through tuples,
arrays, records, enum payloads, Option or Result are invalid.

## Ordered collections

Construct empty collections with `Map<String, Int>()` or `Set<Int>()`.
Keys and set elements must be Int, Bool or String. Both collections
provide len, is_empty, clear, insert, remove and snapshot iteration in
insertion order. Equality includes order. Replacing a map value or
reinserting a present set element preserves its position. Removing then
reinserting appends. A map yields (key, value) tuples. Use contains_key(k),
get(k) returning `Option<V>`, insert(k,v) returning Unit and remove(k)
returning `Option<V>`. Sets yield elements. Use contains(x), insert(x)
and remove(x), each returning Bool for membership or a change.
All mutations require a var root.

## Typed input

`read_line()`, `read_int()` and `read_bool()` return a Result with String
errors and an Option of the requested type. Each consumes one line,
removes LF and an immediately preceding CR, and accepts an unterminated
final line. EOF returns Ok(None). An empty line is Ok(Some("")) for
read_line. Reading emits no prompts. I/O errors give "input error" and
invalid UTF-8 gives "invalid UTF-8". `decode_utf8(bytes)` returns
`Result<String,String>`. `parse_int(s)` and `parse_bool(s)` return Result
with a String error. Like typed reads, they trim surrounding whitespace,
accept signed decimal digits in Int range or exactly true and false,
and return "invalid Int" or "invalid Bool" on failure. String method
`.split_whitespace()` returns a list of nonempty Unicode whitespace-separated
words in source order.

## Program arguments and file replacement

Before user code starts, validate every program argument as Unicode. Omit
the executable name. Invalid UTF-8 on Unix or an unpaired UTF-16 surrogate
on Windows produces exactly `ARG001 invalid Unicode program argument` on
stderr with exit 2 and no program output, even if main never calls args().
An actual U+FFFD is valid data. There is no character substitution.
The CLI performs this check before run can create a Rust export.

`write_text(path, value)` returns `Ok(true)` after publishing a complete
UTF-8 file. It uses an exclusive temporary file beside the destination,
writes all bytes, flushes and synchronizes the file, closes it and renames
it over the destination. No truncate or delete fallback is permitted.
A failure before publication returns Err and leaves the original contents
alone. This contract assumes a trusted parent directory and an ordinary
local filesystem with atomic rename. The last successful rename wins.
Concurrent writes are replacements, not read-modify-write transactions.
Success does not promise survival of a power loss.

The final component must be absent or a writable regular file. Reject
directories, final symlinks (including dangling links) and special files.
Parent links follow the host's rules. Replacing one hard link leaves
other names and open readers on the old file. See [limits](limitations.md)
for platform permissions, metadata and cleanup.
