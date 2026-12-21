# M0 through M2 rule coverage

Sections refer to [the language reference](spec.md). Examples inside main
omit the enclosing function. Test filenames without a prefix live in
`tests/`. “Verified” means exercised by the tests for that rule. Both engines
use the same static checks. For invalid programs the verified behavior is
rejection before execution.

| Rule | Stage | Section | Passing example | Error or boundary | Test path | Interpreter | Native |
|---|---|---|---|---|---|---|---|
| SRC-01 | M0 | Source | `// π` and CRLF | invalid UTF-8, tab, EOF | src/source.rs, acceptance.rs | Verified | Verified |
| SRC-02 | M0 | Source | `let A_1=1_200` | `2__3`, `let if=3` | src/lexer.rs, compiler.rs | Verified | Verified |
| MAIN-01 | M0 | Programs | `fn main(){}` | missing or duplicate main | acceptance.rs | Verified | Verified |
| STMT-01 | M1 | Programs | `let x=1;print(x)` | missing separator | acceptance.rs | Verified | Verified |
| NAME-01 | M1 | Programs | `let x=1;let X=x` | duplicate, self or forward use | src/resolver.rs, acceptance.rs | Verified | Verified |
| PRINT-01 | M1 | Programs | `print(false)` | `print(1,2)` | acceptance.rs | Verified | Verified |
| EXPR-01 | M1 | Expressions | `2+3*4` | `(2+3)*4`, `8-3-2` | src/parser.rs, oracle.py | Verified | Verified |
| INT-01 | M1 | Expressions | `-9223372036854775808` | `9223372036854775808` | compiler.rs, acceptance.rs | Verified | Verified |
| TYPE-01 | M1 | Expressions | `1<2`, `true!=false` | `1==true`, `1<2<3`, `-false` | src/front.rs, acceptance.rs | Verified | Verified |
| DIV-01 | M1 | Expressions | `-7/3`, `-7%3` | zero divisor, MIN % -1 | properties.py, oracle.py | Verified | Verified |
| OVF-01 | M1 | Expressions | `-(-5)` | MIN / -1, MIN - 1, MAX + 1, multiplication and negation overflow | compiler.rs, acceptance.rs, properties.py | Verified | Verified |
| ORDER-01 | M1 | Expressions | `print(7)` before trap | unused initializer, competing traps | acceptance.rs | Verified | Verified |
| DIAG-01 | M0 | Diagnostics and tools | source excerpt | E203 related declaration, E202 operand | acceptance.rs | Verified | Verified |
| CLI-01 | M0 | Diagnostics and tools | `check`, `--version` | missing arguments, unavailable backend | compiler.rs, acceptance.rs | Verified | Verified |
| EXEC-01 | M1 | Diagnostics and tools | hello.ulg | paths with spaces, stale outputs, no compiler on PATH | acceptance.rs, compiler.rs | Verified | Verified |
| VAR-01 | M2 | Programs | `var n=1;n=n+1` | immutable update, changing type | m2.py | Verified | Verified |
| SCOPE-01 | M2 | Programs | reuse a name in sibling blocks | active shadowing, out-of-scope read | src/front.rs, m2.py | Verified | Verified |
| FLOW-01 | M2 | Expressions | `false && (1/0==0)` | required RHS traps, skipped side effects | src/front.rs, m2.py | Verified | Verified |
| FLOW-02 | M2 | Control flow | if / else if across newlines | Int condition, detached else | m2.py | Verified | Verified |
| FLOW-03 | M2 | Control flow | nested loops and nearest break | break or continue outside loop | control_flow.rs, m2.py | Verified | Verified |
| FLOW-04 | M2 | Functions | early return, both arms return | missing return, unreachable code | src/front.rs, m2.py | Verified | Verified |
| CALL-01 | M2 | Functions | forward calls, mutual recursion | arity, duplicate and unknown function | src/front.rs, m2.py | Verified | Verified |
| CALL-02 | M2 | Functions | typed parameters and scalar copies | parameter update, wrong argument type | m2.py | Verified | Verified |
| CALL-03 | M2 | Functions | standalone Unit call, bare return | Unit in a value position, return newline | m2.py | Verified | Verified |
| CALL-04 | M2 | Functions | ordered calls in arguments | two side effects in the first argument | m2.py | Verified | Verified |
| DEPTH-01 | M2 | Functions | main plus 63 frames | next call traps with R003 | m2.py | Verified | Verified |
| ALGO-01 | M2 | Functions | factorial, GCD, prime test | zero remainder, squares, coprime arguments | control_flow.rs, m2.py | Verified | Verified |
| DATA-01 | M3 | Planned | copy a list before an update | negative and past-end indices | pending | Planned | Planned |
