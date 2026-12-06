# LuxTray

**644 KB native Windows tray brightness controller written in pure Rust.** Controls external monitors via **DDC/CI**, internal laptop panels via **WMI**, and dims below 0% with software gamma — with zero Electron or .NET overhead (~2.3 MB private memory).

**644 KB 纯 Rust 编写的轻量 Windows 托盘亮度工具。** 外接显示器走 **DDC/CI**，笔记本内屏走 **WMI**，低于 0% 自动衔接软件压暗；无 Electron 或 .NET 运行时依赖，后台私有内存仅约 2.3 MB。

![LuxTray Light and Dark Flyout](assets/preview.png)

## Highlights · 核心特性

- **Native & Tiny · 原生极轻量**: Single ~644 KB executable (`luxtray.exe`), zero runtime dependencies, flicker-free double-buffered Win32 popup following Windows 11 Light/Dark theme.
- **Unified Multi-Display Control · 多屏统一调节**: Adjust every monitor together or individually via **DDC/CI** (external displays) and **WMI** (laptop panels).
- **Sub-Zero Software Dimming · 低于 0% 软件压暗**: Keep sliding past `0%` down to `-50%` to apply smooth gamma dimming when hardware minimum is still too bright at night.
- **Wake & OSD Sync · 唤醒恢复与硬件同步**: Automatically restores saved brightness after sleep/display wake and syncs with physical monitor OSD changes.
- **Scriptable CLI · 命令行可脚本化**: Integrate brightness presets into hotkeys, batch scripts, or task schedulers.

## Download · 下载

Latest release: <https://github.com/Hongz-return/LuxTray/releases/latest>

- `LuxTray.exe` — Single-file portable binary, copy and run
- `LuxTray-<version>-portable.zip` — Portable archive
- `LuxTray-<version>-setup.exe` — Windows installer

> Note: Unsigned binaries may trigger Windows SmartScreen ("More info → Run anyway"). See [SECURITY.md](SECURITY.md).

## Usage & Shortcuts · 使用与快捷键

| Action / Shortcut | Effect |
| --- | --- |
| Left-click tray icon | Toggle brightness flyout |
| Right-click tray icon | Rescan displays, autostart, hotkeys, exit |
| Scroll wheel on flyout | Fine-tune all monitors |
| `Ctrl + Alt + ↑ / ↓` | Increase / decrease all displays by 5% |

- **Autostart (开机启动)**: Uses `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\LuxTray` only, shared between installer and tray menu.
- **Config & Logs (配置与日志)**: `%APPDATA%\LuxTray\config.json` (atomic writes; corrupted JSON is backed up as `config.json.bak.<ts>`). Panics write `%APPDATA%\LuxTray\panic.log`.
- **External Monitors**: Enable **DDC/CI** in your monitor's OSD menu (some HDMI hubs/KVM switches block DDC/CI).

## CLI · 命令行

```text
luxtray                     Start tray app (or open flyout if running)
luxtray list                List detected monitors and current levels
luxtray set 50              Set all displays to 50%
luxtray set 70 --monitor 1  Set display #1 to 70%
luxtray offset -10          Decrease all displays by 10%
luxtray offset 5 --monitor 2
```

## Build & Package · 本地构建与打包

Requires Rust `1.85+` (MSRV).

```powershell
cargo test
cargo build --release
powershell -ExecutionPolicy Bypass -File .\scripts\package.ps1
```

Outputs in `dist\`: `LuxTray.exe`, `LuxTray-<version>-portable.zip`, and `LuxTray-<version>-setup.exe` (with [Inno Setup 6](https://jrsoftware.org/isinfo.php)).

## Docs · 文档

- [CHANGELOG](CHANGELOG.md)
- [CONTRIBUTING](CONTRIBUTING.md)
- [SECURITY](SECURITY.md)
