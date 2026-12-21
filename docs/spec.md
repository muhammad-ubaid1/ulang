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

Exactly one parameterless `fn main()` returns Unit on reaching its closing
brace. No other top-level code is allowed. Within its braces a complete
statement ends at newline, semicolon or the closing brace. A semicolon can
separate statements on one line. Blank lines are harmless. Newlines inside
parentheses and after `=`, unary minus or an infix operator continue a statement.
A newline before an infix operator outside parentheses ends a complete statement.

A `let name = expression` evaluates its initializer once, infers the type
and introduces an immutable name for subsequent statements. Reject duplicate
declarations, self references and forward uses. Evaluate even unused bindings.
`print(expression)` takes exactly one Int or Bool, writes decimal digits
(with a leading minus for negative values) or lowercase true/false, then LF.
It has no expression form. Unit has no literal.

## Expressions

From strongest to weakest binding power, parentheses group explicitly.

| Operators | Associativity | Inputs | Result |
|---|---|---|---|
| unary `-` | right | Int | Int |
| `* / %` | left | Int | Int |
| `+ -` | left | Int | Int |
| `< <= > >=`, `== !=` | no chaining | ordering requires Int, equality requires two values of the same type | Bool |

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
names and limits, E201–E203 cover types and duplicate bindings.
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
Strings, escapes and control flow belong to later milestones.
