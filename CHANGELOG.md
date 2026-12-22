# ULang changelog

## Learning ULang — unreleased

- Follow the [installation guide](docs/install.md) and work through
  [44 lessons](docs/tutorial.md) with exercises, solutions and a module project.
- Added [tree lessons](docs/learn/08-trees.md) and [graph lessons](docs/learn/09-graphs.md)
  with twelve runnable examples and boundary tests, from walking folders
  to balancing AVL trees and connecting a network at minimum cost.
- Look up language rules and library operations in the [handbook](docs/handbook.md).
  The [C guide](docs/c-tutorial.md) compares ten C11 programs with ULang ports.
- The standard and extended suites now run the numbered examples, handbook
  programs and ports. Linux verification requires a C11 compiler named `cc`.

## Integrity fixes after M6 — unreleased

- Rebuild existing programs to obtain both runtime fixes. Older standalone
  binaries embed their original runtime.
- Failed text writes previously could truncate a destination. Writes now
  stage and synchronize a sibling before atomic replacement. Use a writable
  regular file and directory. Resolve links explicitly and review
  [metadata changes](docs/limitations.md#file-integrity-and-native-names).
- Invalid OS arguments previously could select a different Unicode path.
  All execution modes now reject them with ARG001 and exit 2 before main.
- Formatting, Rust export and native builds respect read-only files.
  Added six runnable examples and tests for data integrity.
- Added a [handbook](docs/handbook.md), [guided project](docs/tutorial.md),
  [example gallery](examples/README.md), expanded installation instructions,
  contributor and security guidance and the [MIT license](LICENSE).

## M6 release candidate — unreleased

- Reduced full-list copies in native code for direct indexing by a literal
  or local, length and emptiness checks, and in-place mutations. Index
  expressions with side effects keep their original snapshots.
- Added cross-platform candidate checks for the C tutorial, list mutation
  order, benchmark outputs, diagnostic catalogue and executable naming.
  The verifier deliberately breaks arithmetic in a disposable build to
  confirm that the independent oracle detects it.
- Added [reproducible measurements](docs/benchmarks.md) with comparable
  C and Rust programs and a [specification index](docs/index.md).
- Kept the existing CLI version and source syntax. No M5 migration is
  required. Timing changes depend on the workload and host.

## M5 — projects and tools

- Added modules, manifests, vendored dependencies, constants, integer
  widths, Float, conversion and library operations, test discovery,
  formatting, project creation and JSON errors.
- The [M5 review](https://github.com/muhammad-ubaid1/ulang/commit/564e774)
  fixed collisions and cross-file syntax errors. Rename local bindings
  that reuse module imports or active constants. Only run and build accept
  --release. Formatting a symlink follows its target. JSON gained end
  positions and related locations.

## M4 — reusable types and recoverable errors

Added enums, exhaustive matching, Result, propagation, explicit generic
arguments, ordered maps and sets, typed input and UTF-8 decoding.

## M3 — practical data

Added strings, bytes, lists, fixed arrays, tuples, records, ranges,
iteration, copying, bounds checks and data structure examples.

## M2 — control flow and functions

Added mutable bindings, lexical scopes, functions, recursion, returns,
branches, loops, short-circuit logic and call-depth checks.

## M0 and M1 — initial compiler

Added checking, interpretation and native compilation via Rust, with
integer and Boolean expressions, immutable bindings, print, diagnostics
and independent tests on Windows and Linux.
