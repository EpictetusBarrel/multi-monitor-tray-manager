# Multi-monitor Tray Manager

![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-blue) ![Tauri](https://img.shields.io/badge/Tauri-v2-orange) ![Build Status](https://github.com/EpictetusBarrel/multi-monitor-tray-manager/actions/workflows/release.yml/badge.svg) ![Tests](https://github.com/EpictetusBarrel/multi-monitor-tray-manager/actions/workflows/test.yml/badge.svg) ![License](https://img.shields.io/badge/license-MIT-green)
![GitHub release (latest by date)](https://img.shields.io/github/v/release/EpictetusBarrel/multi-monitor-tray-manager) ![GitHub all releases](https://img.shields.io/github/downloads/EpictetusBarrel/multi-monitor-tray-manager/total) ![GitHub issues](https://img.shields.io/github/issues/EpictetusBarrel/multi-monitor-tray-manager) ![GitHub last commit](https://img.shields.io/github/last-commit/EpictetusBarrel/multi-monitor-tray-manager)

A lightweight Windows tray utility that lets you switch your primary monitor with a single click. Perfect for gamers, streamers, and anyone tired of digging through Windows settings.

![Tray Icon](docs/images/banner.png)

## ✨ Features

- **One-click primary monitor switching** – just click the tray icon and pick your display.
- **Auto start on boot** – configure the app to launch automatically with Windows.
- **CLI Support** – control monitors via command line (perfect for Stream Deck integration).
- **System tray integration** – always accessible, never intrusive.
- **Native Windows API** – fast, reliable, and no extra dependencies.
- **Clean, modern UI** – built with SolidJS, simple and intuitive.
- **Privacy-first** – no logs, no tracking, no data collection of any kind.
- **Lightweight & efficient** – minimal memory usage and near-zero CPU impact.

## 🚀 Installation

### Download the Pre-built Release

1. Head to the [Releases page](https://github.com/EpictetusBarrel/multi-monitor-tray-manager/releases).
2. Grab the latest installer or portable `.exe`.
3. Run the installer (or the portable executable).
4. That's it! The app will appear in your system tray.

### Build from Source

**Prerequisites:**

- [Rust](https://rustup.rs/) (latest stable)
- [Node.js](https://nodejs.org/) (20+)
- [pnpm](https://pnpm.io/) (9+)

```bash
# Clone the repository
git clone https://github.com/EpictetusBarrel/multi-monitor-tray-manager.git
cd multi-monitor-tray-manager

# Install frontend dependencies
pnpm install

# Build the app
pnpm tauri:build

# The installer lands in: src-tauri/target/release/bundle (msi or nsis)
# The portable version lands in src-tauri/target/releases/
```

## 💡 Usage

### Basic Usage

1. **Launch** the app – it starts minimized to the tray.
2. **Click the tray icon** – a popup shows all connected monitors.
3. **Click a monitor** – it becomes your primary display instantly (a quick flicker is normal).
4. **Done!** The primary monitor is highlighted with blue border around it.

### Keyboard Shortcuts & Refreshing

- **Click tray icon** toggles the popup.
- **Refresh** button updates the monitor list if you connect/disconnect a display.

## ⌨️ CLI Usage

Multi-monitor Tray Manager supports command-line arguments, making it easy to integrate with tools like Stream Deck or AutoHotkey.

```bash
# List all connected monitors (JSON output)
MultiMonitorTrayManager.exe --list-monitors

# Set a specific monitor as primary (use ID from list)
MultiMonitorTrayManager.exe --set-primary "\\.\DISPLAY1"

# Show help
MultiMonitorTrayManager.exe --help
```

## 🛠 How It Works

Under the hood, Multi-monitor Tray Manager uses Windows APIs (`EnumDisplayDevicesW`, `EnumDisplaySettingsW`, `ChangeDisplaySettingsExW`) to enumerate and reconfigure displays. When you pick a new primary, it recalculates coordinates so that the new primary sits at (0,0) while preserving relative positions – crucial for complex multi‑monitor setups.

### Stack

- [SolidJS](https://www.solidjs.com/)
- TypeScript
- Vite
- [displayz](https://github.com/michidk/displayz)
- Rust
- [Tauri](https://tauri.app/)

## 🔧 Troubleshooting

| Issue                                                   | Likely Fix                                                                 |
| ------------------------------------------------------- | -------------------------------------------------------------------------- |
| Monitor switch doesn't work                             | Check Windows Display Settings, try manually switching first, restart app. |
| Monitor names are generic (e.g., "Generic PnP Monitor") | Normal – resolution is shown to help identify.                             |
| App won't start                                         | Ensure Windows 10/11, check antivirus.                                     |

## 🔒 Security & Privacy

- **No telemetry, no data collection, no network calls.**
- Native backend only uses Windows display APIs.

## 📝 Known Limitations

- Windows only.
- Monitor list doesn't auto‑refresh on display changes (click **Refresh**).

## 🗺 Roadmap

Potential future enhancements:

- Auto‑refresh on display change events.
- Better monitor names.
- Visual monitor layout preview.
- Global hotkeys.

## 🏗 Building & Development

```bash
# Development mode with hot reload
pnpm tauri:dev

# Production build
pnpm tauri:build
```

See [TESTING.md](./TESTING.md) for how to test the application.

## 🤝 Contributing

We welcome contributions! Please read [CONTRIBUTING.md](./CONTRIBUTING.md) for details on our code of conduct, development setup, and the pull request process.

## 📄 License

This project is licensed under the MIT License – see the [LICENSE](LICENSE) file for details.

## ❓ Support

- **Bug reports & feature requests:** [GitHub Issues](https://github.com/EpictetusBarrel/multi-monitor-tray-manager/issues)
- **Questions & discussions:** [GitHub Discussions](https://github.com/EpictetusBarrel/multi-monitor-tray-manager/discussions)

---

**♥️If Multi-monitor Tray Manager saves you time, consider giving the repo a ⭐!**
