<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/readme/afis-koyu.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/readme/afis-acik.svg">
  <img alt="tarus Batarya Yöneticisi — macOS ve Windows" src="docs/readme/afis-koyu.svg" width="100%">
</picture>

<p align="center">
  <a href="LICENSE"><img alt="Lisans: MIT" src="https://img.shields.io/github/license/tarusatolye/batarya-yoneticisi?style=flat-square&color=c8b89a&labelColor=0c0b0a&label=lisans"></a>
  <img alt="Platform: macOS ve Windows" src="https://img.shields.io/badge/platform-macOS%20%C2%B7%20Windows-c8b89a?style=flat-square&labelColor=0c0b0a">
  <a href="https://github.com/tarusatolye/batarya-yoneticisi/releases/latest"><img alt="Son sürüm" src="https://img.shields.io/github/v/release/tarusatolye/batarya-yoneticisi?style=flat-square&color=c8b89a&labelColor=0c0b0a&label=s%C3%BCr%C3%BCm"></a>
</p>

**Batarya Yöneticisi**, bilgisayara bağlı Bluetooth cihazların (klavye, fare, kulaklık, trackpad, gamepad…) ve dock/USB alıcıyla bağlı kablosuz çevre birimlerinin (Logitech Unifying/Bolt vb.) pil yüzdelerini menü çubuğundan ya da sistem tepsisinden gösteren, macOS ve Windows için tek kod tabanlı (Tauri 2 · Rust + React/TypeScript) hafif bir uygulamadır.

<table>
  <tr>
    <td width="32%"><img src="docs/readme/ekran-ana.png" alt="Açılır pencere: cihazlar ve pil yüzdeleri"></td>
    <td width="68%"><img src="docs/readme/ekran-ayarlar.png" alt="Ayarlar: dil, tema, bildirim ve yenileme"></td>
  </tr>
  <tr>
    <td align="center"><sub><b>01</b> · AÇILIR PENCERE</sub></td>
    <td align="center"><sub><b>02</b> · AYARLAR</sub></td>
  </tr>
</table>

### ◢ Ne yapar

- **Cihaz listesi:** ad, tür simgesi, bağlantı (Bluetooth / Dock-USB / Dahili), pil yüzdesi, şarj durumu ve son güncelleme.
- **Dürüst veri:** pil bilgisi vermeyen cihaz «Desteklenmiyor» görünür; hiçbir değer uydurulmaz.
- **Düşük pil bildirimi:** varsayılan %20, Ayarlar'dan değiştirilebilir; aynı cihaz için tekrar bildirim göndermez.
- **Simgede en düşük pil:** macOS'ta menü çubuğu başlığı, Windows'ta dinamik tepsi simgesi (ayarlanabilir).
- **Yenileme aralığı:** 30 sn – 10 dk arasında ayarlanır.
- **Sade açılır pencere:** içeriğe göre boyutlanır; liste hemen görünür, okuma arka planda yapılır.
- **Türkçe / English arayüz:** 10 tema. Dil ve «girişte başlat» yalnızca Ayarlar'dadır.
- **Yalnız okuma:** cihazlara veya sistem ayarlarına yazmaz.

### ◢ Kurulum

[**Son sürümü indir →**](https://github.com/tarusatolye/batarya-yoneticisi/releases/latest)

- **macOS:** indirdiğiniz paketi açıp uygulamayı *Uygulamalar* klasörüne sürükleyin. İmzasız bir sürümde Gatekeeper uyarı verirse uygulamaya sağ tıklayıp «Aç»ı seçin.
- **Windows:** kurulum dosyasını çalıştırın. İmzasız bir sürümde SmartScreen uyarı verirse «Ek bilgi → Yine de çalıştır»ı seçin.

Uygulama içi «Güncellemeleri Denetle» yoktur; güncellemek için yeni sürümü indirip kurun. Sürümler `A.B.C` biçimindedir ve [Releases](https://github.com/tarusatolye/batarya-yoneticisi/releases) sayfasında yayımlanır.

### ◢ Komut satırı

```bash
"Batarya Yöneticisi.app/Contents/MacOS/batarya-yoneticisi" --help
"Batarya Yöneticisi.app/Contents/MacOS/batarya-yoneticisi" --probe
"Batarya Yöneticisi.app/Contents/MacOS/batarya-yoneticisi" --probe --json
"Batarya Yöneticisi.app/Contents/MacOS/batarya-yoneticisi" --self-test
```

| Seçenek | Açıklama |
|---|---|
| `--help` | Kullanımı yazar. |
| `--probe` | Bağlı cihazları ve pil yüzdelerini listeler; yalnız okur. `--json` ile çıktı JSON olur. |
| `--self-test` | İç denetimleri çalıştırır. |

<details>
<summary><b>Kaynaktan derleme</b></summary>

Node.js 20 ya da üstü, Rust (stable) ve macOS 11+ ya da Windows 10/11 gerekir.

```bash
npm install
npm run tauri build -- --bundles app      # macOS: .app
npm run tauri build                       # Windows: .msi / .exe
```

</details>

### ◢ Notlar ve sınırlar

- Veri kaynakları: macOS'ta IOKit güç kaynakları ve `system_profiler SPBluetoothDataType`; Windows'ta PnP `DEVPKEY_Bluetooth_Battery` ve `Win32_Battery`; her iki sistemde Logitech HID++ 2.0 (Unifying / Bolt / Lightspeed alıcıları).
- macOS tarafı gerçek cihazlarla doğrulandı (MX Keys S, MX Master 3S, QCY AilyPods, dahili pil).
- Windows ve Logitech HID++ kodu gerçek donanımla sınanmadı; Windows kodu yalnız tür denetiminden geçti, paket ayrıştırma birim testleriyle doğrulandı.
- HID++ ile yalnızca yüzde bildiren pil özellikleri okunur; yalnız voltaj bildiren cihazlar «Desteklenmiyor» görünür.

### ◢ Lisans ve atıf

[MIT](LICENSE) © 2026 Tarus. Kullanım koşulları ve sorumluluk reddi: [KULLANIM-SOZLESMESI.md](KULLANIM-SOZLESMESI.md).

---

<details>
<summary><b>English</b></summary>

**Batarya Yöneticisi** (Battery Manager) is a lightweight, single-codebase (Tauri 2 · Rust + React/TypeScript) app for macOS and Windows. It shows the battery levels of connected Bluetooth devices (keyboards, mice, headphones, trackpads, gamepads…) and of wireless peripherals on a dock or USB receiver (Logitech Unifying/Bolt etc.) in the menu bar or system tray, with low-battery notifications. It is read-only and never makes up a value. Get it from [Releases](https://github.com/tarusatolye/batarya-yoneticisi/releases/latest). MIT licensed.

</details>

<p align="center"><sub><a href="https://tarus.tr">tarus.tr</a> · <a href="mailto:bilgi@tarus.tr">bilgi@tarus.tr</a> · PAFTA 07 · PİL · ÇARŞAMBA, SAMSUN</sub></p>
