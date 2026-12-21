# ULang 0.1 language reference

[Grammar](grammar.ebnf) · [Rule coverage](rules.md) · [Limits](limitations.md)

## Source

Read UTF-8 without a BOM. Invalid encoding is E100 at the first invalid byte.
Spans are half-open byte ranges. Reports use one-based lines and Unicode
scalar columns. A tab counts as one column. LF and CRLF each end one line.
Spaces and tabs separate tokens. A double slash comments out the remainder
of a line. Identifiers are case-sensitive ASCII. Reserve `fn let print true
false var const struct enum match if else while for in break continue return
import pub`. The name `main` is contextual.

## Programs

Exactly one parameterless `fn main()` returns Unit. Top level allows
function and record declarations. Within braces a complete statement ends at newline,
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
bindings. `print(expression)` takes one Int, Bool or String. It writes decimal
digits (with a leading minus for negative values), lowercase true/false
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
A standalone call may discard a result.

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
| field, method, index and slice | left | see Practical data | depends on receiver |
| unary `-` | right | Int | Int |
| unary `!` | right | Bool | Bool |
| `* / %` | left | Int | Int |
| `+ -` | left | Int, or two Strings for `+` | same as inputs |
| `< <= > >=`, `== !=` | no chaining | ordering requires Int, equality requires two values of the same type | Bool |
| `&&` | left | Bool | Bool |
| `\|\|` | left | Bool | Bool |
| `..` | no chaining | Int | Range |

Logical AND skips its right operand when the left is false. Logical OR skips
it when the left is true. Both operands are still statically checked.
No conversions or truthiness. Operands evaluate once, left to right.
Int spans −9223372036854775808 through 9223372036854775807. Literals
are decimal with optional single underscores between digits. Leading zeros
do not change the base. Only an immediately negated integer token may have
magnitude 9223372036854775808. Parentheses around the positive magnitude
alone do not qualify. Reject larger magnitudes at compile time.

Division truncates toward zero. Remainder has the dividend's sign or is zero.
Check every arithmetic result, including unary negation, in all profiles.
Overflow, MIN / -1 and MIN % -1 trap with R001. Division or remainder
by zero traps with R002. These are execution errors even for literal operands.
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
unsupported indexing or iteration. R001, R002 and R003 denote overflow, zero divisor and call depth.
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
or normal exit. ULang has no recoverable error values in this subset.
R004, R005 and R006 denote bounds, byte range and excessive data nesting.

## Practical data

Locals may specify a type after a colon. Parameters, fields and results can use
all M3 value types. Assignment, binding, argument passing, returns, field reads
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
evaluated value of the element type. General option constructors and matching
belong to M4.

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
Only Int, Bool and String are directly printable.
