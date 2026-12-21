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

Exactly one parameterless `fn main()` returns Unit. Only function declarations
are allowed at top level. Within braces a complete statement ends at newline,
semicolon or the closing brace. A semicolon can separate statements on one
line. Blank lines are harmless. Newlines inside parentheses and after `=`,
a prefix operator or an infix operator continue a statement. A newline
before an infix operator outside parentheses ends a complete statement.

Each block has lexical scope. `let name = expression` and `var name = expression`
evaluate an initializer once, infer Int or Bool and introduce a local for
subsequent statements. Reject duplicate declarations, shadowing of active
locals or parameters, self references and forward uses. A name may be reused
after its block ends. Only var permits an update with `name = expression`.
The type must stay the same. Assignment is a statement. Evaluate even unused
bindings. `print(expression)` takes exactly one Int or Bool, writes decimal
digits (with a leading minus for negative values) or lowercase true/false,
then LF. It has no expression form.

## Control flow

Conditions require Bool. An if executes exactly one matching arm. The optional
else belongs to the immediately preceding if, even across newlines or comments.
A semicolon ends the if. Braces are mandatory except for else if.
A while evaluates its condition before each iteration. Break exits the nearest
enclosing loop and continue rechecks that loop's condition. Neither can cross
a function boundary.

## Functions

Declare parameters with explicit Int or Bool types, as in
`fn larger(a: Int, b: Int) -> Bool { return a > b }`. Parameter bindings are
immutable copies. Functions occupy a separate namespace, must have unique
names and may call later declarations or recurse. Calls evaluate arguments
once from left to right, checking exact arity and types. Multiline arguments
and parameters are allowed inside parentheses, with no trailing comma.
A standalone call may discard a scalar result.

An omitted result type means Unit. Unit functions may fall through or use
bare return. A newline after return ends it immediately. Unit has no literal
and a Unit call is only valid as a statement. Scalar functions must explicitly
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
| unary `-` | right | Int | Int |
| unary `!` | right | Bool | Bool |
| `* / %` | left | Int | Int |
| `+ -` | left | Int | Int |
| `< <= > >=`, `== !=` | no chaining | ordering requires Int, equality requires two values of the same type | Bool |
| `&&` | left | Bool | Bool |
| `\|\|` | left | Bool | Bool |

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
names and limits. E107 also reports writes to immutable bindings.
E201–E204 cover types and duplicate bindings. E205 flags loop controls
outside a loop and E206 flags unreachable statements. E207–E210 report
unknown functions, argument count, Unit value misuse and incomplete returns,
respectively. R001, R002 and R003 denote overflow, zero divisor and call depth.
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
Strings and escapes belong to later milestones.
