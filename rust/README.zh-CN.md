# Helper

[English](README.md) · [Windows 构建](https://github.com/Vanilla-SilQ-HD/Helper/actions/workflows/build.yml) · [正式版本](https://github.com/Vanilla-SilQ-HD/Helper/releases)

Helper 是适用于华硕笔记本电脑的 Windows x64 应用，使用 Rust 编写。可在托盘面板切换性能模式、调节风扇和充电上限、查看温度。窗口会根据当前显示器的工作区和缩放比例调整布局。

<p align="center">
  <img src="docs/images/panel.png" width="36%" alt="托盘面板">
  <img src="docs/images/fans.png" width="62%" alt="风扇曲线和功耗设置">
</p>

## 编译

安装 rustup、Visual Studio C++ 生成工具和 Windows SDK 后，在本目录使用 PowerShell 7 运行以下命令。

```powershell
$env:RUSTFLAGS = '-C target-feature=+crt-static'
cargo build --locked --release -p asus-laptop-control --bin Helper
./tools/package.ps1
```

程序位于 `target/release/Helper.exe`，压缩包和校验文件位于 `target/dist`。运行 `cargo test --workspace --locked` 可以执行测试。

## 安装和更新

从[发布页面](https://github.com/Vanilla-SilQ-HD/Helper/releases)下载 `Helper-Windows-x64.zip`，或登录 GitHub 后从成功的构建任务下载测试包。解压到可写入的目录，先退出 G-Helper 和 GHelper_Rust，再运行 `Helper.exe`。程序没有数字签名，Windows 可能提示警告。

程序可能会在启动时应用已保存的电源、风扇和显卡设置。请先备份配置。具体功能取决于机型，写入固件需要 ASUS System Control Interface 驱动程序。

Helper 继续使用 `%APPDATA%\asus-laptop-control` 中的设置。如果程序旁边有便携配置，会优先读取 `Helper.json`，再读取 `asus-laptop-control.json`。第一次从 GHelper_Rust 切换到 Helper 需要手动下载。之后 Helper 会检查本仓库的正式版本，询问是否安装并验证文件的 SHA-256 摘要。

[源代码和编译步骤](README.md) · [更新记录](CHANGELOG.md) · [许可证](LICENSE)

本项目基于 [medking82 的 Rust 移植版](https://github.com/medking82/g-helper) 和 [seerge 的 G-Helper](https://github.com/seerge/g-helper)，由独立开发者维护。有关原作者和组件的说明见 [NOTICE](NOTICE)。
