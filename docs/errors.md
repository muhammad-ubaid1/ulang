# ULang diagnostic catalogue

A plain diagnostic begins with `file:line:column CODE`. Positions start at
one and count Unicode scalar values. Fix the first reported problem and
check again. For editor integration use `ulang check program.ulg --json`.
The object on stderr contains `code`, `message`, `file`, `line`, `column`,
`end_line`, `end_column`, `related` and the rendered `diagnostic`. End
positions are exclusive. A file-level problem may have a zero-length span.

## Source errors

| Code | Meaning | What to check |
|---|---|---|
| E100 | Unreadable or invalid UTF-8 source | Check the path, permissions and encoding. |
| E101 | Syntax, type name or entry point | Close delimiters, check type spelling and supply one valid `fn main()`. |
| E102 | Nesting or structural limit | Split deeply nested expressions, blocks or types. |
| E103 | Literal out of range | Check the suffix, signed minimum, array size or finite Float range. |
| E104 | Unknown variable, bad expression, character or number | Declare before use and check digits and ASCII identifier spelling. |
| E105 | Chained comparison or range | Write `a < b && b < c` for an interval. |
| E106 | Invalid identifier | Choose a non-keyword name for a declaration. |
| E107 | Invalid statement or assignment | Check braces, the destination and whether its root is mutable. |
| E108 | Missing separator | Put each complete statement or constant on its own line. |
| E109 | Duplicate function | Rename a declaration or remove the second main. |
| E110 | File too large | Split source into modules within the file size limit. |
| E111 | Too many tokens | Split the file or reduce generated source. |
| E112 | Bad string or byte literal | Check closing quotes, escapes and Unicode scalar values. |
| E113 | Tuple arity | Supply between 2 and 12 fields. |
| E201 | Unary type mismatch | Use Bool for logical negation and signed numbers for minus. |
| E202 | Binary type mismatch | Compare the operand types and use an explicit conversion. |
| E203 | Duplicate or shadowed binding | Check the earlier declaration and choose a fresh name. |
| E204 | Incompatible value type | Check the expected type, including annotations, print and return values. |
| E205 | Misplaced loop control | Move break or continue into a loop in this function. |
| E206 | Unreachable statement | Check preceding return, break, continue and branch exits. |
| E207 | Unknown function | Check spelling and qualify imported functions. |
| E208 | Call or method arity | Check the number of arguments or variant payloads. |
| E209 | Unit used as a value | Use the call as a statement or return a value. |
| E210 | Missing return | Return the declared type on each reachable exit path. |
| E211 | Record, field or layout error | Supply distinct fields and use indirection such as List for recursive data. |
| E212 | Unsupported method | Check the receiver type and method name. |
| E213 | Collection context or length | Annotate empty literals and check fixed array lengths. |
| E214 | Indexing or iteration error | Check the container and use Int indices or a supported range. |
| E215 | Variant or match error | Check constructors, payloads and missing or repeated arms. |
| E216 | Invalid propagation | Use `?` in a compatible Option or Result function. |
| E217 | Unhandled Result | Handle every path with match, propagation, return or another consumer. |
| E218 | Generic argument error | Check type parameters and explicit type arguments. |
| E219 | Invalid map key or set element | Use Int, Bool or String. |
| E220 | Project, import or declaration error | Check manifest keys, roots, import names, cycles and duplicate declarations. |
| E221 | Missing or private export | Check the qualified name and the library's pub declaration. |
| E222 | Invalid constant | Use earlier constants and pure scalar operators within bounds. |

## Program traps

The runtime reports the first trap on stderr, flushes earlier output and
exits with status 3. These checks also apply to optimized builds.

| Code | Meaning | What to check |
|---|---|---|
| R001 | Integer overflow | Check bounds, especially negation and signed minimum divided by minus one. |
| R002 | Zero divisor | Guard integer division and remainder. |
| R003 | Call depth exceeded | Check recursion termination or use an explicit stack. |
| R004 | Out of bounds | Check indices and slice endpoints or use get. |
| R005 | Byte out of range | Keep Bytes elements between 0 and 255. |
| R006 | Data nesting exceeded | Flatten nested data or represent links with indices. |
| R007 | Assertion failed | Check the asserted condition and its inputs. |
| R008 | Conversion out of range | Use the recoverable conversion, such as `to_u8`. |
| R009 | Invalid shift count | Use a nonnegative Int smaller than the operand width. |

## Process status

| Exit | Meaning |
|---|---|
| 0 | Success, including handled library errors |
| 1 | Invalid source or project, missing tests or failed formatting check |
| 2 | Invalid command line or conflicting paths |
| 3 | Program trap |
| 4 | Compiler, output, host or toolchain failure |

If a native build exits with 4, verify `rustc -V`, the host linker and
write access to the output directory. See [installation](install.md).
OS termination and resource exhaustion can prevent a normal exit.

## Argument errors

`ARG001 invalid Unicode program argument` has exit 2. It identifies a host
argument that cannot form a ULang String, before any user code runs.
Pass UTF-8 on Unix and valid UTF-16 on Windows. Check the process starting
the program. Renaming a file may be necessary. A literal U+FFFD is valid
and never used as a substitute. This message has no source span.
