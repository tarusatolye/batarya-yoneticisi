//! Logitech HID++ 2.0 pil sorgusu (Unifying / Bolt / Lightspeed alıcıları ve doğrudan USB cihazları).
//!
//! Yalnız okuma niteliğinde istekler gönderilir (kök özellik GetFeature, cihaz adı/türü, pil durumu);
//! cihaz ayarı yazılmaz. HID cihazı paylaşımlı açılır (alıcı kilitlenmez).
//! Pil özelliği olmayan ya da yalnız voltaj bildiren cihazlar «desteklenmiyor» görünür; yüzde uydurulmaz.
//! NOT: Bu modül gerçek bir alıcıyla bu geliştirme ortamında sınanamadı (alıcı yok); paket ayrıştırma
//! birim testleriyle doğrulanmıştır.

use crate::battery::Device;
use hidapi::{HidApi, HidDevice};
use std::time::{Duration, Instant};

const LOGITECH: u16 = 0x046D;
const SW_ID: u8 = 0x0A;
const TIMEOUT_MS: u64 = 300;

const FEAT_DEVICE_NAME: u16 = 0x0005;
const FEAT_BATTERY_STATUS: u16 = 0x1000;
const FEAT_BATTERY_VOLTAGE: u16 = 0x1001;
const FEAT_UNIFIED_BATTERY: u16 = 0x1004;

/// HID++ 2.0 uzun rapor (0x11) isteği oluşturur.
pub fn build_request(idx: u8, feature_idx: u8, func: u8, params: &[u8]) -> [u8; 20] {
    let mut b = [0u8; 20];
    b[0] = 0x11;
    b[1] = idx;
    b[2] = feature_idx;
    b[3] = (func << 4) | SW_ID;
    for (i, p) in params.iter().take(16).enumerate() {
        b[4 + i] = *p;
    }
    b
}

pub enum Reply {
    Ok(Vec<u8>),
    Error,
    NotMine,
}

/// Gelen raporun bizim isteğimizin yanıtı olup olmadığını çözer.
pub fn parse_reply(r: &[u8], idx: u8, feature_idx: u8, func: u8) -> Reply {
    if r.len() < 5 || (r[0] != 0x11 && r[0] != 0x10 && r[0] != 0x12) || r[1] != idx {
        return Reply::NotMine;
    }
    let tag = (func << 4) | SW_ID;
    // HID++ 2.0 hata: [rapor, idx, 0xFF, özellik, işlev/swid, kod]
    if r[2] == 0xFF && r[3] == feature_idx && r[4] == tag {
        return Reply::Error;
    }
    // HID++ 1.0 hata: [0x10, idx, 0x8F, ...]
    if r[2] == 0x8F {
        return Reply::Error;
    }
    if r[2] == feature_idx && r[3] == tag {
        return Reply::Ok(r[4..].to_vec());
    }
    Reply::NotMine
}

/// Pil özelliği yanıtından (yüzde, şarj oluyor mu) çıkarır.
pub fn parse_battery(feature: u16, params: &[u8]) -> Option<(u8, bool)> {
    match feature {
        FEAT_UNIFIED_BATTERY => {
            // getStatus: [0]=yüzde, [1]=seviye bayrakları, [2]=şarj durumu (1,2 = şarj oluyor)
            let pct = *params.first()?;
            let st = *params.get(2)?;
            (pct <= 100).then_some((pct, st == 1 || st == 2))
        }
        FEAT_BATTERY_STATUS => {
            // getBatteryLevelStatus: [0]=yüzde, [1]=sonraki seviye, [2]=durum (1 şarj, 2 neredeyse dolu)
            let pct = *params.first()?;
            let st = *params.get(2)?;
            (pct <= 100).then_some((pct, st == 1 || st == 2))
        }
        _ => None,
    }
}

fn request(dev: &HidDevice, idx: u8, feature_idx: u8, func: u8, params: &[u8]) -> Option<Vec<u8>> {
    dev.write(&build_request(idx, feature_idx, func, params)).ok()?;
    let deadline = Instant::now() + Duration::from_millis(TIMEOUT_MS);
    let mut buf = [0u8; 64];
    loop {
        let left = deadline.checked_duration_since(Instant::now())?;
        let n = dev.read_timeout(&mut buf, left.as_millis().max(1) as i32).ok()?;
        if n == 0 {
            return None;
        }
        match parse_reply(&buf[..n], idx, feature_idx, func) {
            Reply::Ok(p) => return Some(p),
            Reply::Error => return None,
            Reply::NotMine => continue,
        }
    }
}

fn feature_index(dev: &HidDevice, idx: u8, feature: u16) -> Option<u8> {
    let p = request(dev, idx, 0x00, 0, &[(feature >> 8) as u8, feature as u8])?;
    let i = *p.first()?;
    (i != 0).then_some(i)
}

fn device_name(dev: &HidDevice, idx: u8) -> Option<String> {
    let fi = feature_index(dev, idx, FEAT_DEVICE_NAME)?;
    let len = *request(dev, idx, fi, 0, &[])?.first()? as usize;
    let mut name = Vec::new();
    while name.len() < len && name.len() < 64 {
        let chunk = request(dev, idx, fi, 1, &[name.len() as u8])?;
        let take = chunk.iter().take_while(|b| **b != 0).count().min(len - name.len());
        if take == 0 {
            break;
        }
        name.extend_from_slice(&chunk[..take]);
    }
    String::from_utf8(name).ok().filter(|s| !s.is_empty())
}

fn device_kind(dev: &HidDevice, idx: u8) -> &'static str {
    let Some(fi) = feature_index(dev, idx, FEAT_DEVICE_NAME) else { return "other" };
    match request(dev, idx, fi, 2, &[]).and_then(|p| p.first().copied()) {
        Some(0) | Some(2) => "keyboard",
        Some(3) | Some(5) => "mouse",
        Some(4) => "trackpad",
        Some(8) => "headset",
        _ => "other",
    }
}

fn query_one(dev: &HidDevice, idx: u8, hid_path: &str, fallback: &str) -> Option<Device> {
    // Önce bu indekste cihaz var mı (kök ping: GetFeature(0x0000) yanıtı)
    request(dev, idx, 0x00, 0, &[0x00, 0x00])?;
    let name = device_name(dev, idx).unwrap_or_else(|| fallback.to_string());
    let kind = device_kind(dev, idx);
    let mut d = Device::new(format!("hidpp:{hid_path}:{idx}"), name, kind, "dock", "HID++");
    for feat in [FEAT_UNIFIED_BATTERY, FEAT_BATTERY_STATUS] {
        if let Some(fi) = feature_index(dev, idx, feat) {
            let func = if feat == FEAT_UNIFIED_BATTERY { 1 } else { 0 };
            if let Some(p) = request(dev, idx, fi, func, &[]) {
                if let Some((pct, ch)) = parse_battery(feat, &p) {
                    d.percent = Some(pct);
                    d.charging = Some(ch);
                    return Some(d);
                }
            }
        }
    }
    d.supported = false;
    d.detail = Some(if feature_index(dev, idx, FEAT_BATTERY_VOLTAGE).is_some() {
        "voltage-only battery feature (no percentage)".into()
    } else {
        "no HID++ battery feature".into()
    });
    Some(d)
}

/// HID erişimi TEK, uzun ömürlü iş parçacığında yapılır.
/// Neden: hidapi (macOS) `HidApi::new`/`refresh_devices` içinde bir IOHIDManager kurar ve cihaz ekleme
/// geri çağrısında cihazları *çağıran thread'in* run loop'una bağlar. Her taramada yeni kısa ömürlü bir
/// thread'de `HidApi::new` çağırmak (eskiden `scan_async`) her seferinde yeni bir yönetici + run loop
/// oluşturup yıkıyordu; ölmüş/bozuk run loop'a `CFRunLoopAddSource` yapılınca macOS
/// `__CFCheckCFInfoPACSignature` / `_CFAssertMismatchedTypeID` ile EXC_BREAKPOINT veriyor (çökme raporları).
/// Tek thread + tek `HidApi` örneği: yönetici bir kez kurulur, taramalar sıraya girer (aynı anda en çok bir HID işi).
type Istek = std::sync::mpsc::Sender<Vec<Device>>;

fn hid_isci() -> &'static std::sync::Mutex<std::sync::mpsc::Sender<Istek>> {
    static ISCI: std::sync::OnceLock<std::sync::Mutex<std::sync::mpsc::Sender<Istek>>> = std::sync::OnceLock::new();
    ISCI.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel::<Istek>();
        std::thread::Builder::new()
            .name("hid-isci".into())
            .spawn(move || {
                let mut api: Option<HidApi> = None;
                let mut yeni = false;
                for yanit in rx {
                    if api.is_none() {
                        api = HidApi::new().ok();
                        yeni = true; // `new` zaten listeledi
                    }
                    let out = match api.as_mut() {
                        Some(a) => {
                            if !yeni && a.refresh_devices().is_err() {
                                api = None;
                                Vec::new()
                            } else {
                                yeni = false;
                                tara(api.as_ref().unwrap())
                            }
                        }
                        None => Vec::new(),
                    };
                    let _ = yanit.send(out);
                }
            })
            .expect("hid-isci thread");
        std::sync::Mutex::new(tx)
    })
}

pub fn read_devices() -> Vec<Device> {
    let (tx, rx) = std::sync::mpsc::channel();
    {
        let isci = hid_isci().lock().unwrap_or_else(|e| e.into_inner());
        if isci.send(tx).is_err() {
            return vec![];
        }
    }
    rx.recv_timeout(std::time::Duration::from_secs(20)).unwrap_or_default()
}

fn tara(api: &HidApi) -> Vec<Device> {
    let mut out = Vec::new();
    let mut seen_paths = Vec::new();
    for info in api.device_list() {
        // HID++ uzun raporun geçtiği satıcıya özel arayüz
        if info.vendor_id() != LOGITECH || info.usage_page() != 0xFF00 || info.usage() != 0x0002 {
            continue;
        }
        let path = info.path().to_string_lossy().to_string();
        if seen_paths.contains(&path) {
            continue;
        }
        seen_paths.push(path.clone());
        let Ok(dev) = info.open_device(api) else { continue };
        let product = info.product_string().unwrap_or("Logitech").to_string();
        let is_receiver = product.to_lowercase().contains("receiver");
        let indices: Vec<u8> = if is_receiver { (1..=6).collect() } else { vec![0xFF] };
        for idx in indices {
            if let Some(d) = query_one(&dev, idx, &path, &product) {
                out.push(d);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Çökme regresyonu: elle çalıştırılır (`cargo test hid_zorlama -- --ignored --nocapture`).
    /// Çok sayıda kısa ömürlü thread'den eşzamanlı taramalar; eski kodda IOHIDManager çökmesi üretiyordu.
    #[test]
    #[ignore]
    fn hid_zorlama() {
        let sn: u64 = std::env::var("ZORLAMA_SN").ok().and_then(|v| v.parse().ok()).unwrap_or(30);
        let bit = std::time::Instant::now() + std::time::Duration::from_secs(sn);
        let mut n = 0u32;
        while std::time::Instant::now() < bit {
            let hs: Vec<_> = (0..4).map(|_| std::thread::spawn(|| read_devices().len())).collect();
            for h in hs { h.join().unwrap(); }
            n += 1;
        }
        println!("tamamlanan tur: {n}");
    }

    #[test]
    fn request_layout() {
        let b = build_request(2, 0, 0, &[0x10, 0x04]);
        assert_eq!(&b[..6], &[0x11, 2, 0, SW_ID, 0x10, 0x04]);
        assert_eq!(b.len(), 20);
    }

    #[test]
    fn reply_matching() {
        let mut r = [0u8; 20];
        r[0] = 0x11; r[1] = 2; r[2] = 5; r[3] = (1 << 4) | SW_ID; r[4] = 77; r[6] = 1;
        match parse_reply(&r, 2, 5, 1) { Reply::Ok(p) => assert_eq!(p[0], 77), _ => panic!() }
        assert!(matches!(parse_reply(&r, 3, 5, 1), Reply::NotMine));
        let mut e = [0u8; 20];
        e[0] = 0x11; e[1] = 2; e[2] = 0xFF; e[3] = 5; e[4] = (1 << 4) | SW_ID; e[5] = 2;
        assert!(matches!(parse_reply(&e, 2, 5, 1), Reply::Error));
        let mut e1 = [0u8; 7];
        e1[0] = 0x10; e1[1] = 2; e1[2] = 0x8F;
        assert!(matches!(parse_reply(&e1, 2, 5, 1), Reply::Error));
    }

    #[test]
    fn battery_parsing() {
        assert_eq!(parse_battery(FEAT_UNIFIED_BATTERY, &[64, 8, 1, 0]), Some((64, true)));
        assert_eq!(parse_battery(FEAT_UNIFIED_BATTERY, &[64, 8, 0, 0]), Some((64, false)));
        assert_eq!(parse_battery(FEAT_BATTERY_STATUS, &[30, 20, 0]), Some((30, false)));
        assert_eq!(parse_battery(FEAT_BATTERY_STATUS, &[255, 0, 0]), None);
        assert_eq!(parse_battery(FEAT_BATTERY_VOLTAGE, &[0x0F, 0xA0, 0]), None);
    }
}
