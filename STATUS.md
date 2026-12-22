# ULang 0.1.0 — M6 candidate

## Scope

This untagged source candidate retains the CLI version and source syntax.
The [M5 handoff](https://github.com/muhammad-ubaid1/ulang/blob/564e774/STATUS.md)
records the earlier compiler and library work. No release has been packaged,
tagged or published.

- `src/emitter.rs` now borrows a directly named sequence for eligible
  accesses. The new emitter regression failed on M5. It now passes, and
  potentially mutating indices still read the original snapshot.
- `tests/m6.py`, `tests/fault_injection.py` and `verify.py` exercise both
  compiler profiles, standalone binaries, tutorial examples, catalogue
  coverage and deliberate fault detection. Existing test suites remain
  intact. No new Cargo dependencies were introduced.
- `benchmarks/` contains the workload in ULang, C and Rust, a Linux
  measurement launcher, a Python driver and the raw measurements.
  [Benchmark results](docs/benchmarks.md) include exact commands and limits.
- [Changelog](CHANGELOG.md), [reference index](docs/index.md),
  [installation](docs/install.md), [C tutorial](docs/c-tutorial.md),
  [errors](docs/errors.md) and [compatibility](docs/compatibility.md)
  accompany updates to README, contributor guidance, architecture,
  decisions, rule coverage, testing and limitations.

## Verification

Candidate validation is in progress. The Cloud Linux run has so far
passed 65 Rust tests in each profile, the arithmetic oracle, property
checks and all 80 debug compiler groups. The standalone fault check also
passed. Release compiler integration tests and clean CI runs remain to
be confirmed before marking M6 complete.

## Performance and risk

The optimized 25,000-element list workload took a median 5.087 ms,
down from 249.431 ms at `564e774` on the measured Linux VM. The driver
verified output on every timed build and run. No Windows performance
measurements are claimed. The interpreter, complex indices, nested copies
and depth checks can remain expensive. See [limits](docs/limitations.md).
