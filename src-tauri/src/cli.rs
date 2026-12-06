//! Komut satırı: --probe, --self-test, --help (yalnız okur; cihazlara/ayarlara yazmaz).

use crate::battery::{self, Device};
use crate::state::{self, Config};
use crate::{hidpp, plat, tray_icon};

const KNOWN: &[&str] = &["--probe", "--self-test", "--help", "-h"];

/// CLI komutu çalıştıysa Some(çıkış kodu) (arayüz başlatılmamalı).
pub fn run(args: &[String]) -> Option<i32> {
    let cmd = args.first()?.to_lowercase();
    if !KNOWN.contains(&cmd.as_str()) {
        return None;
    }
    match cmd.as_str() {
        "--help" | "-h" => {
            println!(
                "Batarya Yöneticisi {}\n  --probe        bağlı cihazları ve pil yüzdelerini listele (yalnız okur)\n  --probe --json aynı çıktı JSON olarak\n  --self-test    iç denetimleri çalıştır\n  --help         bu yardım",
                env!("CARGO_PKG_VERSION")
            );
            Some(0)
        }
        "--probe" => {
            let cfg = state::load_config();
            let devices = battery::scan(cfg.settings.show_internal);
            if args.iter().any(|a| a == "--json") {
                println!("{}", serde_json::to_string_pretty(&devices).unwrap_or_default());
            } else {
                print_probe(&devices);
            }
            Some(0)
        }
        "--self-test" => Some(self_test()),
        _ => None,
    }
}

fn print_probe(devices: &[Device]) {
    println!("Batarya Yöneticisi {} | Detected Devices: {}", env!("CARGO_PKG_VERSION"), devices.len());
    for d in devices {
        let battery = match (d.supported, d.percent) {
            (true, Some(p)) => format!("{p}%"),
            _ => "unsupported".to_string(),
        };
        println!(
            " - [{}] {}{} | Kind={} | Connection={} | Battery={} | Charging={} | Source={}{}",
            d.id,
            d.name,
            d.part.as_deref().map(|p| format!(" ({p})")).unwrap_or_default(),
            d.kind,
            d.connection,
            battery,
            d.charging.map(|c| c.to_string()).unwrap_or_else(|| "unknown".into()),
            d.source,
            d.detail.as_deref().map(|x| format!(" | Note={x}")).unwrap_or_default()
        );
    }
    if devices.is_empty() {
        println!("no devices");
    }
}

fn self_test() -> i32 {
    let mut failures = 0;
    let mut check = |name: &str, ok: bool| {
        println!("{} {}", if ok { "PASS" } else { "FAIL" }, name);
        if !ok {
            failures += 1;
        }
    };

    let cfg = Config::default();
    let json = serde_json::to_string(&cfg).unwrap_or_default();
    check("settings round-trip", serde_json::from_str::<Config>(&json).is_ok());
    check(
        "partial JSON loads with defaults",
        serde_json::from_str::<Config>("{\"settings\":{\"language\":\"en\"}}").map(|c| c.settings.low_threshold == 20 && c.settings.language == "en").unwrap_or(false),
    );
    check("default language is tr", cfg.settings.language == "tr");
    check("default threshold 20, refresh 60s", cfg.settings.low_threshold == 20 && cfg.settings.refresh_seconds == 60);
    let mut wild = cfg.settings.clone();
    wild.low_threshold = 0;
    wild.refresh_seconds = 1;
    let w = wild.sanitized();
    check("settings sanitized", w.low_threshold == 1 && w.refresh_seconds == 15);

    check("classify keyboard", battery::classify("Keyboard", "x") == "keyboard");
    check("classify mouse by name", battery::classify("", "MX Master 3S") == "mouse");
    let mut a = Device::new("a", "A", "mouse", "bluetooth", "t");
    a.percent = Some(15);
    let mut b = Device::new("b", "B", "mouse", "bluetooth", "t");
    b.supported = false;
    check("lowest ignores unsupported", battery::lowest(&[b.clone(), a.clone()]).map(|d| d.id.as_str()) == Some("a"));
    let mut seen = std::collections::HashSet::new();
    check("low alert fires once", battery::low_alerts(&[a.clone()], 20, &mut seen).len() == 1 && battery::low_alerts(&[a.clone()], 20, &mut seen).is_empty());
    check("merge dedupes", battery::merge(vec![a.clone(), a.clone()]).len() == 1);

    let req = hidpp::build_request(1, 0, 0, &[0x10, 0x04]);
    check("HID++ request layout", req[0] == 0x11 && req[1] == 1 && req[4] == 0x10);
    check("HID++ unified battery parse", hidpp::parse_battery(0x1004, &[64, 8, 1, 0]) == Some((64, true)));
    check("tray icon size", tray_icon::device_icon("keyboard", Some(42), true, false).len() == tray_icon::SIZE * tray_icon::SIZE * 4);
    check(
        "windows JSON parser",
        battery::parse_windows_json("{\"bt\":[{\"id\":\"x\",\"name\":\"MX Keys\",\"cls\":\"Bluetooth\",\"pct\":55}],\"batt\":null,\"host\":\"PC\"}").first().and_then(|d| d.percent) == Some(55),
    );

    let t0 = std::time::Instant::now();
    let devices = plat::read_devices();
    check("platform read does not crash", { let _ = &devices; true });
    check("platform read under 15s", t0.elapsed().as_secs() < 15);
    check("every reported percent is 0-100", devices.iter().all(|d| d.percent.map(|p| p <= 100).unwrap_or(true)));
    check("unsupported devices carry no percent", devices.iter().all(|d| d.supported || d.percent.is_none()));
    check("config path resolvable", !state::config_path().as_os_str().is_empty());

    if failures > 0 { 1 } else { 0 }
}
