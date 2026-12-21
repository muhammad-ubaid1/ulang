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
3. `ast.rs` represents a program as a list of functions and an index of
   main. Statements contain nested blocks and optional expression trees.
   Trees occupy vectors in left-to-right postorder. Children have smaller
   indices than their parent and the final node is the root. This avoids
   recursive destruction of long left spines.
4. `resolver.rs` indexes function declarations before processing bodies.
   Each function gets fresh local IDs, starting with its parameters. Blocks
   remove their names on exit. Each initializer resolves before its binding
   becomes visible. `typecheck.rs` checks signatures, operands and assignments,
   then lowers to the typed trees in `ir.rs`. Each block reports whether
   execution can reach its end or break out of the surrounding loop.
   Branches combine reachable exits and loops consume their own breaks.
   `diagnostic.rs` renders a bounded excerpt and related location from the
   preserved spans. The check command stops here.
5. `interpreter.rs` allocates a fresh frame for each call and separates
   statement temporaries from locals. A block can fall through, break,
   continue or return a value. It uses i128 arithmetic and narrows each
   result. MIN % -1 requires an explicit trap.
6. `emitter.rs` emits safe Rust blocks with typed temporary bindings, generated
   names and explicit checked operations. The only source text embedded is
   the escaped filename. `runtime.rs` supplies the standalone output, overflow
   and zero-divisor helpers, plus the depth guard. No interpreter is linked into the program.
7. `native.rs` writes a fresh source file and invokes rustc with separate
   arguments, adding -O on request. Build stages in the destination directory
   and renames the completed executable. Run executes only the new binary in
   its temporary directory and returns its status. Drop handles cleanup on
   ordinary exits. A Rust export is staged and renamed separately.

For example, `print(2+3*4)` has leaf nodes 0, 1 and 2. Node 3 multiplies 1
and 2, then node 4 adds 0 and 3. Both engines process that order. A failure
at multiplication therefore takes precedence over any addition failure.

## Calls and conditional execution

In `f(g(), h())` each argument has already been reduced to a temporary when
the call node is reached. The interpreter copies values into a new frame.
The backend passes those temporaries to an ordinary Rust function. The
caller's depth starts at one in main. Both engines trap at the call site
before entering a 65th frame. A worker stack provides headroom for deeply
nested blocks on Windows and Linux.

For `a && b` and `a || b`, the checked left child points to the enclosing
operator. The interpreter can skip the right subtree and reuse the left
result. The emitter opens a conditional Rust expression at the left child
and closes it at the operator, keeping all right-side effects inside. A
logical result can itself control another shortcut.
