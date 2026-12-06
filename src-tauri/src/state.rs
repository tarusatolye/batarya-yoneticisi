//! Ayar modeli ve JSON kalıcılığı.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub language: String,
    pub theme: String,
    pub start_at_login: bool,
    /// Düşük pil eşiği (%)
    pub low_threshold: u8,
    pub notify_low: bool,
    /// Tepsi simgeleri: "none" (yalnız uygulama simgesi, varsayılan) | "each" (her cihaz için ayrı simge)
    pub tray_mode: String,
    /// Yenileme aralığı (saniye)
    pub refresh_seconds: u32,
    /// Bu bilgisayarın kendi pilini de listele
    pub show_internal: bool,
    /// Açılışta ve günde bir otomatik güncelleme denetimi (kullanıcı kapatabilir).
    pub auto_update_check: bool,
    /// Son otomatik denetimin zamanı (ms, Unix); 0 = hiç.
    pub last_update_check: u64,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            language: "tr".into(),
            theme: "system".into(),
            start_at_login: false,
            low_threshold: 20,
            notify_low: true,
            tray_mode: "none".into(),
            refresh_seconds: 60,
            show_internal: true,
            auto_update_check: true,
            last_update_check: 0,
        }
    }
}

impl Settings {
    /// Geçersiz değerleri makul aralığa çeker.
    pub fn sanitized(mut self) -> Self {
        self.low_threshold = self.low_threshold.clamp(1, 90);
        self.refresh_seconds = self.refresh_seconds.clamp(15, 3600);
        if self.tray_mode != "each" {
            self.tray_mode = "none".into();
        }
        if self.language != "en" {
            self.language = "tr".into();
        }
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub settings: Settings,
}

/// Windows'ta `portable.flag` exe yanındaysa veriler exe yanındaki `data` klasöründe tutulur.
pub fn is_portable() -> bool {
    #[cfg(target_os = "windows")]
    {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                return dir.join("portable.flag").exists();
            }
        }
    }
    false
}

pub fn config_path() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if is_portable() {
            if let Ok(exe) = std::env::current_exe() {
                if let Some(dir) = exe.parent() {
                    return dir.join("data").join("config.json");
                }
            }
        }
        if let Ok(appdata) = std::env::var("APPDATA") {
            return PathBuf::from(appdata).join("BataryaYoneticisi").join("config.json");
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("BataryaYoneticisi")
                .join("config.json");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join(".config").join("batarya-yoneticisi").join("config.json");
    }
    PathBuf::from("batarya-yoneticisi-config.json")
}

pub fn load_config() -> Config {
    if let Ok(raw) = fs::read_to_string(config_path()) {
        if let Ok(mut cfg) = serde_json::from_str::<Config>(&raw) {
            cfg.settings = cfg.settings.sanitized();
            return cfg;
        }
    }
    Config::default()
}

pub fn save_config(cfg: &Config) {
    let path = config_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(cfg) {
        let tmp = path.with_extension("json.tmp");
        if fs::write(&tmp, json).is_ok() {
            let _ = fs::rename(&tmp, &path);
        }
    }
}
