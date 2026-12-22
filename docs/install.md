# Install ULang and run Hello World

You will install the tools that build ULang, download the compiler source and lessons, build the compiler, and run a program you write yourself. When you finish, `ulang --version` should work from a new terminal and you should be able to build an executable that prints `Hello, World!`.

**Choose one route.** Start at [Windows x64 PowerShell](#windows-x64-powershell) or [Linux x86-64](#linux-x86-64). Then continue to [your first source file](#your-first-source-file). If you already built ULang, go to [check which compiler you are using](#check-which-compiler-you-are-using).

## Before you begin

ULang is a source-based release candidate. These instructions target a 64-bit x86 Windows machine with the MSVC toolchain, or a 64-bit x86 Linux machine with a native toolchain. ARM and cross-compilation are outside this guide. There is no official binary installer in this repository.

| Tool | Why you need it | How to recognize it |
|---|---|---|
| Terminal | Enter commands and see output | PowerShell or a Linux shell |
| Plain-text editor | Write .ulg files | Notepad, VS Code, nano or another editor |
| Git | Download the repository and update it later | `git --version` |
| Rustup | Install and select stable Rust | `rustup show active-toolchain` |
| Cargo | Build the ULang compiler from the Rust project | `cargo -V` |
| rustc | Compile the compiler and native ULang programs | `rustc -Vv` |
| Host linker and system libraries | Turn compiled code into a program your OS can start | Visual Studio C++ tools and SDK, or Linux development tools |
| Python 3.9 or newer | Run the repository's automated verification suite | Optional for learning and ordinary programs |

Use internet access for the initial download of Git, Rust, system tools and the repository. Once the tools are installed, the current compiler can build offline. You do not need a GitHub account to clone this public repository.

**How to read these steps.** Enter the commands in order, one line at a time. Do not type a terminal prompt or copy the expected output into the shell. If a command fails, correct that step before continuing. If you already have a tool, check its version and skip the installation for that tool. Choose an unused working directory so an earlier checkout or practice file stays safe.

## Windows x64 PowerShell

### W1. Check the machine and open PowerShell

In Settings open System, then About. Check that System type says 64-bit operating system and x64-based processor. Open the Start menu, type PowerShell and open a regular PowerShell window. Administrator approval may be required by the installers. Use your normal account for development.

```powershell
[System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture
Get-Location
```

The architecture should be X64. Get-Location shows where relative filenames will be resolved. You will change this folder in step W5.

### W2. Install Git

1. Download the x64 installer from [Git for Windows](https://git-scm.com/download/win).
2. Run it. When choosing how Git is added to PATH, select the option that makes Git available from the command line and third-party software.
3. Complete setup, close the old PowerShell window and open a new one.
4. Run `git --version`. Expect a version beginning with `git version`. If PowerShell cannot find git, check the installation and reopen the terminal.

### W3. Install the Microsoft linker and Windows SDK

1. Open [Visual Studio downloads](https://visualstudio.microsoft.com/downloads/). Find **Build Tools for Visual Studio**. The complete Visual Studio editor is optional.
2. Start the installer. If Visual Studio is already installed, open Visual Studio Installer and select **Modify** for that installation.
3. On the Workloads tab select **Desktop development with C++**.
4. In the installation details confirm that the MSVC C++ x64/x86 build tools and a current Windows SDK are selected. Keep the core C++ build tools selected.
5. Choose Install or Modify and let the installer finish. Restart if requested.

The Rust MSVC toolchain uses these components to create Windows executables. A Rust compiler version appearing on screen is only a partial check. Building Hello World below will exercise the linker.

### W4. Install stable Rust

1. Download the Windows x64 rustup installer from [rustup.rs](https://rustup.rs/).
2. Open it. Select the default stable installation if the host is `x86_64-pc-windows-msvc`. If the installer prompts for prerequisites, make sure W3 completed.
3. Close and reopen PowerShell. Run the checks below.

```powershell
rustup show active-toolchain
rustc -Vv
cargo -V
Get-Command rustc
Get-Command cargo
```

Find the `host` line in the verbose Rust output. Expect `x86_64-pc-windows-msvc`. If you have another host and want to keep its defaults, install the desired toolchain with `rustup toolchain install stable-x86_64-pc-windows-msvc`. For just this PowerShell session set `$env:RUSTUP_TOOLCHAIN = "stable-x86_64-pc-windows-msvc"`. Repeat the checks. If you rely on that session override, set it again in future sessions before compiling.

### W5. Download ULang and find the project root

Use a folder that your account owns. The following commands create a new checkout at `$HOME\ulang`. If that folder already exists, see [updates](#update-an-existing-installation) or supply a different unused destination in the clone command.

```powershell
Set-Location $HOME
git clone https://github.com/muhammad-ubaid1/ulang.git ulang
Set-Location .\ulang
Get-Location
Get-ChildItem
git rev-parse HEAD
```

Look for `Cargo.toml`, `Cargo.lock`, `src`, `docs` and `examples`. This is the repository root. Save the revision printed by Git if you need to reproduce your build. The `.git` folder can be hidden.

### W6. Build and identify the compiler

```powershell
cargo build --release --locked
Test-Path .\target\release\ulang.exe
.\target\release\ulang.exe --version
.\target\release\ulang.exe --help
```

Wait for Cargo to finish. Test-Path should print True. The version should be `ulang 0.1.0` for this candidate. The help output lists the supported commands. The leading `.\` tells PowerShell to use your checkout. If Cargo reports that link.exe or a Windows library is missing, revisit W3 and try a Developer PowerShell for Visual Studio.

### W7. Verify both execution paths

```powershell
.\target\release\ulang.exe check examples\learn\01_hello_world.ulg
.\target\release\ulang.exe interpret examples\learn\01_hello_world.ulg
.\target\release\ulang.exe run examples\learn\01_hello_world.ulg
.\target\release\ulang.exe build examples\learn\01_hello_world.ulg -o target\first.exe --release
.\target\first.exe
$LASTEXITCODE
```

Check and build are silent on success. Interpret, run and the standalone file each print `Hello, World!`. The last command should show 0. You have built two different executables. `ulang.exe` is the compiler. `first.exe` is your compiled ULang program.

### W8. Make the command available from other folders

First use `Get-Command ulang -All -ErrorAction SilentlyContinue` to see if another tool owns the name. To avoid changing any installed command you can follow [the isolated option](#isolated-installation). For a normal per-user installation run

```powershell
cargo install --path . --locked
Get-Command ulang -All
ulang --version
```

Cargo normally places `ulang.exe` in `$HOME\.cargo\bin`. A custom CARGO_HOME or CARGO_INSTALL_ROOT changes the location. Read Cargo's installation message for the exact path. If the command is missing, close and reopen PowerShell. To repair PATH for a default installation, search Start for **Edit environment variables for your account**. Edit the user Path, add the full path of the Cargo bin directory as a new entry, save and open a fresh window. Preserve all existing entries.

Return to `Set-Location "$HOME\ulang"` after reopening the terminal. Continue to [your first source file](#your-first-source-file).

## Linux x86-64

### L1. Open a terminal and identify the system

```sh
uname -m
cat /etc/os-release
pwd
```

Look for `x86_64`. Read the distribution name to select the right package manager. The main route below uses Debian or Ubuntu. Run Cargo and ULang as your regular user. Use administrator access only for operating-system packages.

### L2. Install the host toolchain

On Debian or Ubuntu run

```sh
sudo apt-get update
sudo apt-get install git build-essential curl ca-certificates
```

On Fedora the corresponding packages are available with

```sh
sudo dnf install git gcc glibc-devel binutils curl ca-certificates
```

Choose only the commands for your system. Other distributions need Git, a native C compiler driver, system development headers, a linker, TLS certificates and a downloader. Verify the tools before continuing.

```sh
git --version
cc --version
ld --version
curl --version
```

You should see a version for every tool. The native build path asks Rust to link a host executable. Missing development files often cause a build failure late in the process.

### L3. Install stable Rust for your account

If Rust is already installed, inspect `rustup show active-toolchain` and `rustc -Vv` first. For a new installation, follow the official [rustup instructions](https://rustup.rs/). One way to download and inspect the installer before running it is given below. Choose an unused directory name.

```sh
mkdir "$HOME/ulang-setup"
cd "$HOME/ulang-setup"
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs -o rustup-init.sh
less rustup-init.sh
```

Use `q` to leave less. If less is unavailable, inspect the file with a text editor. Once you are comfortable with the installer, run it as your normal user and select the default stable installation.

```sh
sh rustup-init.sh
. "$HOME/.cargo/env"
rustup show active-toolchain
rustc -Vv
cargo -V
```

The dot followed by a space loads Cargo's environment into the current shell. A fresh terminal normally loads it automatically. The expected Rust host for this guide is `x86_64-unknown-linux-gnu`. If you use custom Rustup directories, follow the setup instructions printed by the installer.

### L4. Clone the repository

```sh
cd "$HOME"
git clone https://github.com/muhammad-ubaid1/ulang.git ulang
cd ulang
pwd
ls
git rev-parse HEAD
```

The expected directory contains Cargo.toml, Cargo.lock, src, docs and examples. Keep a note of its path and the Git revision. All commands through L7 run here. If the destination exists, keep your old folder intact and follow [updates](#update-an-existing-installation) or choose another directory.

### L5. Build the compiler

```sh
cargo build --release --locked
ls -l target/release/ulang
./target/release/ulang --version
./target/release/ulang --help
```

Cargo reads the Rust package configuration and builds an optimized compiler. The lock option requires the committed dependency resolution. The output binary is `target/release/ulang`. Its current version is `ulang 0.1.0`. The leading `./` selects the file in this checkout.

### L6. Check, interpret, compile and execute

```sh
./target/release/ulang check examples/learn/01_hello_world.ulg
./target/release/ulang interpret examples/learn/01_hello_world.ulg
./target/release/ulang run examples/learn/01_hello_world.ulg
./target/release/ulang build examples/learn/01_hello_world.ulg -o target/first --release
./target/first
echo "$?"
```

Expect three greetings, one each from interpret, run and the saved binary. The final line is 0. Check only validates the program. Run compiles into a temporary directory. Build leaves a permanent executable at the selected path. A successful build can replace a previous output, so choose a separate path from your source file.

### L7. Install the command for your user

Check for a program of the same name with `command -v ulang`. If you want to keep an existing installation untouched, use [an isolated installation](#isolated-installation). Otherwise run

```sh
cargo install --path . --locked
command -v ulang
ulang --version
```

The usual executable is `$HOME/.cargo/bin/ulang`. If the command cannot be found, use `. "$HOME/.cargo/env"` when present, then start a new terminal. If you installed to a custom root, add that root's bin directory to your own shell PATH. Return with `cd "$HOME/ulang"` before following the lessons.

## Your first source file

### 1. Create a working copy

At the repository root, create a folder named `practice`. Use an unused file called `hello.ulg`. You can type the following into your editor and save as plain UTF-8 without a byte order mark.

```ulg
fn main() {
    print("Hello, World!")
}
```

Choose **All files** in a Save As dialog and check that the filename did not acquire a .txt extension. Use straight double quotes. The examples below create the same file from the shell. Choose either your editor or the relevant shell command. Shell redirection and Set-Content can overwrite a file, so use these only with a new practice file.

**Windows PowerShell**

```powershell
New-Item -ItemType Directory -Path practice
@'
fn main() {
    print("Hello, World!")
}
'@ | Set-Content -Encoding ascii practice\hello.ulg
Get-Content practice\hello.ulg
```

The sample uses only ASCII, which is valid UTF-8. For later examples containing other languages or emoji, use a UTF-8 editor. Older Windows PowerShell versions can add a BOM or use UTF-16 when writing text files.

**Linux shell**

```sh
mkdir practice
cat > practice/hello.ulg <<'ULG'
fn main() {
    print("Hello, World!")
}
ULG
cat practice/hello.ulg
```

### 2. Run the program you wrote

```text
ulang check practice/hello.ulg
ulang interpret practice/hello.ulg
ulang run practice/hello.ulg
```

The first command prints nothing on success. The other two each print one greeting. If you skipped the PATH installation, replace `ulang` with `./target/release/ulang` on Linux or `.\target\release\ulang.exe` in PowerShell when working at the repository root.

### 3. Make and test a change

Change World to your name, save, then run the interpreter again. If the old message appears, check the path you edited and the path in the command. The interpreter reads the specified file. Previously built binaries retain the code from their last build.

### 4. Create your first project

Use a fresh folder name. These commands work on both systems with an installed compiler.

```text
ulang new practice/demo
ulang check practice/demo
ulang test practice/demo
ulang run practice/demo
```

Test prints `ok test_example`. Run prints `Hello, ULang!`. Open `practice/demo/ULang.toml` to find the entry file and `practice/demo/src/main.ulg` to see the program and its test. Continue with [lesson 01](learn/01-first-program.md) or the [full reading path](tutorial.md).

## Check which compiler you are using

In a fresh terminal use `Get-Command ulang -All` on Windows or `type -a ulang` in Bash. Compare the resolved paths with the installation directory. Use `ulang --version` and `git rev-parse HEAD` from your checkout when reporting a problem. Development revisions can share a version string. The checkout revision identifies your source. An older executable elsewhere on PATH may have been built from a different revision.

## Isolated installation

When you want an independent test installation, use an unused directory under the checkout. It does not require a permanent PATH change.

```text
cargo install --path . --locked --root target/try-ulang
```

On Linux run `./target/try-ulang/bin/ulang --version` and `./target/try-ulang/bin/ulang run examples/learn/01_hello_world.ulg`. On Windows use `.\target\try-ulang\bin\ulang.exe --version` and `.\target\try-ulang\bin\ulang.exe run examples\learn\01_hello_world.ulg`. The native compiler still needs rustc and the linker on the host.

## Troubleshooting

| Symptom | Check | Corrective action |
|---|---|---|
| Git clone says the destination exists | Is this an earlier checkout? | Use a fresh folder or update the existing checkout after saving your work. |
| Cargo cannot find Cargo.toml | Check pwd or Get-Location. | Change to the folder containing the root Rust manifest. ULang.toml belongs to a ULang project. |
| cargo, rustc or ulang cannot be found | Inspect PATH in a newly opened terminal. | Complete the Rust installation and add the correct bin directory. Use the repository path to isolate a PATH problem. |
| link.exe or a Windows SDK library is missing | Inspect the installed C++ workload and SDK. | Modify the Build Tools installation, then reopen Developer PowerShell. |
| Linux reports cc or startup objects missing | Run `cc --version` and check system development packages. | Complete L2. Install the libc development files for your distribution. |
| Check works but run fails | Check `rustc -Vv` and the linker. | Build with an explicit output. Linux run also requires permission to execute temporary binaries. |
| Windows cannot replace a program | Check if the old copy is running. | Close it and use a writable output directory. Choose a new filename if necessary. |
| The first character is rejected | Inspect the source encoding, smart quotes and real extension. | Save as plain UTF-8 without BOM. Open the file with a text editor. |
| A program appears frozen while reading | Does it read until EOF? | Supply input through a pipe or send EOF as shown in [lesson 26](learn/06-io.md). |
| A source check reports E followed by digits | Read the indicated line and column. | Use the [error catalogue](errors.md) and fix the first error before checking again. |

## Update an existing installation

1. Save your source files and keep backups. From the checkout, run `git status --short`. If there are local changes, preserve them before updating. Do not discard a practice directory or overwrite your edits.
2. Record `git rev-parse HEAD`. In a clean checkout tracking the desired branch, use `git pull --ff-only`. If Git reports diverging history, stop and inspect it before merging anything.
3. Run `cargo build --release --locked`. Repeat the relevant W7 or L6 smoke test.
4. If you installed a user command, rerun `cargo install --path . --locked`. If Cargo considers the same version installed, first confirm the installation path and ownership, then use `cargo install --path . --locked --force` to replace that installation.
5. Re-run your project tests. Rebuild each native executable to include runtime fixes. Older binaries retain the previous implementation of file saves and program argument handling. Review the [changelog](../CHANGELOG.md).

## Remove an installation

For a Cargo user installation run `cargo uninstall ulang` with the same Cargo settings used at installation. For the isolated example use `cargo uninstall --root target/try-ulang ulang`. Neither command removes your checkout or application source. Keep a separate copy of your own projects before removing any working directory. Rust, Git and the system toolchain are shared with other software and can stay installed.

## Optional developer verification

Install Python 3.9 or later and the Rust components `rustup component add clippy rustfmt`. Use `python3 --version` on Linux or `python --version` in PowerShell. The current compiler supports `cargo build --offline --release --locked` once its toolchain is available. From the repository root run `python3 verify.py` on Linux or `python verify.py` on Windows. The [test guide](testing.md) describes the extended suite, temporary files and generated programs. This step takes considerably longer than running Hello World.
