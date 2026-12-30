# Helper for Windows x64

[User guide](../.github/README.md) · [Русский](../.github/README.ru.md) · [简体中文](README.zh-CN.md) · [Releases](https://github.com/Vanilla-SilQ-HD/Helper/releases)

The active Windows application lives here. The top-level `app/` directory contains the original C# source used for compatibility checks, translations and shared resources.

## Build and test

Use Rust via [rustup](https://rustup.rs/), the Visual Studio C++ build tools and the Windows SDK. The toolchain and components are pinned in [rust-toolchain.toml](rust-toolchain.toml). From this directory in PowerShell 7, run

```powershell
$env:RUSTFLAGS = '-C target-feature=+crt-static'
cargo build --locked --release -p asus-laptop-control --bin Helper
./tools/package.ps1
```

The Windows executable is `target/release/Helper.exe`. The packaging script verifies its Windows metadata and creates `Helper.exe`, `Helper-Windows-x64.zip` and `SHA256SUMS.txt` under `target/dist`. A portable copy can run from a writable folder. For an optional machine-wide installation, close existing copies first and run `./tools/app/install.ps1 -Source ./target/release/Helper.exe` as administrator. Use `-WhatIf` to preview it.

Run the checks from the same directory on Windows or Linux.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
python3 tools/app/lang/generate.py --check ..
```

Windows covers native window placement, integration logic and replacement of a temporary executable. Linux also runs the headless Slint preview suite. See [layout checks](docs/high-dpi.md) and [hardware differences](docs/differences.md). Passing tests do not establish device support on every ASUS model.

## Settings and migration

Helper follows the Windows display language by default. Right-click the tray icon and choose **Language** to switch languages without restarting. Choose **System Default** to follow Windows again. The selection is saved in the active profile.

Russian labels live in `tools/app/lang/russian.json`. Formatted native messages have an additional Russian literal in `t!` so Rust can check formatting at compile time. After changing these strings, run `python tools/app/lang/generate.py ..` from this directory. Use `--check` before `..` to verify the generated catalogs without rewriting them.

The app prefers `Helper.json` next to the executable, then `asus-laptop-control.json`, then `%APPDATA%\asus-laptop-control\settings.json`. Keep your portable configuration alongside Helper when moving to a new folder. The original G-Helper configuration can supply defaults for missing settings. The existing Rust startup task names and single-instance event remain compatible with older installations.

A previously installed `GHelper_Rust.exe` still checks the upstream repository. Switch to Helper manually once. The new app checks for stable releases when the panel opens, at most once per 12 hours while running. After confirmation it checks the exact asset URL, size and GitHub SHA-256 digest, replaces its executable and restarts. A declined version is remembered. Set `"skip_updates": true` in the active settings file while the app is closed to turn off checks.

## Releases

[GitHub Actions](../.github/workflows/build.yml) runs tests on Windows and Linux and builds a Windows artifact on pushes to `ghelper-rust`, pull requests and manual runs. A separate Linux job downloads the artifact, checks both SHA-256 sums, tests the ZIP and compares its executable byte for byte with the update file. These builds do not publish releases.

For a stable release, update the version in `Cargo.toml`, refresh `Cargo.lock`, review the changelog and dependency notices, and verify a successful build. Push a tag named `vMAJOR.MINOR.PATCH` matching the package version on the tested commit. A matching tag push in `Vanilla-SilQ-HD/Helper` publishes after both test jobs and the Windows packaging job pass. The release job compares the uploaded files with their GitHub digests before marking the draft as latest. Inspect a failed draft before retrying.

Only the standalone `Helper.exe` asset is used by the updater. Keep this name unchanged. SHA-256 verifies the downloaded bytes against the release metadata. The executable has no Authenticode signature.

## Layout

| Path | Contents |
| --- | --- |
| `crates/asus-planner` | Model rules, packets and the order of steps, without any I/O |
| `crates/asus-acpi` | Reads and writes through the ASUS ACPI driver, with rollback |
| `crates/asus-hid` | Windows HID access |
| `crates/asus-model`, `config-compat` | Model names and G-Helper's configuration |
| `tools/app` | The Windows program and its two interfaces, made with [Slint](https://slint.dev/) |
| `tools/probe` | Command-line tool that only reads and prints JSON |


## Credits

Helper is based on [medking82/g-helper](https://github.com/medking82/g-helper) at `rust-v0.295.4`, a Rust port of [seerge/g-helper](https://github.com/seerge/g-helper) at `ddece35f5cb3`. The port’s source comparison tool is in [tools/codegen](tools/codegen). See [LICENSE](LICENSE), [NOTICE](NOTICE) and [dependency notices](THIRD-PARTY-LICENSES.txt).
