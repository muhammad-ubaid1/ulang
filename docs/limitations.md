# Limits and portability

- One file with top-level functions and records. No imports, packages,
  typed input, user generics, enums, pattern matching, Map or Set yet.
  Only get and pop produce optional values. General Option, Result and
  explicit fallible UTF-8 decoding are pending. Strings have scalar
  iteration without normalization or grapheme segmentation.
- Tuples have 2–12 positions. Types are limited to 24 levels and 512
  nodes, with record names counted as leaves. By-value record layouts
  and mutation paths have separate limits of 32. Runtime data may have
  up to 96 levels including leaves. Deeper values trap with R006.
- Copying and dropping a collection can take time proportional to the
  whole nested value. Cleanup also uses stack space proportional to depth.
  Both engines copy on reads and check aggregate depth. Repeated indexing
  or pushing can therefore take quadratic time. Bytes uses Int-sized
  elements in native code. Large collections can exhaust memory.
- Main counts toward a limit of 64 active calls. Both engines check the
  limit before entering the next function. Tail calls count too. The
  interpreter and native runtime each request a 32 MiB worker stack,
  so hosts must allow creation of a thread. R003 is a language limit,
  not a guarantee against OS memory exhaustion.
- Both if arms are considered reachable even with constant conditions.
  The return checker recognizes literal true loops, but does not prove
  general loop invariants. User programs may loop forever. There is no
  automatic execution timeout outside the test harness.
- 128 KiB of UTF-8 source, 8,192 tokens including newline tokens and EOF,
  32 nested blocks including the function body and 96 active Pratt calls. Input reading stops after 131,073 bytes.
  Generated code is bounded by these limits and one temporary per tree node.
  Large expressions can still cost substantial rustc time and memory.
- The first error stops the frontend. Columns count Unicode scalars, so
  visual alignment can vary for wide characters. A tab takes one column.
  Non-UTF-8 filenames are displayed lossily. The executable embeds the
  source filename supplied to the command, which may include a private path.
- The compiler targets the current rustc host. Linux binaries may require
  compatible glibc and libgcc. Windows MSVC builds may need the Microsoft
  Visual C++ runtime. No cross-compilation or static-link guarantee.
- Use trusted tools, directories and programs. Temporary build directories
  use mode 0700 on Unix and inherited permissions on Windows. Cleanup is
  best effort. A crash or forced termination can leave files behind.
  Run requires an executable temporary filesystem. No sandbox or guaranteed
  recovery from resource exhaustion. Windows may lock an executing output.
  Rust export and executable publication are individually atomic where
  supported. A failed final rename can leave the requested Rust export.
- See STATUS.md for actual platform coverage. Shared frontend bugs can
  affect both engines. Generated tests sample a bounded input space.
