# Limits and portability

- One parameterless main per file. No assignment, user functions, branching,
  loops, logical operators, strings, collections, imports, input or packages.
  The language plan schedules these from M2 onward.
- 128 KiB of UTF-8 source, 8,192 tokens including newline tokens and EOF,
  and 96 active Pratt calls. Input reading stops after 131,073 bytes.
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
