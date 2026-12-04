# Batarya Yöneticisi

🇹🇷 **Türkçe** | [🇬🇧 English](README.en.md)

[![Platform](https://img.shields.io/badge/platform-macOS%20%7C%20Windows%2010%2F11-0f172a?style=flat-square)](#)
[![Lisans](https://img.shields.io/badge/lisans-MIT-16a34a?style=flat-square)](LICENSE)

**Batarya Yöneticisi**, bilgisayara bağlı **Bluetooth** cihazların (klavye, fare, kulaklık, trackpad, gamepad…) ve **dock/USB alıcı** ile bağlı kablosuz çevre birimlerinin (Logitech Unifying/Bolt vb.) pil yüzdelerini menü çubuğundan / sistem tepsisinden gösteren, macOS ve Windows için **tek kod tabanlı** (Tauri 2 · Rust + React/TypeScript) hafif bir uygulamadır. Sürüm: 0.1.0

## Özellikler

- **Cihaz listesi**: ad, tür simgesi, bağlantı (Bluetooth / Dock-USB / Dahili), pil %, şarj durumu ve son güncelleme.
- **Dürüst veri**: pil bilgisi vermeyen cihaz «Desteklenmiyor» görünür; hiçbir değer uydurulmaz.
- **Düşük pil bildirimi**: varsayılan %20, Ayarlar'dan değiştirilebilir; aynı cihaz için tekrarlayan bildirim göndermez.
- **Simgede en düşük pil**: macOS'ta menü çubuğu başlığı, Windows'ta dinamik tepsi simgesi (ayarlanabilir).
- **Yenileme aralığı** ayarı (30 sn – 10 dk).
- **Sade açılır pencere**: içeriğe göre boyutlanır; liste hemen görünür, okuma arka planda yapılır.
- **Komut satırı**: `--probe` (yalnız okur), `--self-test`, `--help`.
- **Türkçe / English** arayüz ve 10 tema. Dil ve «girişte başlat» yalnızca **Ayarlar**'dadır.
- **Yalnız okuma**: cihazlara veya sistem ayarlarına yazmaz.

## Veri Kaynakları

| Platform | Kaynak | Kapsam |
|---|---|---|
| macOS | IOKit güç kaynakları (`IOPSCopyPowerSourcesByType`, `pmset -g accps` ile aynı veri) | Magic Keyboard/Mouse/Trackpad, Logitech MX (BLE), AirPods/kulaklıklar, oyun kolları, bu Mac'in pili |
| macOS | `system_profiler SPBluetoothDataType -json` | IOKit'te görünmeyen bağlı cihazlar («Desteklenmiyor»), AirPods sol/sağ/kutu alanları |
| Windows | PnP `DEVPKEY_Bluetooth_Battery` (`{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2`) | Bluetooth Classic ve BLE (GATT Battery Service) cihazları |
| Windows | `Win32_Battery` | Bu bilgisayarın pili |
| macOS + Windows | Logitech HID++ 2.0 (hidapi) | Unifying / Bolt / Lightspeed alıcılarına bağlı cihazlar (UNIFIED_BATTERY 0x1004, BATTERY_STATUS 0x1000) |

## Kurulum ve Derleme

Gereksinimler: Node.js 20+, Rust (stable), macOS 11+ veya Windows 10/11.

```bash
npm install
npm run tauri build -- --bundles app      # macOS: .app
npm run tauri build                       # Windows: .msi / .exe
```

```bash
"Batarya Yöneticisi.app/Contents/MacOS/batarya-yoneticisi" --probe
```

## Durum ve Sınırlar

- macOS tarafı gerçek cihazlarla doğrulandı (MX Keys S, MX Master 3S, QCY AilyPods, dahili pil).
- Windows ve Logitech HID++ kodu gerçek donanımla sınanmadı; Windows kodu yalnızca tür denetiminden geçti, paket ayrıştırma birim testleriyle doğrulandı.
- HID++ ile yalnızca yüzde bildiren pil özellikleri okunur; yalnız voltaj bildiren cihazlar «Desteklenmiyor» görünür.

## Lisans

MIT — bkz. [LICENSE](LICENSE) ve [Kullanım Sözleşmesi](KULLANIM-SOZLESMESI.md). © 2026 Tarus
