# Limits and portability

- A project allows up to 128 modules, 32 active import levels and 65,536
  tokens in total. Dependency directories must be inside the package.
  The manifest uses a small documented TOML subset. There is no registry,
  dependency download, installation script or generated package lockfile.
- Formatting handles indentation and trailing whitespace in one source file.
  Tests are discovered in the entry module. File reads buffer whole files.
  Programs have the host user's file and environment access.
- Constants support scalar operators on numbers, strings and booleans.
  They must precede uses. String constant results are limited to 4,096
  UTF-8 bytes. Float literals require a decimal point and omit exponents.
- Strings iterate by Unicode scalar without
  normalization or grapheme segmentation.
- Match is a statement. Patterns cover a single variant with zero or one
  binding, or a wildcard. There are no guards, nested patterns or generic
  user enums. Variants occupy a shared namespace within each module.
- Functions and records require explicit type arguments. There is no
  specialization or type argument inference. When instantiating a user
  generic inside a generic declaration, use closed types or bare type
  parameters. Keys must be concrete Int, Bool or String types.
- Result locals must be immutable. Direct Result bindings must be read
  on each control-flow path. The analysis treats both branches as possible
  and stops at possible propagation. It does not prove how code uses a
  payload stored in an aggregate or passed through a type parameter.
- Map and Set use ordered vectors. Lookups and removals scan linearly.
  Whole input lines are buffered before UTF-8 validation. A very large
  line can exhaust memory. EOF is distinct from an empty line.
- Tuples have 2–12 positions. Types are limited to 24 levels and 512
  nodes, counting type arguments. Layout analysis caches at most 4,096
  instantiated layouts. By-value record and enum layouts
  and mutation paths have separate limits of 32. Runtime data may have
  up to 96 levels including leaves. Deeper values trap with R006.
- Copying and dropping a collection can take time proportional to the
  whole nested value. Cleanup also uses stack space proportional to depth.
  The interpreter copies on reads. Native code can borrow a directly
  named sequence for simple indexing, length queries and mutations.
  Index expressions with side effects keep their snapshot. Both engines
  check aggregate depth. Repeated complex indexing, deep checks and
  nested updates can still take quadratic time. Bytes uses Int-sized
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
- Per file, 128 KiB of UTF-8 source, 8,192 tokens including newline tokens and EOF,
  32 nested blocks including the function body and 96 active Pratt calls. Source reading stops after 131,073 bytes.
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
- This candidate provides no package manager, stable binary interface,
  Windows installer or signed distribution. The measurement driver
  requires Linux and a C compiler. Performance data from one VM does
  not predict behavior on Windows or other hardware.
- See [STATUS.md](../STATUS.md) for actual platform coverage. Shared frontend bugs can
  affect both engines. Generated tests sample a bounded input space.

## File integrity and native names

- File replacement assumes stable, trusted parent directories, local rename
  semantics and adequate free space for a second copy. Concurrent writers
  can overwrite one another. An open handle on Windows can prevent rename.
  Readers that already opened the previous file can keep reading it.
  No locks, compare-and-swap, directory synchronization or recovery journal
  are provided. File sync cannot guarantee directory durability after power
  loss. Network filesystems can report ambiguous results.
- A temporary sibling is created exclusively. Failed operations try to
  remove it. A crash, access change or cleanup failure may leave a
  `.ulang-write-*` file. Do not use untrusted shared directories. A
  concurrent change of a parent, link or permissions can race path checks.
- On Unix new text files start with mode 0600 subject to umask. An existing
  file's ordinary rwx bits are copied, omitting special bits. Ownership,
  group, ACLs, extended attributes, alternate streams, timestamps and file
  identity are not preserved. The new file can inherit directory security
  settings. Replacing one hard link detaches that name. Other links still
  refer to the old contents. Avoid replacement if metadata or link identity
  is important. Use external backup and access controls for sensitive data.
- On Windows the read-only attribute is respected. Writes reject final
  reparse points, device names, alternate stream syntax and ambiguous
  components ending in dots or spaces. Use regular disk paths. Program
  arguments must be representable as Unicode. A lossless native Path or
  OsString type is deferred. Source path diagnostics may use replacement
  characters for display. No displayed name is used as a runtime argument.
