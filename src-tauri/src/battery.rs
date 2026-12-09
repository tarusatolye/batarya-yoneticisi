//! Cihaz modeli, sınıflandırma, birleştirme ve tarama.

use serde::Serialize;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    /// Kararlı kimlik (kaynak + adres/ad)
    pub id: String,
    pub name: String,
    /// keyboard | mouse | trackpad | headset | gamepad | computer | other
    pub kind: String,
    /// bluetooth | dock | internal
    pub connection: String,
    /// Pil yüzdesi; bilinmiyorsa None (sahte değer yazılmaz)
    pub percent: Option<u8>,
    pub charging: Option<bool>,
    /// false: cihaz bağlı ama pil bilgisi alınamıyor («desteklenmiyor»)
    pub supported: bool,
    /// left | right | case | None (AirPods vb.)
    pub part: Option<String>,
    /// Kısa teknik not (ör. neden desteklenmiyor)
    pub detail: Option<String>,
    /// Verinin geldiği kaynak (probe çıktısı için)
    pub source: String,
    /// Unix saniye
    pub updated_at: u64,
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

impl Device {
    pub fn new(id: impl Into<String>, name: impl Into<String>, kind: &str, connection: &str, source: &str) -> Self {
        Device {
            id: id.into(),
            name: name.into(),
            kind: kind.into(),
            connection: connection.into(),
            percent: None,
            charging: None,
            supported: true,
            part: None,
            detail: None,
            source: source.into(),
            updated_at: now(),
        }
    }
}

/// Apple "Accessory Category" / system_profiler minorType / ad ipuçlarından tür çıkarır.
pub fn classify(category: &str, name: &str) -> &'static str {
    let c = category.to_lowercase();
    let n = name.to_lowercase();
    let has = |s: &str| c.contains(s) || n.contains(s);
    if has("trackpad") { "trackpad" }
    else if has("keyboard") || has("klavye") || has("keys") { "keyboard" }
    else if has("mouse") || has("master") || has("mx anywhere") || has("trackball") { "mouse" }
    else if has("headset") || has("headphone") || has("earbud") || has("airpods") || has("pods") || has("buds") || has("speaker") { "headset" }
    else if has("gamepad") || has("game controller") || has("controller") || has("dualsense") || has("dualshock") || has("joy-con") { "gamepad" }
    else { "other" }
}

pub fn part_from(s: &str) -> Option<String> {
    let l = s.to_lowercase();
    if l.contains("left") { Some("left".into()) }
    else if l.contains("right") { Some("right".into()) }
    else if l.contains("case") { Some("case".into()) }
    else { None }
}

/// Bluetooth profil son eklerini ("Hands-Free HD", "Hands-Free AG Audio", "Stereo", "Avrcp Transport")
/// temizleyerek aynı fiziksel cihazın PnP/profil kopyalarını tekilleştirmek için taban ad üretir.
fn base_bt_name(name: &str) -> String {
    let mut s = name.trim().to_lowercase();
    for suffix in [
        " hands-free hf audio",
        " hands-free ag audio",
        " hands-free audio",
        " hands-free hd",
        " hands-free",
        " avrcp transport",
        " stereo",
    ] {
        if let Some(stripped) = s.strip_suffix(suffix) {
            s = stripped.trim().to_string();
        }
    }
    s
}

/// Aynı ad (veya aynı Bluetooth taban adı) + aynı yüzde + aynı parça olanları tekilleştirir;
/// pil bilgisi olanlar ve daha temiz ada sahip olanlar kazanır.
pub fn merge(mut list: Vec<Device>) -> Vec<Device> {
    let mut out: Vec<Device> = Vec::new();
    for d in list.drain(..) {
        let d_base = if d.connection == "bluetooth" { base_bt_name(&d.name) } else { d.name.trim().to_lowercase() };
        let dup = out.iter().position(|o| {
            let o_base = if o.connection == "bluetooth" { base_bt_name(&o.name) } else { o.name.trim().to_lowercase() };
            o_base == d_base && o.part == d.part && (o.percent == d.percent || !o.supported || !d.supported)
        });
        match dup {
            Some(i) => {
                let cleaner = if d.name.trim().len() < out[i].name.trim().len() { d.name.clone() } else { out[i].name.clone() };
                if !out[i].supported && d.supported {
                    out[i] = d;
                }
                out[i].name = cleaner;
            }
            None => out.push(d),
        }
    }
    out.sort_by(|a, b| {
        let ka = (!a.supported, a.connection == "internal", a.name.to_lowercase(), a.part.clone());
        let kb = (!b.supported, b.connection == "internal", b.name.to_lowercase(), b.part.clone());
        ka.cmp(&kb)
    });
    out
}

/// En düşük pilli (desteklenen, yüzdesi bilinen) cihaz.
pub fn lowest(list: &[Device]) -> Option<&Device> {
    list.iter().filter(|d| d.supported && d.percent.is_some()).min_by_key(|d| d.percent.unwrap_or(100))
}

/// Düşük pil bildirimi gereken cihazları döndürür ve `notified` kümesini günceller.
/// Eşiğin altına inen ve şarj olmayan cihaz bir kez bildirilir; eşiğin 5 puan üstüne çıkınca
/// ya da şarja takılınca yeniden etkinleşir.
pub fn low_alerts(list: &[Device], threshold: u8, notified: &mut std::collections::HashSet<String>) -> Vec<Device> {
    let mut out = Vec::new();
    for d in list {
        let Some(p) = d.percent.filter(|_| d.supported) else { continue };
        if d.charging == Some(true) || p > threshold.saturating_add(5) {
            notified.remove(&d.id);
            continue;
        }
        if p <= threshold && notified.insert(d.id.clone()) {
            out.push(d.clone());
        }
    }
    out
}

/// Windows PowerShell çıktısı: {"bt":[{"id","name","cls","pct"}],"batt":{"pct","status"}|null,"host":"AD"}
/// (platformdan bağımsız ayrıştırıcı; macOS'ta da test edilir)
pub fn parse_windows_json(json: &str) -> Vec<Device> {
    let mut out = Vec::new();
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else { return out };
    if let Some(arr) = v["bt"].as_array() {
        for e in arr {
            let name = e["name"].as_str().unwrap_or("").trim().to_string();
            let cls = e["cls"].as_str().unwrap_or("");
            let Some(pct) = e["pct"].as_u64().filter(|p| *p <= 100) else { continue };
            if name.is_empty() || name.to_lowercase().starts_with("hid-compliant") {
                continue;
            }
            let id = e["id"].as_str().unwrap_or(&name);
            let mut d = Device::new(format!("pnp:{id}"), name.clone(), classify(cls, &name), "bluetooth", "PnP DEVPKEY_Bluetooth_Battery");
            d.percent = Some(pct as u8);
            out.push(d);
        }
    }
    if let Some(b) = v["batt"].as_object() {
        if let Some(pct) = b.get("pct").and_then(|p| p.as_u64()).filter(|p| *p <= 100) {
            let host = v["host"].as_str().unwrap_or("PC");
            let mut d = Device::new("win32:battery", host, "computer", "internal", "Win32_Battery");
            d.percent = Some(pct as u8);
            d.charging = b.get("status").and_then(|s| s.as_u64()).map(|s| (6..=9).contains(&s));
            out.push(d);
        }
    }
    out
}

/// Tüm kaynaklardan okur (yalnız okuma).
pub fn scan(show_internal: bool) -> Vec<Device> {
    #[cfg(target_os = "windows")]
    let mut all = {
        let pnp = std::thread::spawn(crate::plat::read_devices);
        let hid = crate::hidpp::read_devices();
        let mut all = pnp.join().unwrap_or_default();
        all.extend(hid);
        all
    };
    #[cfg(not(target_os = "windows"))]
    let mut all = crate::plat::read_devices();
    #[cfg(not(target_os = "windows"))]
    all.extend(crate::hidpp::read_devices());
    if !show_internal {
        all.retain(|d| d.connection != "internal");
    }
    merge(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(name: &str, pct: Option<u8>, supported: bool) -> Device {
        let mut d = Device::new(name, name, "mouse", "bluetooth", "test");
        d.percent = pct;
        d.supported = supported;
        d
    }

    #[test]
    fn classify_works() {
        assert_eq!(classify("Keyboard", "x"), "keyboard");
        assert_eq!(classify("", "MX Master 3S"), "mouse");
        assert_eq!(classify("Headset", "QCY AilyPods"), "headset");
        assert_eq!(classify("", "Magic Trackpad"), "trackpad");
        assert_eq!(classify("", "Xbox Wireless Controller"), "gamepad");
        assert_eq!(classify("", "Bilinmeyen"), "other");
    }

    #[test]
    fn merge_dedupes_and_prefers_battery() {
        let l = merge(vec![dev("A", None, false), dev("A", Some(40), true), dev("B", Some(10), true), dev("B", Some(10), true)]);
        assert_eq!(l.len(), 2);
        assert_eq!(l.iter().find(|d| d.name == "A").unwrap().percent, Some(40));
    }

    #[test]
    fn merge_dedupes_hands_free() {
        let l = merge(vec![
            dev("Emre iPhone Hands-Free HD", Some(85), true),
            dev("Emre iPhone", None, false),
        ]);
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].name, "Emre iPhone");
        assert_eq!(l[0].percent, Some(85));

        let l2 = merge(vec![
            dev("Emre iPhone", Some(85), true),
            dev("Emre iPhone Hands-Free AG Audio", Some(85), true),
        ]);
        assert_eq!(l2.len(), 1);
        assert_eq!(l2[0].name, "Emre iPhone");
    }

    #[test]
    fn lowest_ignores_unsupported() {
        let l = vec![dev("A", None, false), dev("B", Some(30), true), dev("C", Some(12), true)];
        assert_eq!(lowest(&l).unwrap().name, "C");
        assert!(lowest(&[dev("A", None, false)]).is_none());
    }

    #[test]
    fn windows_json_parses() {
        let j = r#"{"bt":[{"id":"BTHLE\\DEV_1","name":"MX Keys","cls":"Bluetooth","pct":55},{"id":"x","name":"HID-compliant mouse","cls":"HIDClass","pct":10},{"id":"y","name":"Buds","cls":"Bluetooth","pct":300}],"batt":{"pct":80,"status":6},"host":"PC1"}"#;
        let d = parse_windows_json(j);
        assert_eq!(d.len(), 2);
        assert_eq!(d[0].kind, "keyboard");
        assert_eq!(d[1].charging, Some(true));
        assert!(parse_windows_json("{").is_empty());
    }

    #[test]
    fn low_alerts_once_and_rearm() {
        let mut n = std::collections::HashSet::new();
        let mut d = dev("A", Some(15), true);
        assert_eq!(low_alerts(&[d.clone()], 20, &mut n).len(), 1);
        assert_eq!(low_alerts(&[d.clone()], 20, &mut n).len(), 0);
        d.percent = Some(23); // histerezis bandı: yeniden etkinleşmez
        assert_eq!(low_alerts(&[d.clone()], 20, &mut n).len(), 0);
        d.percent = Some(60);
        low_alerts(&[d.clone()], 20, &mut n);
        d.percent = Some(10);
        assert_eq!(low_alerts(&[d.clone()], 20, &mut n).len(), 1);
        d.charging = Some(true);
        assert_eq!(low_alerts(&[d], 20, &mut n).len(), 0);
        assert_eq!(low_alerts(&[dev("U", None, false)], 20, &mut n).len(), 0);
    }

    #[test]
    fn part_detection() {
        assert_eq!(part_from("Left").as_deref(), Some("left"));
        assert_eq!(part_from("Case").as_deref(), Some("case"));
        assert_eq!(part_from("Single"), None);
    }
}
