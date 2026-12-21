# ULang language and compiler implementation plan

You are the lead programming language designer, compiler engineer, standard library maintainer and test engineer working in this repository. Implement the project directly, run it and leave reproducible evidence. This document is the standing project brief. Follow the milestone requested in the current task. If no milestone is given, deliver M0 and M1 together. A planning document alone is insufficient.

## 1. Product and priorities

The language is **ULang**. Use `.ulg` for source files, `ulang` for the command and `ULang.toml` for the project manifest. Keep naming centralized. Use the repository-local binary in tests to avoid invoking any unrelated tool named `ulang` on PATH. Do not claim the name is unique, register it or publish anything. Target students who know C, developers building command-line utilities, and people implementing data structures and algorithms. The first release is for ordinary user-space programs on Windows x64 and Linux x64. Embedded devices, kernels, hard real-time systems and drop-in C source compatibility are out of scope.

Rank decisions in this order.

1. Defined, testable behavior and correct results.
2. Memory safety in ordinary programs, understandable errors and predictable failure.
3. A small language that a C or Python programmer can learn quickly.
4. Portability, tooling and maintainability.
5. Runtime speed, memory usage, build time and binary size measured on real programs.

Do not promise a bug-free language, complete protection from resource exhaustion or C-level performance. Keep a limitations document. Distinguish syntax errors, type errors, recoverable errors, runtime traps and host failures. Unsupported features must fail clearly. Never silently approximate a construct.

## 2. Working discipline

- Read existing project instructions, source, tests and git status. Preserve unrelated edits. Check installed toolchains and available commands before making assumptions. Work inside the repository. Keep credentials and private files out of examples, output and commits.
- Work on the current task branch. Do not push, merge, publish, delete history, modify account settings or install system-wide tools without permission. Do not require network access to run ordinary tests after dependencies are prepared.
- Keep this brief, a concise AGENTS.md, docs/spec.md, docs/grammar.ebnf, docs/decisions.md, docs/limitations.md and STATUS.md synchronized. Record accepted design decisions, alternatives, costs and examples. If changing a public behavior, preserve the old test as evidence and explain the migration. Ask before incompatible spec changes.
- Keep a table mapping rule ID to milestone, spec section, passing example, failing or boundary example, test path and implementation status. Distinguish planned, implemented and verified. Track interpreter and native support separately.
- Work in small increments. First pin expected behavior in tests, then implement it, run focused tests and rerun all previous suites. Fix causes. No hard-coded sample answers, filename-specific behavior, hidden fallbacks, fake tools, disabled tests, weakened assertions or blanket snapshot updates.
- When a test contradicts the spec, demonstrate the contradiction and propose a correction separately. Treat supplied acceptance tests as read-only unless explicitly authorized to change them. Do not infer success on unavailable hidden tests.
- If blocked by tooling, record the exact failure, continue independent work and provide the smallest missing prerequisite. Before a context limit, update STATUS.md with reproducible commands, remaining failures, current files and the next concrete action. Never mark partial work complete.

## 3. Language contract

Write the normative grammar and semantics incrementally before implementing each feature. Use the following decisions and keep later milestones out of the initial parser until needed.

### Syntax and names

- UTF-8 source. Accept LF and CRLF. Start with ASCII identifiers, case-sensitive names and reserved keywords. Support // comments, escaped strings and readable numeric separators. Specify valid escapes, invalid UTF-8 behavior and source positions. Reject ambiguous or malformed literals.
- Braces delimit blocks. Newlines end complete statements outside parentheses and brackets. Continue after an infix operator or comma. A newline immediately after return ends that statement. Define else attachment and multiline calls explicitly. Allow an explicit semicolon between statements on one line. No indentation semantics or textual preprocessor.
- Use fn, let, var, const, struct, enum, match, if, else, while, for, in, break, continue, return, import and pub. Lexical scope. Reject duplicate declarations and accidental shadowing of active locals. Private by default. No implicit globals, assignment as an expression, fallthrough, goto, pointer arithmetic or macro substitution.
- Expressions have a documented precedence table. Use conventional arithmetic, comparisons, &&, || and !. Short-circuit booleans. Evaluate operands and function arguments exactly once, left to right. Reject chained comparisons initially. Conditions require Bool. No truthiness.
- Explicit parameter and return types, local type inference, no implicit numeric coercion. Omitted return type means Unit. All reachable paths of non-Unit functions must return. Require initialization. let is immutable, var permits updates, const requires compile-time evaluation. Require explicit return for values. No function overloading or default arguments initially.
- One fn main() per executable, implicitly returning Unit. No top-level executable statements. Supply command-line arguments through a library function later.

### Numbers and failure

- Begin with Int as signed 64-bit, Bool and Unit. Parse the minimum signed integer correctly even though its unsigned magnitude exceeds the positive maximum. Reject out-of-range literals. Use checked addition, subtraction, multiplication, negation, division and remainder in all build modes. Integer division truncates toward zero. Remainder follows the dividend. Trap on zero divisor and MIN divided by or reduced modulo -1. Ordinary arithmetic traps at execution even if optimized. Invalid required constant evaluation is a compile error.
- Later add i8/i16/i32/i64, u8/u16/u32/u64 and Float as IEEE binary64. Define Int as an alias of i64. Specify NaN, infinities, signed zero, rounding, formatting, comparison and float conversion. Reject invalid shift counts and document bitwise semantics. No fast-math by default. Expose explicit checked conversions and named wrapping or saturating operations. No silent narrowing or mixed signedness.
- No null. Use Option<T> for absence and Result<T,E> for recoverable failure. Add Some, None, Ok, Err, exhaustive match and postfix ? for propagating a compatible error. Reject ignored Result values. No unchecked extraction in the beginner API. Report missing cases and unreachable patterns. Keep runtime traps separate from Result.
- Define stable diagnostic identifiers, file, line, column, primary span, relevant secondary spans and actionable messages. Include expected and actual types. Provide plain text and later JSON output. Limit cascades. Bad source must never produce a host stack trace or raw Rust diagnostic as its primary explanation.
- Use exit 0 for success, 1 for source errors, 2 for invalid CLI usage, 3 for defined program traps and 4 for internal compiler or toolchain failure. Put program output on stdout and diagnostics on stderr. Define stdout flushing on trap. Classify OS termination and resource exhaustion separately.

### Data and memory

- Use value semantics for scalars, records and collections. Assignment and argument passing produce independent values. Mutating a copy must never modify the original. Start with safe deep copies where necessary. Document linear copy costs. Optimize with proven moves or copy-on-write only after aliasing tests. No visible borrow checker, manual allocation, unsafe blocks, arbitrary references, implicit shared mutation or user destructors.
- Use automatic cleanup with Rust-owned storage for compiled values. Restrict recursive by-value types to finite layouts through indirect containers such as List. Detect illegal cycles. Represent graphs and linked structures initially with validated indices into lists and Option<Int> links. Document the cost of deeply nested destruction and limit excessive nesting.
- Provide fixed arrays [T; N], growable List<T>, tuples, named records, tagged enums and half-open ranges a..b. Require homogeneous lists and a contextual type for empty literals. Index with Int. Check negative and upper bounds before host conversion. Indexing traps on failure. get returns Option. Specify slice copying, range endpoints, empty ranges and mutation during iteration. Iterate over a snapshot initially.
- String is valid immutable UTF-8. Bytes holds arbitrary bytes. Expose byte_len(), scalar_count() and scalar iteration. No integer indexing of String. Distinguish Unicode scalar values from grapheme clusters. Preserve embedded NUL. Define string equality by exact UTF-8 sequence. Use explicit decoding with Result. No printf-style unchecked formats.
- Provide Map<K,V> with deterministic insertion order and Set<T> with documented iteration. Restrict keys to types with well-defined equality and hashing. Specify overwrite, remove and reinsert order. Keep floats out of map keys initially.
- Simple generic functions and data types with explicit constraints only as needed. No inheritance, implicit user conversions, specialization or arbitrary operator overloading. Prefer composition and small functions. Later consider immutable-capture closures and interfaces after real examples justify them.

### Library and project conventions

- Start with print(value) writing one line, lowercase booleans, decimal integers and no prompts. Add typed input, number parsing, string operations, sorting, searching, collections, math, files, paths, arguments, environment, time, seeded random for repeatable tests and test assertions. File and parse failures return Result. Define EOF separately from an empty line. Use scoped file operations to release resources.
- Use file modules, explicit imports, private names by default, qualified access, cycle detection, one manifest and deterministic local dependency resolution. Reject path traversal outside declared roots, including symlink escapes. Plan lockfiles and reproducible dependency builds. Defer public registries and package installation scripts.
- Defer shared-memory concurrency, async, C FFI, unsafe code, self-hosting, macros, a JIT, an independent LLVM backend and IDE completion. Record prerequisites and risks. A future FFI must define ownership, lengths, ABI, lifetimes, string encoding and isolation of unsafe calls. Future concurrency should begin with structured tasks and message passing.

## 4. Architecture

Implement in stable Rust using Cargo. Prefer the standard library and a small number of justified, pinned dependencies. Commit Cargo.lock for the application. Record the tested toolchain and linker. Avoid unnecessary crates and framework scaffolding.

Build this pipeline in layers, with modules for source files and spans, lexer, recursive-descent statement parser, Pratt expression parser, AST, resolver, type checker, typed intermediate representation, interpreter, Rust emitter, runtime helpers, diagnostics and CLI. Use a simple tree-shaped typed IR first. Add control-flow graphs only when useful. Preserve source spans through lowering.

- Resolve identifiers to unique internal IDs. Escape all user strings and generate hygienic backend names. Never concatenate raw source into Rust code. Reject malformed syntax before lowering. Bound diagnostics, recursion and generated program size. Keep expensive operations measurable.
- Implement a reference tree interpreter over checked programs. Build a separate source-to-source compiler emitting safe Rust and invoke rustc to produce a native executable. This is a real compiler using an existing native backend. Do not execute the interpreter inside built binaries. Do not require Rust on the end user's machine to run a compatible built executable. Document target runtime dependencies.
- Implement arithmetic, branching, copying and traps independently in the two execution engines where practical. Both share a frontend, so external expected-output fixtures and independent checks are mandatory. Use explicit checked Rust operations in both debug and optimized builds. Never rely on host overflow defaults, unchecked indexing, panic messages or host evaluation order. Lower side-effecting expressions to ordered temporaries. Test mutable iteration, argument aliasing and nested writes.
- Invoke tools via argument arrays without a shell. Use private temporary directories, clean up after failure, handle paths containing spaces and never run stale artifacts. Write binaries atomically. Detect unavailable rustc or linker with an actionable error. Map generated-code failures back to the source or report an internal compiler error. Avoid exposing secrets in logs. Execute only trusted test fixtures or bounded generated programs in isolated temporary directories with time and resource limits where available.
- Design commands ulang check FILE, ulang interpret FILE, ulang build FILE -o PATH, ulang run FILE, ulang fmt, ulang test, ulang new NAME and ulang --version. run must build and execute native code. check must never execute the input. Add --release and optional --emit-rust for debugging. Document Windows .exe handling.

## 5. Delivery milestones and exit conditions

### M0 and M1 — first usable native compiler

Create the spec subset, project structure, test harness and a complete path from file to native binary. Support fn main(), let, Int, Bool, parentheses, unary minus, arithmetic, comparisons, print, comments and diagnostics. Deliver check, interpret, build and run. No parser-only milestone. Run this exact file through both engines and run the produced binary directly.

    fn main() {
        let x = 2 + 3 * 4
        print(x)
        print(x == 14)
    }

Expected stdout is exactly "14\ntrue\n" with empty stderr and exit 0. Verify precedence, left associativity, parenthesized expressions, malformed syntax, unknown names, duplicate locals, mixed types, missing main, overflow, zero division and source locations. Include a Windows PowerShell quickstart and a Linux shell quickstart. Add a CI workflow for both systems. Clearly distinguish rolling out CI configuration from observing a successful run.

Save the above program as `examples/hello.ulg`. From the repository root, verify the local Cargo binary with these commands after generating Cargo.lock.

```sh
cargo run --locked --bin ulang -- check examples/hello.ulg
cargo run --locked --bin ulang -- interpret examples/hello.ulg
cargo run --locked --bin ulang -- run examples/hello.ulg
```

Also build and execute the standalone program. On Windows PowerShell use these commands.

```powershell
cargo run --locked --bin ulang -- build examples/hello.ulg -o target/hello.exe
.\target\hello.exe
```

On Linux use these commands.

```sh
cargo run --locked --bin ulang -- build examples/hello.ulg -o target/hello
./target/hello
```

### M2 — control flow and functions

Add var, assignment, lexical blocks, if/else, while, break, continue, booleans with short-circuiting, function calls, recursion, explicit returns and return-path analysis. Support forward references. Define a conservative call-depth limit with a controlled trap before host stack exhaustion where supported. Test factorial, Euclid's GCD, prime checking, early return, invalid arity, unreachable code diagnostics and a skipped zero division. Check argument evaluation with observable output.

### M3 — practical data

Add String, Bytes, List, arrays, tuples, for ranges, records and collection operations. Pass UTF-8, bounds, empty, copy-independence, snapshot iteration and nested update tests. Compile binary search, matrix multiplication, a stack, a circular queue and a graph traversal using indices. Specify and run this test.

    fn main() {
        let a = [10, 20, 30]
        var b = a
        b[0] = 99
        print(a[0])
        print(b[0])
    }

Expected stdout is "10\n99\n". Default nonempty bracket literals to List when no fixed-array type is provided.

### M4 — robust error handling and reusable types

Add tagged enums, Option, Result, match, ?, generic functions and records, Map, Set and typed input. Start with simple patterns and document their limits. Reject unhandled results, missing cases, bad type arguments and illegal type cycles. Test the following program, including a zero divisor and the MIN/-1 case.

    fn divide(a: Int, b: Int) -> Result<Int, String> {
        if b == 0 {
            return Err("zero divisor")
        }
        if a == -9223372036854775808 && b == -1 {
            return Err("overflow")
        }
        return Ok(a / b)
    }

    fn main() {
        match divide(20, 4) {
            Ok(n) => print(n),
            Err(message) => print(message),
        }
    }

Expected stdout is "5\n". Test a word-frequency counter and an index-based linked list.

### M5 — modules, library and tooling

Implement modules, manifest, local dependencies, const, remaining numeric types, conversions, standard library, new, fmt, test, JSON diagnostics and documentation examples. Ensure formatting is idempotent, preserves comments and leaves semantics unchanged. Build a multi-file CLI that reads a UTF-8 file, counts words and reports missing files cleanly. Test paths containing spaces, duplicate exports, cycles, invalid input and platform line endings.

### M6 — release candidate

Test a fresh checkout on Windows and Linux, debug and optimized compiler builds, and debug and optimized generated programs. Benchmark compile time, startup, peak memory, binary size and runtime on recorded hardware. Use comparable correct C and Rust programs if available and publish exact commands and limitations. Investigate unexpected copying. Add a changelog, specification index, installation instructions, tutorial for C programmers, error catalogue, compatibility policy and known limitations. Produce local release artifacts only when requested. Do not call a platform verified without observing its tests.

## 6. Verification contract for every milestone

- Maintain hand-written fixtures with expected stdout, stderr or diagnostic code and span, exit status and optional stdin. Cover valid programs, compile errors and runtime traps. Require exact outputs unless a documented platform difference demands narrow normalization. Verify no artifact is produced for invalid input in a clean directory.
- Unit-test tokens and byte spans, precedence and AST shapes, scope resolution, type rules, lowering, emitter escaping and runtime helpers. Include malformed and truncated inputs. Verify diagnostics on tabs, CRLF, Unicode and end of file.
- Compare the interpreter and generated native executable against independent expected results. Test optimized and unoptimized output. Include a separate numeric oracle using arbitrary-precision arithmetic with explicit signed bounds and truncation toward zero. Do not use Python floor division directly for negative operands.
- Required arithmetic cases include 8-3-2 giving 3, -7/3 giving -2, -7%3 giving -1, MAX+1 trapping, MIN/-1 trapping and a too-large literal failing compilation. Include false && (1/0 == 0) giving false when supported. Test exact output before a trap.
- Generate bounded, well-typed random expressions and programs with fixed seeds. Batch cases to control compilation cost. Test at least 100 distinct arithmetic expressions at M1 and expand nightly. Check invariants such as redundant parentheses and fresh local renaming. Avoid invalid identities involving overflow, side effects or floating point. Mutate valid source to exercise rejection. Fuzz parser inputs including arbitrary bytes with timeouts. Record seeds and minimize failures into regression fixtures.
- Include realistic end-to-end examples and independently authored acceptance tests. For every confirmed bug, add a failing regression case before fixing it. At release, deliberately introduce a temporary semantic fault in a disposable copy and prove a relevant test fails. Keep the original working tree intact.
- Automate cargo fmt --all -- --check, cargo clippy --workspace --all-targets -- -D warnings, cargo test --workspace --locked and cargo test --workspace --release --locked. Ensure integration tests actually invoke generated binaries. Add a single documented verification command for all required suites. Keep slow suites separately runnable and report whether they ran. Set timeouts and fail on missing test discovery or required tools.
- Never count an unavailable test, skipped check or unobserved remote CI job as passed. A green suite proves only the behavior it exercised. Document shared assumptions and remaining risks.

## 7. Required handoff

At the end of each task, update STATUS.md. Report the milestone reached, implemented and deferred features, changed files, exact commands and environments, actual pass/fail/skip counts by suite, one source-to-executable demonstration with observed output, remaining risks and the next executable task. If a milestone gate fails, prioritize it before new features. Keep logs concise and do not print the entire repository into chat.
