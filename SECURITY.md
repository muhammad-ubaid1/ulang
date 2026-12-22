# Reporting security or data-loss issues

The current development branch is the maintenance target. There is no
published support schedule for historical builds.

If a bug could expose private data, damage files or bypass project
boundaries, use the repository's **Security** tab and **Report a
vulnerability** if available. If private reporting is unavailable, ask
the maintainer for a confidential channel without including sensitive
details in a public issue. Do not post credentials, real user data or
private paths.

Give the commit, compiler and OS versions, relevant file permissions,
execution mode, expected behavior and a minimal reproduction using throwaway
files. Include whether the issue affects interpreted programs, built
programs or both. Keep backups of affected data before further testing.

## Using ULang safely

Programs run with your privileges. Use trusted source, dependencies,
toolchains and working directories. Inspect file destinations and avoid
untrusted parent directories. See [file integrity](docs/limitations.md#file-integrity-and-native-names).
The compiler does not sandbox programs or guarantee recovery from resource
exhaustion. Rebuild native programs after updating the compiler to include
runtime fixes. Review generated sources and executable paths before sharing.
