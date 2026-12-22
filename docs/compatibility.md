# Candidate compatibility policy

## Identifying a build

The M6 candidate keeps the repository package version `0.1.0`. Record
`git rev-parse HEAD`, `ulang --version`, `rustc -Vv`, the operating system
and the build flags when reporting a problem. Use a specific Git revision
to reproduce a build. The CLI version alone cannot distinguish development
commits. This milestone creates no public release, package or tag.

## What programs can rely on

- The [reference](index.md) describes source semantics. A supported
  program has the same evaluation order, checked arithmetic, value
  semantics and traps under interpretation and native builds, including
  optimized builds. Report a difference as a bug.
- Source and text files are UTF-8. Source accepts LF and CRLF. The host
  determines path conventions, argument encoding, environment and time.
  OS-specific file permissions and process failures can differ.
- Keep scripts on the documented commands, exit codes and JSON fields.
  Read JSON by field name and tolerate new fields. Error identifiers
  describe categories. Diagnostic wording, suggestions and formatting may
  change. The compiler reports the first error, which can change as
  validation improves.
- Local projects use the documented ULang.toml subset. Commit dependency
  sources with the project. The compiler neither downloads dependencies
  nor creates a project lockfile.

## Updating a project

ULang is pre-1.0. Source and manifest formats may evolve. Document
incompatible changes and migration steps in the [changelog](../CHANGELOG.md)
before adopting them. Preserve regression cases for existing behavior.
A bug fix can reject a previously accepted invalid program. Review the
changelog, run check and test, then rebuild every target from source.
Keep an earlier checkout available for comparison.

The supported hosts are x86-64 Linux and Windows x64 with MSVC. Compile on
the target host with stable Rust and its linker. Carry runtime library
requirements with distributed binaries. There is no stable ABI, object
format, representation of compiler IR, generated Rust interface or
cross-compilation guarantee. Do not depend on generated symbol names or
the layout of emitted code. There is no promise of bit-for-bit identical
binaries or constant performance across toolchains.

## Before distributing

Verify the exact revision in fresh checkouts on both hosts. Review
[limitations](limitations.md), test on the destination systems and
inspect binaries for embedded source paths. Packaging, signing, tagging,
publishing and setting a long-term support policy are separate decisions
for the project maintainer.

## Migrating from the initial M6 candidate

Programs built at or before `9c834ee` must be rebuilt for the file and
argument repairs. No syntax change is required. Pass representable Unicode
arguments, avoid final symlinks for write_text and output files, and
allow the parent directory to hold a full temporary copy. Review access
settings and hard links before switching from in-place updates to
replacement. Read-only source files can be checked with fmt --check
without granting write permission. See the [changelog](../CHANGELOG.md).
