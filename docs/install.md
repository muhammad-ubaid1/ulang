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

## Detailed setup for a new computer

Choose the instructions for the machine that will build the program. The compiler includes the interpreter. Checking and interpreting with an already installed compiler do not invoke Rust. Native `build` and `run` invoke the host `rustc` and linker every time. Installing Cargo alone may leave the linker missing. Python is used for development tests.

### Debian and Ubuntu

1. In a terminal, install the compiler prerequisites from the distribution. The package commands below require administrator privileges. Use your normal user for Cargo and ULang.
2. Install Rust with the official [rustup installer](https://rustup.rs/) if you do not have stable Rust. Follow the instructions printed by the installer, then open a new shell.
3. Check that the architecture is x86_64 and the Rust host is `x86_64-unknown-linux-gnu`. Use the clone and build commands at the [top of this page](#linux-x86-64).

```sh
sudo apt-get update
sudo apt-get install git build-essential curl ca-certificates python3
```

After rustup installation, verify the tools.

```sh
uname -m
git --version
cc --version
rustup show active-toolchain
rustc -Vv
cargo -V
python3 --version
```

On other distributions install the equivalent Git, compiler, system headers and linker packages. If a previous setup points to a different toolchain, `rustup toolchain install stable` and `cargo +stable build --release --locked` select stable for that build. Ensure the `rustc` visible to ULang is also stable.

### Windows 10 or 11 x64

1. Install [Git for Windows](https://git-scm.com/download/win). Install [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/) and select **Desktop development with C++**. Include the MSVC x64/x86 tools and the current Windows SDK. Restart when prompted.
2. Download and run the installer from [rustup.rs](https://rustup.rs/). Choose the stable MSVC x64 host. Open a fresh PowerShell session so PATH reflects the installation.
3. If you plan to run the full test suite, install [Python](https://www.python.org/downloads/windows/) 3.9 or newer. Check that `python --version` starts the intended interpreter.
4. Run the checks below, then follow the [PowerShell build](#windows-x64-powershell). The Rust host should be `x86_64-pc-windows-msvc`. A developer PowerShell supplied by Visual Studio can help locate the linker.

```powershell
git --version
rustup show active-toolchain
rustc -Vv
cargo -V
Get-Command rustc
Get-Command cargo
```

PowerShell uses `.\` for a program in the current directory. Quote paths with spaces. Save .ulg files using a UTF-8 editor without a byte order mark. Older PowerShell versions can create UTF-16 text when redirecting into a file.

## Decide where to install

A repository build keeps the compiler inside the checkout. To install just for your user, use `cargo install --path . --locked` as described above. To try an isolated installation without changing PATH, choose an unused directory. From the repository root run

```sh
cargo install --path . --locked --root target/try-ulang
./target/try-ulang/bin/ulang --version
./target/try-ulang/bin/ulang run examples/hello.ulg
```

The same Cargo command works on Windows. Then run `.\target\try-ulang\bin\ulang.exe --version` and `.\target\try-ulang\bin\ulang.exe run examples\hello.ulg`. Remove only that isolated installation with `cargo uninstall --root target/try-ulang ulang`. Your source checkout and ordinary user installation are separate.

For an installed command missing from PATH, inspect `$HOME/.cargo/bin` or `$HOME\.cargo\bin`, or the bin directory under your custom Cargo home. On Linux load `. "$HOME/.cargo/env"` if that file exists. In PowerShell, add the Cargo bin directory to your **user** Path via Environment Variables and open a new terminal. Verify the resolved executable before relying on the version string.

## Verify the checkout

Run these commands from the checkout root. The compiler currently has no third-party crate dependencies. Once stable Rust, the components, Python and the host build tools are installed, verification can run without package downloads.

```sh
rustup component add clippy rustfmt
cargo build --offline --release --locked
python3 verify.py
```

In PowerShell use `python verify.py`. The [testing guide](testing.md) describes longer checks and expected coverage. To verify your own project, use `ulang check demo`, `ulang test demo` and `ulang run demo`. Continue with the [basket tutorial](tutorial.md).

## Update and recover

Record `git rev-parse HEAD` and keep backups of source and user data. Use `git status --short` to check for local edits. Save them before updating. In a clean tracking checkout, `git pull --ff-only` updates the current branch without a merge commit. Rebuild with `cargo build --release --locked`. If using a user installation, repeat `cargo install --path . --locked`. If Cargo reports the same version is already installed, first confirm the installation path and then use `cargo install --path . --locked --force` to replace that installation.

Run the hello check again, test your project, and rebuild all standalone programs. Updating the compiler cannot patch earlier native binaries. In particular, binaries built before the [integrity repair](../CHANGELOG.md) retain the old file and argument behavior. To compare with an older revision, make a separate checkout and use its repository binary. Do not point older builds at valuable files.
