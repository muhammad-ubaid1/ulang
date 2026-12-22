# Design decisions

| Decision | Reason and cost |
|---|---|
| Separate resolution and checking from parsing | The original combined parser made declaration and type rules difficult to test independently. Indexed trees add a pass and some storage, but avoid recursive walks and preserve spans. |
| Stable Rust backend | Safe checked operations, automatic ownership and a host linker give a standalone executable now. An independent machine-code backend would require additional target and ABI work. Build and run pay rustc startup and linking costs. |
| Independent reference arithmetic | i128 intermediates fit every operation on two i64 inputs. Narrowing after every operation catches intermediate overflow. The native backend uses checked i64 methods. The extra implementation needs differential testing. |
| Directly negated minimum | Accept -9223372036854775808 as an Int. This avoids a wider public literal type. A second negation traps at runtime. |
| First error, source excerpt and stable code | Keeps cascades bounded. A second error requires another check. Unknown names and malformed numbers retain E104 for compatibility, with different messages. |
| Temporary output on the same filesystem | Rename protects existing binaries on failed compilation. The destination directory must exist and allow creation. Rust export and executable replacement are separate operations. |
| No dependencies beyond Rust std | Small, offline builds. Python 3 is used only for independent testing and orchestration. |

The former parser's internal precedence and token tests now check tree
edges and token spans directly. The external compiler suite and original
Python oracle remain unchanged. New diagnostics add highlights and related
locations after the existing location and code prefix.

## M2

- Collect function signatures before checking bodies to support forward calls
  and mutual recursion. Function calls and local reads use separate namespaces.
  Local IDs remain unique across sibling blocks, at a small cost in frame size.
- Keep statement trees and summarize reachable exits structurally. This avoids
  a full control-flow graph but rejects some functions whose return depends on
  a proven constant condition. An unconditional loop without a reachable
  break cannot fall through.
- Use guarded right subtrees for logical operators. Eager evaluation would
  make `false && (1 / 0 == 0)` trap. The guard adds one optional index to
  each typed node and allows the existing iterative expression traversal.
- Count main as the first of 64 active calls. A depth check before each call
  and a 32 MiB worker stack trade a thread allocation for a predictable trap
  across common x64 host stacks. No tail-call elimination is guaranteed.
- Preserve the M1 diagnostics for invalid main, duplicate main and attempted
  let updates. Unit tests now reach the same statement assertions through
  the enclosing function. The supplied integration tests remain unchanged.

## M3

- Start with deep copies for assignments, reads, arguments, slices and
  snapshots. This keeps mutation independent even with nested values. A
  future copy-on-write optimization must preserve both aliasing and trap
  order. Repeated reads can be expensive with the current representation.
- Use one bracket syntax. A nonempty literal defaults to a list. An
  expected type selects a fixed array or Bytes, or types an empty list.
  Vectors keep array storage off the stack. Bytes uses checked Int elements
  so the same indexing code can address writable byte positions.
- Use named records and generated numeric field slots. Initialize in source
  order even when the declaration order differs. Limit tuple arity to 12
  for Rust's tuple equality implementations. Bound data depth to limit the
  stack cost of recursive cloning, comparison and cleanup.
- Iterate over Unicode scalars as one-scalar Strings. Byte counts and scalar
  counts are separate. Keep arbitrary byte input in Bytes until a fallible
  decoding API is available. Provide optional lookup and pop operations now,
  leaving general tagged values and pattern matching for M4.

## M4

- Require exhaustive statement matches. One binding per arm keeps payload
  scope and return analysis simple. A tuple carries multiple values.
  The wildcard is explicit and must cover at least one remaining case.
- Keep recoverable failures in Result values. Reject discarded Results
  and require direct bindings to be used on every branch. Callers can
  handle a failure or return it immediately with `?`. Ordinary integer
  division retains the existing trap behavior.
- Type check one generic body using symbolic type parameters. Explicit
  arguments avoid ambiguous inference with empty literals and constructors.
  Limiting parameter substitution prevents infinitely growing recursive
  instantiations. Native code uses Rust generics and owned values.
- Use insertion-ordered vectors for Map and Set. A hash table plus a
  separate ordering index would complicate deletion and copying. Linear
  scans are a known cost. The sequential Python model checks reinsert order.
- Use `Result<Option<T>, String>` for line-based reads. This distinguishes
  EOF, an empty line and failure while allowing `?` before matching on
  presence. The standard library shares conversion primitives across
  engines, so independent byte fixtures cover malformed inputs.

## M5

- Use explicit imports and one root per package. Resolve vendored source
  in the checkout and reject ambiguous names. Pin local sources with the
  containing Git revision. Before supporting external dependencies, define
  a lockfile with package identities, immutable revisions, content digests
  and a frozen offline mode. Avoid installation scripts.
- Keep the manifest grammar small enough to implement without dependencies.
  Use one compiler pipeline for source files and packages so diagnostics
  and code generation have the same rules.
- Use suffixes for integer widths and named operations for wrapping, shifts
  and conversions. The default integer remains signed 64-bit. Keep Float
  out of map keys because NaN equality is nonreflexive.
- Format whitespace conservatively so comments stay beside their original
  code and line separators retain their meaning. Use a temporary file in
  the same directory and replace the original after checking token equality.

## M6

- Keep the existing CLI version for this untagged candidate and use a
  Git revision for precise reproduction. A public version or ABI promise
  needs a separate maintainer decision.
- Limit native borrowing to places with a direct proof that the receiver
  snapshot is unnecessary. This costs one linear marking pass per
  expression. General copy-on-write would change the representation and
  require more extensive aliasing and allocation tests.
- Use a standalone Linux measurement tool and matching bounded workloads
  in three languages. Check results with Python integers before recording
  samples. Avoid timing thresholds on shared CI runners. Native build
  time includes the backend and linker.
- Run a deliberately broken compiler only from a disposable source copy
  with an isolated Cargo output directory. Requiring the specific oracle
  mismatch keeps toolchain failures from counting as successful detection.

## Post-M6 integrity review

- Validate arguments once at entry. The interpreter receives Strings and
  generated programs store their checked vector in a OnceLock. Keep raw OS
  values for compiler paths. A native path type would need new syntax and
  library rules, so defer it.
- Use write_all, flush, sync_all and same-directory rename. Temporary
  space and sync latency buy failure isolation. Never unlink the destination
  to work around a rename failure. Refuse links at the final component
  except for the formatter's explicit resolution of its source. A successful
  write replaces a directory entry, so other hard links stay on the old file.
- Keep fault hooks private to the transaction. Tests pass closures directly.
  Production builds have no environment switch for injected failures.
