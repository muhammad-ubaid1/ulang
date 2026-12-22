# Install ULang from source

ULang targets Linux x86-64 and Windows x64. The command is `ulang` and
source files use `.ulg`. The candidate is identified by its Git revision.
No package registry or binary download is required.

## Linux x86-64

Install Git, a host linker and C development headers. On Debian or Ubuntu
the relevant packages are `git` and `build-essential`. Install stable Rust
with Cargo using [rustup](https://rustup.rs/). Open a new terminal and run

```sh
git clone https://github.com/muhammad-ubaid1/ulang.git
cd ulang
git rev-parse HEAD
rustc -Vv
cargo build --release --locked
./target/release/ulang --version
./target/release/ulang check examples/hello.ulg
./target/release/ulang interpret examples/hello.ulg
./target/release/ulang build examples/hello.ulg -o target/hello --release
./target/hello
```

## Windows x64 PowerShell

Install Git for Windows, [rustup](https://rustup.rs/) with the stable
x64 MSVC toolchain, and Visual Studio Build Tools with **Desktop development
with C++** and a Windows SDK. Open a new PowerShell window and run

```powershell
git clone https://github.com/muhammad-ubaid1/ulang.git
Set-Location ulang
git rev-parse HEAD
rustc -Vv
cargo build --release --locked
.\target\release\ulang.exe --version
.\target\release\ulang.exe check examples\hello.ulg
.\target\release\ulang.exe interpret examples\hello.ulg
.\target\release\ulang.exe build examples\hello.ulg -o target\hello.exe --release
.\target\hello.exe
```

The version line is `ulang 0.1.0`. A successful check is silent.
The interpreter and the standalone executable each print the same two lines.

```text
14
true
```

## Optional installation on PATH

From the repository root run `cargo install --path . --locked`. Cargo
normally installs into `$HOME/.cargo/bin` or `$HOME\.cargo\bin`. Check
which executable will run with `command -v ulang` on Linux or
`Get-Command ulang` in PowerShell. To remove a Cargo installation, run
`cargo uninstall ulang`. Repository builds remain under `target`.

For a new project use `ulang new demo`, then `ulang test demo` and
`ulang run demo`. Expect `ok test_example` and `Hello, ULang!`.
Use a new directory name. Run and build require rustc and a compatible
linker on the compiler host. A standalone executable needs a compatible
OS and runtime libraries. Windows adds .exe to extensionless build outputs.

## Troubleshooting

- If Rust commands are missing, restart the shell and check Cargo's bin
  directory. A missing linker usually means C build tools or the SDK are
  missing. Check `rustc -Vv` for the expected host.
- Choose a writable existing output directory. On Windows, exit any old
  copy of the program before replacing it. On Linux, run needs an
  executable temporary filesystem.
- For source errors see the [catalogue](errors.md). For testing tools
  and Python requirements see [testing](testing.md).
