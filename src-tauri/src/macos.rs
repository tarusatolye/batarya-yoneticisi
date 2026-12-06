//! macOS arka ucu.
//!
//! Birincil kaynak: IOKit güç kaynakları (`IOPSCopyPowerSourcesByType(kIOPSSourceAll)`, `pmset -g accps`
//! ile aynı veri). Bağlı Bluetooth/BLE HID cihazlarının (Magic Keyboard/Mouse/Trackpad, Logitech MX,
//! kulaklıklar, oyun kolları…) ad, kategori, pil yüzdesi ve şarj durumunu verir.
//! İkincil kaynak: `system_profiler SPBluetoothDataType -json` — IOKit'te pili görünmeyen bağlı
//! Bluetooth cihazlarını «desteklenmiyor» olarak ekler, AirPods sol/sağ/kutu alanlarını okur.

use crate::battery::{classify, part_from, Device};
use core_foundation::array::{CFArray, CFArrayRef};
use core_foundation::base::{CFType, CFTypeRef, TCFType};
use core_foundation::boolean::CFBoolean;
use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
use core_foundation::number::CFNumber;
use core_foundation::string::CFString;
use std::process::Command;

#[link(name = "IOKit", kind = "framework")]
extern "C" {
    /// pmset'in kullandığı özel olmayan ama başlıkta bulunmayan giriş; 0 = tüm kaynaklar
    fn IOPSCopyPowerSourcesByType(kind: i32) -> CFTypeRef;
    fn IOPSCopyPowerSourcesList(blob: CFTypeRef) -> CFArrayRef;
    fn IOPSGetPowerSourceDescription(blob: CFTypeRef, ps: CFTypeRef) -> CFDictionaryRef;
}

fn get(dict: &CFDictionary<CFString, CFType>, key: &str) -> Option<CFType> {
    dict.find(CFString::new(key)).map(|v| v.clone())
}
fn get_str(d: &CFDictionary<CFString, CFType>, key: &str) -> Option<String> {
    get(d, key)?.downcast::<CFString>().map(|s| s.to_string())
}
fn get_num(d: &CFDictionary<CFString, CFType>, key: &str) -> Option<i64> {
    get(d, key)?.downcast::<CFNumber>()?.to_i64()
}
fn get_bool(d: &CFDictionary<CFString, CFType>, key: &str) -> Option<bool> {
    get(d, key)?.downcast::<CFBoolean>().map(|b| b.into())
}

fn iops_devices() -> Vec<Device> {
    let mut out = Vec::new();
    unsafe {
        let blob = IOPSCopyPowerSourcesByType(0);
        if blob.is_null() {
            return out;
        }
        let blob = CFType::wrap_under_create_rule(blob);
        let list = IOPSCopyPowerSourcesList(blob.as_CFTypeRef());
        if list.is_null() {
            return out;
        }
        let list: CFArray<CFType> = CFArray::wrap_under_create_rule(list);
        for ps in list.iter() {
            let desc = IOPSGetPowerSourceDescription(blob.as_CFTypeRef(), ps.as_CFTypeRef());
            if desc.is_null() {
                continue;
            }
            let d: CFDictionary<CFString, CFType> = CFDictionary::wrap_under_get_rule(desc);
            let ty = get_str(&d, "Type").unwrap_or_default();
            if ty == "UPS" {
                continue;
            }
            if get_bool(&d, "Is Present") == Some(false) {
                continue;
            }
            let name = get_str(&d, "Name").unwrap_or_default();
            let cur = get_num(&d, "Current Capacity");
            let max = get_num(&d, "Max Capacity").unwrap_or(100);
            let percent = match cur {
                Some(c) if max > 0 => Some(((c * 100 + max / 2) / max).clamp(0, 100) as u8),
                _ => None,
            };
            let charging = get_bool(&d, "Is Charging");
            let transport = get_str(&d, "Transport Type").unwrap_or_default();
            let internal = ty == "InternalBattery" || transport == "Internal";
            let part = get_str(&d, "Part Identifier").and_then(|p| part_from(&p));
            let acc_id = get_str(&d, "Accessory Identifier")
                .or_else(|| get_num(&d, "Power Source ID").map(|n| n.to_string()))
                .unwrap_or_else(|| name.clone());
            let (kind, connection, shown) = if internal {
                ("computer", "internal", computer_name())
            } else {
                let cat = get_str(&d, "Accessory Category").unwrap_or_default();
                let conn = if transport.to_lowercase().contains("usb") { "dock" } else { "bluetooth" };
                (classify(&cat, &name), conn, name.clone())
            };
            let mut dev = Device::new(format!("iops:{}{}", acc_id, part.as_deref().map(|p| format!(":{p}")).unwrap_or_default()), shown, kind, connection, "IOKit/IOPS");
            dev.percent = percent;
            dev.charging = charging;
            dev.part = part;
            if percent.is_none() {
                dev.supported = false;
                dev.detail = Some("no capacity reported".into());
            }
            out.push(dev);
        }
    }
    out
}

fn computer_name() -> String {
    Command::new("scutil")
        .args(["--get", "ComputerName"])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Mac".into())
}

fn parse_pct(v: &serde_json::Value) -> Option<u8> {
    let s = v.as_str()?.trim().trim_end_matches('%');
    s.parse::<u8>().ok().filter(|p| *p <= 100)
}

/// system_profiler JSON'undan bağlı Bluetooth cihazları.
pub fn parse_profiler(json: &str) -> Vec<Device> {
    let mut out = Vec::new();
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else { return out };
    let Some(items) = v["SPBluetoothDataType"][0]["device_connected"].as_array() else { return out };
    for item in items {
        let Some(obj) = item.as_object() else { continue };
        for (name, info) in obj {
            let addr = info["device_address"].as_str().unwrap_or(name).to_string();
            let minor = info["device_minorType"].as_str().unwrap_or("");
            let kind = classify(minor, name);
            let parts = [("device_batteryLevelMain", None), ("device_batteryLevelLeft", Some("left")), ("device_batteryLevelRight", Some("right")), ("device_batteryLevelCase", Some("case"))];
            let mut any = false;
            for (key, part) in parts {
                if let Some(p) = parse_pct(&info[key]) {
                    let mut d = Device::new(format!("sp:{addr}{}", part.map(|p| format!(":{p}")).unwrap_or_default()), name.clone(), kind, "bluetooth", "system_profiler");
                    d.percent = Some(p);
                    d.part = part.map(String::from);
                    out.push(d);
                    any = true;
                }
            }
            if !any {
                let mut d = Device::new(format!("sp:{addr}"), name.clone(), kind, "bluetooth", "system_profiler");
                d.supported = false;
                d.detail = Some("no battery info exposed by device".into());
                out.push(d);
            }
        }
    }
    out
}

fn profiler_devices() -> Vec<Device> {
    let Ok(o) = Command::new("/usr/sbin/system_profiler").args(["SPBluetoothDataType", "-json"]).output() else { return vec![] };
    parse_profiler(&String::from_utf8_lossy(&o.stdout))
}

pub fn read_devices() -> Vec<Device> {
    let mut all = iops_devices();
    // IOPS kayıtları önce gelir; profiler yalnız eksikleri (desteklenmeyen) ve alternatif alanları ekler
    all.extend(profiler_devices());
    all
}

/// Girişte başlat: LaunchAgent
pub fn set_login_item(enabled: bool) {
    let Some(home) = std::env::var_os("HOME") else { return };
    let dir = std::path::Path::new(&home).join("Library/LaunchAgents");
    let plist = dir.join("tr.tarus.batarya-yoneticisi.plist");
    if enabled {
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::fs::create_dir_all(&dir);
            let body = format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict>\n<key>Label</key><string>tr.tarus.batarya-yoneticisi</string>\n<key>ProgramArguments</key><array><string>{}</string><string>--login</string></array>\n<key>RunAtLoad</key><true/>\n</dict></plist>\n",
                exe.to_string_lossy()
            );
            let _ = std::fs::write(&plist, body);
        }
    } else {
        let _ = std::fs::remove_file(&plist);
    }
}

pub fn attach_console() {}
pub fn taskbar_is_light() -> bool { false }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiler_parses_connected_devices() {
        let j = r#"{"SPBluetoothDataType":[{"device_connected":[
          {"MX KEYS S":{"device_address":"D9:75","device_minorType":"Keyboard"}},
          {"AirPods":{"device_address":"AA","device_minorType":"Headset","device_batteryLevelLeft":"85%","device_batteryLevelRight":"80%","device_batteryLevelCase":"100%"}}
        ]}]}"#;
        let d = parse_profiler(j);
        assert_eq!(d.len(), 4);
        assert!(!d[0].supported && d[0].kind == "keyboard");
        assert_eq!(d.iter().filter(|x| x.percent.is_some()).count(), 3);
        assert_eq!(d[1].part.as_deref(), Some("left"));
    }

    #[test]
    fn profiler_bad_json_is_empty() {
        assert!(parse_profiler("not json").is_empty());
    }
}
