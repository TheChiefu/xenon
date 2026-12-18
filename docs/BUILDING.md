# Building Server

Requires Rust 1.85 or newer (edition 2024), installed with [rustup](https://rustup.rs).
System package managers may provide an older version.

SQLite and the TLS library are compiled from source, so a C compiler and cmake
are also needed.

## Linux

```bash
# Arch
sudo pacman -S base-devel cmake

# Debian and Ubuntu
sudo apt install build-essential cmake

# Fedora and RHEL
sudo dnf install gcc gcc-c++ make cmake

# openSUSE
sudo zypper install gcc gcc-c++ make cmake
```

## macOS

```bash
xcode-select --install
brew install cmake
```

## Windows

```powershell
winget install Microsoft.VisualStudio.2022.BuildTools --override "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
winget install Kitware.CMake
winget install NASM.NASM
```

## Features

Each service is a feature, and none are enabled by default:

| Feature | Service |
|-|-|
| `push` | Web push notifications |
| `links` | Xbox and Steam account linking |
| `rtc` | Voice calls |
| `full` | All of the above |

## Build

From `crates/server`, choosing the features to include:
```bash
# No services
cargo build --release

# Selected services, comma separated
cargo build --release --features rtc,links

# All services
cargo build --release --features full
```

The binary is written to `target/release/xenon` at the repository root
(`xenon.exe` on Windows).

## TypeScript Bindings

The API types in `crates/types` can be exported as TypeScript for clients. From
`crates/types`:
```bash
cargo bindings
```

The files are written to `crates/types/bindings`, which is not tracked.
