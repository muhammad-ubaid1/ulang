# From source to executable

The Cargo package builds one command with no third-party crates. The compiler
and its generated programs forbid unsafe Rust.

1. `main.rs` returns the exit code from `cli.rs`. CLI validation precedes
   file loading. `source.rs` reads at most the byte limit plus one, validates
   UTF-8 and indexes lines. `span.rs` defines byte ranges and display positions.
2. `front.rs` runs a fixed pipeline. `lexer.rs` produces the token kinds in
   `token.rs` with borrowed spellings, newline tokens and an explicit EOF.
   `parser.rs` uses recursive descent for the program and statements and a
   Pratt loop for expressions. Binding power plus one on the right makes
   equal-precedence arithmetic left-associative. A second comparison in the
   same group is rejected.
3. Each `ast.rs` statement owns an expression tree stored as a vector in
   left-to-right postorder. Children have smaller indices than their parent.
   The final node is the root. Iterating this representation visits each
   operand once and avoids recursive destruction of long left spines.
4. `resolver.rs` replaces borrowed names with dense local IDs after resolving
   each initializer. `typecheck.rs` checks operands and infers local types,
   lowering to the typed trees in `ir.rs`. Statement and operator spans survive
   both passes. `diagnostic.rs` renders a bounded excerpt and related location.
   The check command stops here.
5. `interpreter.rs` walks typed trees, holding previous locals separately
   from the current statement's temporary values. It uses i128 arithmetic
   and narrows each result. MIN % -1 requires an explicit trap.
6. `emitter.rs` emits safe Rust blocks with typed temporary bindings, generated
   names and explicit checked operations. The only source text embedded is
   the escaped filename. `runtime.rs` supplies the standalone output, overflow
   and zero-divisor helpers. No interpreter is linked into the program.
7. `native.rs` writes a fresh source file and invokes rustc with separate
   arguments, adding -O on request. Build stages in the destination directory
   and renames the completed executable. Run executes only the new binary in
   its temporary directory and returns its status. Drop handles cleanup on
   ordinary exits. A Rust export is staged and renamed separately.

For example, `print(2+3*4)` has leaf nodes 0, 1 and 2. Node 3 multiplies 1
and 2, then node 4 adds 0 and 3. Both engines process that order. A failure
at multiplication therefore takes precedence over any addition failure.
