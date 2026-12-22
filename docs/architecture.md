# From source to executable

The Cargo package builds one command with no third-party crates. The compiler
and its generated programs forbid unsafe Rust.

1. `main.rs` returns the exit code from `cli.rs`. CLI validation precedes
   file loading. `source.rs` reads at most the byte limit plus one, validates
   UTF-8 and indexes lines. `span.rs` defines byte ranges and display positions.
2. `project.rs` drives the frontend. `front.rs` provides a single-file test path. `lexer.rs` produces the token kinds in
   `token.rs` with borrowed spellings, newline tokens and an explicit EOF.
   `parser.rs` uses recursive descent for the program and statements and a
   Pratt loop for expressions. Binding power plus one on the right makes
   equal-precedence arithmetic left-associative. A second comparison in the
   same group is rejected.
3. `ast.rs` represents a program as record declarations, functions and an
   index of main. Statements contain nested blocks and optional expression trees.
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
   names and explicit checked operations. Filenames and string data are
   escaped as Rust literals. User identifiers become numeric slots.
   `runtime.rs` supplies standalone output and checks for overflow,
   zero divisors, bounds, byte range and nesting. No interpreter is linked
   into the program.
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

## Data and iteration

- `literal.rs` scans quoted tokens and decodes escapes to bytes. String
  literals must decode as UTF-8. The parser collects record names before
  reading field and function types so declarations can refer forward.
- `typecheck.rs` propagates an expected type into bracket and tuple literals,
  then computes expression types in evaluation order. `data.rs` validates
  layouts, resolves field names to slots and checks collection methods.
  Layout analysis stops at List and follows by-value array and tuple edges.
- `values.rs` represents lists, arrays, bytes, tuples and records as sequences
  of interpreter values. Typed nodes distinguish the operations allowed on
  each sequence. `emit_data.rs` generates typed Rust vectors, boxed tuples
  and boxed named structs. The checker fixes array lengths and rejects
  operations that would resize them. Both engines use owned snapshots for
  iteration and lazy signed ranges for integer loops.
- A write such as `rows[f()].cells[g()] = h()` evaluates the destination
  first and saves both index values. After the right side runs, the engines
  walk the original root again using the saved indices. Bounds are checked
  again because the right side can remove elements. A depth check on the
  updated root also catches excessive nesting introduced through a field.

## M4 types and control flow

1. The lexer distinguishes `=>`, `=` and `?`. The parser reads declarations,
   explicit type applications and statement arms. The resolver assigns
   each user variant a type ID and a member slot. Each match payload gets
   a fresh local visible only in that arm.
2. `tagged.rs` checks type arguments, substitutes positional parameters
   and defines the cases of a tagged type. `data.rs` checks instantiated
   layouts, following by-value edges and stopping at indirect collections.
   A cached layout under construction indicates a cycle on a repeated visit.
3. `typecheck.rs` checks generic bodies symbolically. A match starts with
   all possible tags. Each arm removes one or, for the wildcard, all
   remaining tags. Branch exits determine whether control can continue.
   A backward pass intersects guaranteed reads across branches to catch
   unused Result bindings. A possible early exit discards later reads.
4. The interpreter stores a tag and an optional owned payload. Evaluating
   `?` can finish the current function with a language error or absence.
   This path is separate from traps and host errors. The emitter generates
   Rust enums, Option, Result, match and `?` with hygienic identifiers.
   Rust instantiates generic functions with explicit types.
5. Each engine implements ordered collection operations separately.
   Maps hold key/value tuples and sets hold distinct elements. Both reuse
   M3 snapshot iteration. `input.rs` is the small shared standard library
   for reading lines, parsing primitives and validating UTF-8. The emitter
   embeds it in standalone binaries. Black-box tests provide independent
   expected results for these shared primitives.

## Project compilation

The loader parses the manifest subset, canonicalizes each package root
and walks imports depth first. Active paths detect cycles. The completed
path index shares diamond imports. Ordered maps keep dependency resolution
deterministic. The loader collects export visibility and maps qualified
references to module-specific identifiers inaccessible to source code.
Each token retains its source spelling and a separate symbol. The parser
selects the spelling for field labels and built-in types, and the symbol
for declarations and references. A module-end token is legal only between
top-level declarations, so a syntax error stays in its original file. File
offsets in the combined source translate back to original paths and lines
in both compiler and runtime diagnostics. Build output paths are checked
against every loaded source and manifest.

The parser restricts constant initializers to scalar expressions. The
type checker checks their operators and annotations. A restricted evaluator
folds them before subsequent references, without running functions or I/O.
The reference engine checks fixed-width bounds using wider intermediate
integers. Native code uses Rust primitive types and checked methods.
Float literals enter the IR as binary64 bits.

The frontend builds a structured diagnostic with the code, message, source
range and optional related location before dropping the source. Plain text
and JSON share these values. File names containing colons or error codes
are ordinary data. `tooling.rs` handles scaffolding, formatting and JSON. The formatter
lexes before and after indentation and rejects token changes. The test
command selects entry-module functions in source order and interprets
each with fresh state. The OS environment and filesystem are shared.

## Native collection reads

Before emitting a statement's expression, the backend marks direct local
receivers with a single consumer. For a list, array or Bytes, a literal
or local index cannot mutate its receiver. Neither can an empty or length
query. In those cases a shared Rust reference suffices. A mutator obtains
the writable place separately after its arguments run. It never needs
the discarded receiver copy. The root depth check after mutation remains
in place.

A computed index may remove an element before the read. For example,
`xs[xs.pop().unwrap_or(0)]` observes the pre-pop receiver, so its read
retains a clone. Index results and independent bindings still own their
values. The interpreter remains an independent copying implementation.
This optimization relies on the single-consumer expression tree. Revisit
it before sharing expression nodes or reordering evaluation.

## Program data and output publication

The CLI keeps file names in OS form. Once it has separated program
arguments after `--`, it uses `input::arguments` to validate the complete
vector before calling the interpreter or invoking the backend. Standalone
programs independently validate their host arguments in runtime startup.
They store the resulting Strings once and clone the vector for each
`args()` call. Diagnostic display of an OS path is separate from all
filesystem access.

The emitter includes the same safe Rust `input.rs` and `replace.rs`
helpers used by the interpreter. The replacement helper validates the
destination, creates an exclusive sibling, writes and syncs it, drops
the handle and publishes with a single rename. The cleanup guard owns
the temporary name until publication. The formatter resolves its source
first. Native binaries stay in a private build directory until their
own rename. The Rust export is a separate transaction. See
[the failure contract](spec.md#program-arguments-and-file-replacement).
