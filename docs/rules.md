# M0 through M6 rule coverage

Sections refer to [the language reference](spec.md) and [M5](m5.md). Examples inside main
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
| DATA-01 | M3 | Practical data | `var b=a; b[0]=99` | original stays 10, immutable write | data.rs, m3.py | Verified | Verified |
| TEXT-01 | M3 | Text and bytes | `"π".byte_len()` | NUL, combining marks, surrogate escape, String index | src/literal.rs, m3.py | Verified | Verified |
| BYTE-01 | M3 | Text and bytes | `Bytes([0,255])` | invalid escape, -1, 256, invalidated destination | m3.py | Verified | Verified |
| LIST-01 | M3 | Collections and iteration | `var a:List<Int>=[]` | missing type, mixed elements | src/front.rs, m3.py | Verified | Verified |
| LIST-02 | M3 | Collections and iteration | insert, remove, push, clear | pop on empty, invalid push on immutable binding | m3.py | Verified | Verified |
| ARRAY-01 | M3 | Collections and iteration | `let z:[Int;0]=[]` | wrong length, push on fixed array | src/front.rs, m3.py | Verified | Verified |
| INDEX-01 | M3 | Collections and iteration | `b[0..2]`, `b.get(0)` | negative, reversed, past-end, empty | m3.py | Verified | Verified |
| FOR-01 | M3 | Collections and iteration | `for i in -2..2 {print(i)}` | reversed and MAX ranges, mutation during loop | src/front.rs, m3.py | Verified | Verified |
| FIELD-01 | M3 | Tuples and records | `r[0].tag.1=3` | invalid slot, missing or duplicate field, wrong type | src/front.rs, m3.py | Verified | Verified |
| LAYOUT-01 | M3 | Tuples and records | `struct Tree{children:List<Tree>}` | direct and indirect by-value cycles, R006 | src/front.rs, m3.py | Verified | Verified |
| ORDER-02 | M3 | Practical data | indexed assignment with calls | saved indices, invalidation before byte check | m3.py | Verified | Verified |
| ALGO-02 | M3 | Practical data | search, matrix, stack, queue, graph | absent key, empty pop, wraparound, cycles | data.rs, m3.py | Verified | Verified |
| RESULT-01 | M4 | Tagged values | checked division returning Ok(5) | zero divisor, MIN / -1 | m4.py | Verified | Verified |
| RESULT-02 | M4 | Tagged values | match a bound Result | discarded call, unused variable, skipped read after early exit | src/front.rs, m4.py | Verified | Verified |
| ENUM-01 | M4 | Tagged values | bare, string and tuple payloads | duplicate tag, illegal cycle | m4.py | Verified | Verified |
| MATCH-01 | M4 | Tagged values | exhaustive arms, final wildcard | missing, foreign, repeated or unreachable arm | src/front.rs, m4.py | Verified | Verified |
| MATCH-02 | M4 | Tagged values | return in all match arms | out-of-scope binding, payload mutation, incomplete return | m4.py | Verified | Verified |
| TRY-01 | M4 | Tagged values | propagate Err or None with `?` | incompatible error type, skipped operand or call | src/front.rs, m4.py | Verified | Verified |
| GENERIC-01 | M4 | Generic declarations | `id<String>("text")` and generic Pair | wrong arity, wrong argument or return type | m4.py | Verified | Verified |
| GENERIC-02 | M4 | Generic declarations | recursive tree through generic List field | by-value cycle through generic field or Option | src/front.rs, m4.py | Verified | Verified |
| MAP-01 | M4 | Ordered collections | count words with `Map<String,Int>` | overwrite, reinsert, clear during iteration, invalid keys | m4.py | Verified | Verified |
| SET-01 | M4 | Ordered collections | `Set<Int>()` with insert and remove | duplicates, mutation during iteration, invalid type | m4.py | Verified | Verified |
| INPUT-01 | M4 | Typed input | read integer and boolean lines | EOF, empty line, CRLF, invalid UTF-8, Int overflow | m4.py | Verified | Verified |
| INPUT-02 | M4 | Typed input | parse signed text and decode UTF-8 | invalid Bool, invalid bytes, unused Result diagnostic | m4.py | Verified | Verified |
| ALGO-03 | M4 | Tagged values | indexed generic linked list | end at None, absent first element | m4.py | Verified | Verified |
| MODULE-01 | M5 | Source units | multi-file word counter | cycles, duplicate exports, private names | m5.py | Verified | Verified |
| MODULE-02 | M5 | Source units | same names in sibling modules, public records and enums | cross-module leakage, Unicode error spans | m5.py | Verified | Verified |
| PACKAGE-01 | M5 | Source units | vendored dependency with space in path | traversal, protected outputs, Unix symlink escapes | m5.py | Verified | Verified |
| CONST-01 | M5 | Numbers | annotated, imported and block constants | overflow, division by zero, I/O, shadowing | m5.py | Verified | Verified |
| WIDTH-01 | M5 | Numeric operations | all 8 widths, bit operations and wraps | signed minima, typed literals, invalid shifts | src/numeric.rs, m5.py | Verified | Verified |
| FLOAT-01 | M5 | Numbers | square root, comparison and display | signed zero, NaN, infinities | m5.py | Verified | Verified |
| CAST-01 | M5 | Numeric operations | checked and recoverable conversion | truncation, overflow, NaN to Int | m5.py | Verified | Verified |
| LIB-01 | M5 | Standard library | UTF-8 read/write, paths and arguments | missing file, invalid bytes | m5.py | Verified | Verified |
| LIB-02 | M5 | Standard library | clock, seeded random, sort, search and abs | missing environment variable or element | m5.py | Verified | Verified |
| CLI-02 | M5 | Tool behavior | new, fmt, test, JSON | existing directory, CRLF, no tests, assertion failure | src/tooling.rs, m5.py | Verified | CLI only |
| DOC-01 | M5 | Tool behavior | eight original README programs | independent stdout expectations | m5.py | Verified | Verified |
| MODULE-03 | M5 | Source units | multiline calls, typed variables and generic diamond imports | cross-file syntax, qualified bindings, alias and constant collisions | m5.py | Verified | Verified |
| DIAG-02 | M5 | Tool behavior | JSON primary and related ranges | invalid imported character, duplicate import, path resembling error | m5.py | Verified | CLI only |
| WIDTH-02 | M5 | Numeric operations | Python model of 88 operations | high shifts, wrapping and signed division | m5.py | Verified | Verified |
| RELEASE-01 | M6 | [Measurements](benchmarks.md) | dynamic list and recurrence | empty input, independently checked results | benchmarks/bench.py, m6.py | Small inputs | Linux measurements |
| COPY-01 | M6 | Practical data | direct list indexing, push and length | index mutates the receiver, nested copies | src/emitter.rs, m6.py | Verified | Verified |
| DOC-02 | M6 | [C tutorial](c-tutorial.md) | project, args and copies | invalid integer, catalogue completeness | m6.py | Verified | Verified |
| FAULT-01 | M6 | [Verification](testing.md) | independent oracle on clean copy | deliberately broken native addition | fault_injection.py | Control | Verified |
| IO-03 | Post-M6 | File replacement | Unicode, NUL, concurrent saves | size limit, full storage, sync, rename, links | src/replace_tests.rs, integrity.py | Verified | Verified |
| ARG-01 | Post-M6 | Program arguments | valid U+FFFD | invalid first or later argument before side effects | integrity.py | Verified | Verified |
| OUTPUT-01 | Post-M6 | Tool behavior | format a link target | read-only source, export and binary | integrity.py, m5.py | CLI only | CLI only |
| DOC-03 | Post-M6 | [Handbook](handbook.md) | six gallery programs and basket project | invalid price, empty input, missing directory | guide.py | Verified on Linux | Verified on Linux |
| DOC-04 | Post-M6 | [Lessons](tutorial.md) | 44 programs, 50 cases | EOF, invalid input, missing file, absent argument | lessons.py | Verified on Linux | Verified on Linux |
| DOC-05 | Post-M6 | [Book](handbook.md) | 16 named listings with outputs | conversion failure, input endings, exact saved bytes | handbook.py | Verified on Linux | Verified on Linux |
| DOC-06 | Post-M6 | [Ports](c-tutorial.md) | ten C11 and ULang pairs | empty file, bad data, missing input, range | porting.py | Verified on Linux | Verified on Linux |
| DOC-07 | Post-M6 | [Expanded README](../README.md#language-tour) | 17 listings including a recursive tree and cyclic graph | ticket balance, immutable assignment, test boundary, overflow | [README walkthrough](../STATUS.md#readme-verification) | Checked on Linux | Both modes on Linux |
| DOC-08 | Post-M6 | [Trees](learn/08-trees.md) and [graphs](learn/09-graphs.md) | 12 runnable structures and algorithms | missing keys, rotations, cycles, disconnection, overflow | lessons.py, examples/learn/33–44 | Verified on Linux | Both modes on Linux |
