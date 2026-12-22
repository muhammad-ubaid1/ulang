# Working on ULang

Read LANGUAGE_PLAN.md in full, STATUS.md, docs/spec.md and docs/rules.md before
editing. Inspect the working tree and preserve user changes, branch and Git
configuration. Keep ULang, ulang and .ulg consistent. Follow current user
instructions for remote writes. Do not publish packages or releases by default.

- Stay within the requested milestone. Specify semantics and independent
  expected results before implementing a rule. Keep supplied tests intact.
  Reproduce bugs with a regression test. No sample-specific outputs or fallback
  to interpretation when native compilation fails.
- Keep checked IR as the boundary between the frontend and both engines.
  Preserve spans, evaluation order, checked operations and diagnostic codes.
  Keep the M2 short-circuit, scope, return-path and depth tests in both
  profiles. Preserve M3 deep-copy, ordered update, UTF-8, bounds, layout
  and snapshot tests. Keep M4 exhaustiveness, Result use, generic layout,
  ordered collection and piped input tests in both profiles. Keep M5
  module isolation, path containment, numeric boundaries, formatter
  idempotence and README examples in both profiles. Keep the M6 copy and
  tutorial tests and the disposable mutation check. Benchmark in isolation,
  record raw samples and verify every workload result. Check both engines
  against independent expectations before marking rules verified.
  Use safe Rust, minimal dependencies, the committed lockfile, private temporary
  directories and argument arrays for tools.
- Run cargo fmt --all, then sh verify.sh on Linux or python verify.py on
  Windows. Use the repository binary, including for manual native checks.
  See docs/testing.md for seeds, timeouts and the extended suite.
- Update the rule table, documentation and STATUS.md. Record actual commands,
  pass/fail/skip counts, platforms, remaining limitations and next task.
  Distinguish configured CI from observed results.

Keep post-M6 integrity protections in both engines. Never use lossy
conversions for program data or truncate a destination to stage a save.
Retain byte-level regression checks and apply Linux file size limits only
to isolated child processes. Keep the handbook, tutorial and gallery in
sync with examples, and check the extended suite for runtime changes.
