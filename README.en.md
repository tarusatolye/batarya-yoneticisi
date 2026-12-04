# Batarya Yöneticisi (Battery Manager)

[🇹🇷 Türkçe](README.md) | 🇬🇧 **English**

[![Platform](https://img.shields.io/badge/platform-macOS%20%7C%20Windows%2010%2F11-0f172a?style=flat-square)](#)
[![License](https://img.shields.io/badge/license-MIT-16a34a?style=flat-square)](LICENSE)

**Batarya Yöneticisi** is a lightweight, **single-codebase** (Tauri 2 · Rust + React/TypeScript) tray / menu bar app for macOS and Windows that shows battery levels of connected **Bluetooth** devices (keyboards, mice, headsets, trackpads, gamepads…) and wireless peripherals attached through a **dock/USB receiver** (Logitech Unifying/Bolt etc.). Version: 0.1.0

## Features

- **Device list**: name, type icon, connection (Bluetooth / Dock-USB / Built-in), battery %, charging state, last update.
- **Honest data**: devices that do not report a battery are shown as "Not supported"; no value is ever invented.
- **Low battery notification**: default 20%, adjustable; no repeated notifications for the same device.
- **Lowest battery on the icon**: menu bar title on macOS, dynamic tray icon on Windows (optional).
- **Refresh interval** setting (30 s – 10 min).
- **Minimal popup**: sized to its content; the list shows instantly while reads run in the background.
- **CLI**: `--probe` (read-only), `--self-test`, `--help`.
- **Turkish / English** UI and 10 themes. Language and "launch at login" live only in **Settings**.
- **Read-only**: never writes to devices or system settings.

## Data sources

| Platform | Source | Coverage |
|---|---|---|
| macOS | IOKit power sources (`IOPSCopyPowerSourcesByType`, same data as `pmset -g accps`) | Magic Keyboard/Mouse/Trackpad, Logitech MX (BLE), AirPods/headsets, gamepads, this Mac's battery |
| macOS | `system_profiler SPBluetoothDataType -json` | Connected devices missing from IOKit ("Not supported"), AirPods left/right/case |
| Windows | PnP `DEVPKEY_Bluetooth_Battery` (`{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2`) | Bluetooth Classic and BLE (GATT Battery Service) devices |
| Windows | `Win32_Battery` | This computer's battery |
| macOS + Windows | Logitech HID++ 2.0 (hidapi) | Devices behind Unifying / Bolt / Lightspeed receivers (UNIFIED_BATTERY 0x1004, BATTERY_STATUS 0x1000) |

## Build

Requirements: Node.js 20+, Rust (stable), macOS 11+ or Windows 10/11.

```bash
npm install
npm run tauri build -- --bundles app      # macOS: .app
npm run tauri build                       # Windows: .msi / .exe
```

## Status and limits

- The macOS side was verified with real devices (MX Keys S, MX Master 3S, QCY AilyPods, built-in battery).
- Windows and Logitech HID++ code has not been tested on real hardware; the Windows code only passed a type check and packet parsing is covered by unit tests.
- HID++ only reads battery features that report a percentage; voltage-only devices appear as "Not supported".

## License

MIT — see [LICENSE](LICENSE). © 2026 Tarus
