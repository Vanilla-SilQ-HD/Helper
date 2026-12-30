# Helper

[Русский](README.ru.md) · [简体中文](README.zh-CN.md) · [Windows builds](https://github.com/Vanilla-SilQ-HD/Helper/actions/workflows/build.yml) · [Releases](https://github.com/Vanilla-SilQ-HD/Helper/releases)

Helper is a portable Windows x64 app for managing ASUS laptops. Switch between power profiles, adjust fan curves and charge limits, or check temperatures from the system tray. It runs as a single Rust executable.

<p align="center">
  <img src="../rust/docs/images/panel.png" width="36%" alt="Helper tray panel with a custom performance profile">
  <img src="../rust/docs/images/fans.png" width="62%" alt="Fan curve, power limits and GPU controls">
</p>

The panel and its attached windows use the current monitor’s work area. Long profile names move into a list, readings wrap and crowded controls stack or scroll. [See the layout checks](../rust/docs/high-dpi.md).

## Get started

1. Download `Helper-Windows-x64.zip` from [Releases](https://github.com/Vanilla-SilQ-HD/Helper/releases). For a test build, open a successful [Helper workflow](https://github.com/Vanilla-SilQ-HD/Helper/actions/workflows/build.yml) and download the Windows artifact while signed in to GitHub.
2. Extract the portable ZIP to a writable folder. Quit G-Helper and GHelper_Rust from the tray.
3. Start `Helper.exe`. The app uses your existing Rust settings. Keep any portable configuration next to the executable.

> [!IMPORTANT]
> Helper can apply saved power, GPU and fan settings at startup. Hardware support varies by model. The ASUS System Control Interface driver is needed for firmware access. Builds are unsigned. Back up profiles before testing.

## Moving from GHelper_Rust

The first move to Helper is manual. The old executable checks a different repository. Helper reads profiles from `%APPDATA%\asus-laptop-control` and also understands the original portable file `asus-laptop-control.json`. A local `Helper.json` takes priority.

Helper offers newer stable releases from **Vanilla-SilQ-HD/Helper**. It checks the asset name, download URL, size and SHA-256 digest before replacing the program. Updates require confirmation. [Settings and update details](../rust/README.md).

<details>
<summary>Settings and sensor readings</summary>

<p>
  <img src="../rust/docs/images/settings.png" width="49%" alt="Keyboard lighting and Windows settings">
  <img src="../rust/docs/images/readings.png" width="49%" alt="Device information, sensor readings and change history">
</p>
The screenshots use simulated TUF Gaming F15 data, including an example custom profile.

</details>

## Development and credits

The active branch is `ghelper-rust`. [Build and test Helper](../rust/README.md) · [Changelog](../rust/CHANGELOG.md) · [Model-specific differences](../rust/docs/differences.md)

Helper is an independent fork of [medking82’s Rust port](https://github.com/medking82/g-helper) of [G-Helper by seerge](https://github.com/seerge/g-helper). It is unaffiliated with ASUS and the upstream maintainers. Distributed under [GPL-3.0](../rust/LICENSE). See [NOTICE](../rust/NOTICE) and [third-party licenses](../rust/THIRD-PARTY-LICENSES.txt).
