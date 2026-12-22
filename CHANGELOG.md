# ULang changelog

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
