pub mod battery;
pub mod cli;
pub mod hidpp;
pub mod state;
pub mod tray_icon;

#[cfg(target_os = "macos")]
#[path = "macos.rs"]
pub mod plat;
#[cfg(target_os = "windows")]
#[path = "windows.rs"]
pub mod plat;
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
#[path = "other.rs"]
pub mod plat;

use crate::battery::Device;
use crate::state::{Config, Settings};
use serde::Serialize;
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, LogicalSize, Manager as _, State};
use tauri_plugin_notification::NotificationExt;

const POPUP_WIDTH: f64 = 340.0;

struct Store {
    config: Config,
    devices: Vec<Device>,
    scanning: bool,
    scanned_at: Option<u64>,
    last_scan: Option<Instant>,
    notified: HashSet<String>,
}

struct AppState {
    store: Arc<Mutex<Store>>,
    /// Tepsi simgesi dikdörtgeni (fiziksel px): x, y, w, h
    tray_rect: Mutex<Option<(f64, f64, f64, f64)>>,
    last_hidden: Mutex<Option<Instant>>,
    /// Cihaz tepsi simgeleri: tepsi kimliği → son çizilen durum anahtarı (aynı durumda yeniden set_icon yok)
    tray_cache: Mutex<std::collections::HashMap<String, String>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AppInfo {
    version: String,
    platform: String,
    portable: bool,
    config_path: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    devices: Vec<Device>,
    scanning: bool,
    scanned_at: Option<u64>,
}

fn snapshot(st: &Store) -> Snapshot {
    Snapshot { devices: st.devices.clone(), scanning: st.scanning, scanned_at: st.scanned_at }
}

// ------------------------------------------------------------------ komutlar

#[tauri::command]
fn get_app_info() -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        platform: std::env::consts::OS.to_string(),
        portable: state::is_portable(),
        config_path: state::config_path().to_string_lossy().to_string(),
    }
}

#[tauri::command]
fn get_config(st: State<AppState>) -> Config {
    st.store.lock().unwrap().config.clone()
}

/// Anında önbellekten döner; tarama arka planda yürür.
#[tauri::command]
fn get_devices(st: State<AppState>) -> Snapshot {
    snapshot(&st.store.lock().unwrap())
}

#[tauri::command]
fn refresh_devices(app: AppHandle) {
    scan_async(&app);
}

#[tauri::command]
fn update_settings(app: AppHandle, st: State<AppState>, settings: Settings) -> Settings {
    let settings = settings.sanitized();
    let (prev_login, prev_internal) = {
        let m = st.store.lock().unwrap();
        (m.config.settings.start_at_login, m.config.settings.show_internal)
    };
    if settings.start_at_login != prev_login {
        plat::set_login_item(settings.start_at_login);
    }
    {
        let mut m = st.store.lock().unwrap();
        m.config.settings = settings.clone();
        state::save_config(&m.config);
    }
    rebuild_tray_menu(&app, &settings.language);
    update_tray(&app);
    if settings.show_internal != prev_internal {
        scan_async(&app);
    }
    let _ = app.emit("config-changed", ());
    settings
}

#[tauri::command]
fn resize_popup(app: AppHandle, height: f64) {
    if let Some(w) = app.get_webview_window("popup") {
        let h = height.clamp(120.0, 900.0);
        let _ = w.set_size(LogicalSize::new(POPUP_WIDTH, h));
        if w.is_visible().unwrap_or(false) {
            position_popup(&app);
        }
    }
}

#[tauri::command]
fn open_settings(app: AppHandle, page: Option<String>) {
    show_main(&app, Some(page.as_deref().unwrap_or("ayarlar")));
}

/// Hakkında'daki bağlantıları sistem tarayıcısında açar. Yalnız izin verilen https adresleri.
#[tauri::command]
fn open_external(url: String) -> Result<(), String> {
    const ALLOWED: [&str; 2] = ["https://github.com/tarusatolye/", "https://tarus.tr"];
    if !ALLOWED.iter().any(|p| url.starts_with(p)) || url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("url not allowed".into());
    }
    #[cfg(target_os = "macos")]
    let mut cmd = std::process::Command::new("open");
    #[cfg(target_os = "windows")]
    let mut cmd = {
        use std::os::windows::process::CommandExt;
        let mut c = std::process::Command::new("rundll32");
        c.arg("url.dll,FileProtocolHandler").creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        c
    };
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let mut cmd = std::process::Command::new("xdg-open");
    cmd.arg(&url).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[tauri::command]
fn quit_app(app: AppHandle) {
    app.exit(0);
}

// ------------------------------------------------------------------ tarama

/// Taramayı arka plan iş parçacığında yapar: arayüz hiçbir zaman okumayı beklemez.
fn scan_async(app: &AppHandle) {
    let store = app.state::<AppState>().store.clone();
    let show_internal = {
        let mut m = store.lock().unwrap();
        if m.scanning {
            return;
        }
        m.scanning = true;
        m.last_scan = Some(Instant::now());
        m.config.settings.show_internal
    };
    let _ = app.emit("devices-changed", ());
    let app = app.clone();
    std::thread::spawn(move || {
        let devices = battery::scan(show_internal);
        let (alerts, lang, notify) = {
            let mut m = store.lock().unwrap();
            let threshold = m.config.settings.low_threshold;
            let mut notified = std::mem::take(&mut m.notified);
            let alerts = battery::low_alerts(&devices, threshold, &mut notified);
            m.notified = notified;
            m.devices = devices;
            m.scanning = false;
            m.scanned_at = Some(battery::now());
            (alerts, m.config.settings.language.clone(), m.config.settings.notify_low)
        };
        update_tray(&app);
        let _ = app.emit("devices-changed", ());
        if notify {
            for d in alerts {
                notify_low(&app, &d, &lang);
            }
        }
    });
}

fn notify_low(app: &AppHandle, d: &Device, lang: &str) {
    let pct = d.percent.unwrap_or(0);
    let part = match (d.part.as_deref(), lang == "en") {
        (Some("left"), true) => " (left)",
        (Some("left"), false) => " (sol)",
        (Some("right"), true) => " (right)",
        (Some("right"), false) => " (sağ)",
        (Some("case"), true) => " (case)",
        (Some("case"), false) => " (kutu)",
        _ => "",
    };
    let (title, body) = if lang == "en" {
        ("Low battery".to_string(), format!("{}{}: {}%", d.name, part, pct))
    } else {
        ("Düşük pil".to_string(), format!("{}{}: %{}", d.name, part, pct))
    };
    let _ = app.notification().builder().title(title).body(body).show();
}

/// Tepsi cihaz simgesi sınırı: bunun üstünde en düşük pilli (SINIR-1) cihaz + «+N» özet simgesi gösterilir.
const TRAY_SINIR: usize = 6;
const OZET_ID: &str = "dev-ozet";

/// Tepsi güncellemesi ana iş parçacığında yapılır (macOS menü çubuğu öğeleri yalnız orada oluşturulur/değiştirilir).
fn update_tray(app: &AppHandle) {
    let a = app.clone();
    let _ = app.run_on_main_thread(move || update_tray_main(&a));
}

fn update_tray_main(app: &AppHandle) {
    let (devices, mode, lang) = {
        let st = app.state::<AppState>();
        let m = st.store.lock().unwrap();
        (m.devices.clone(), m.config.settings.tray_mode.clone(), m.config.settings.language.clone())
    };
    if let Some(tray) = app.tray_by_id("main") {
        let _ = tray.set_tooltip(Some("tBatarya"));
    }
    // İstenen simgeler: (tepsi kimliği, tür, yüzde, ipucu)
    let mut want: Vec<(String, Option<(String, u8)>, String, usize)> = Vec::new(); // kimlik, (tür,yüzde), ipucu, özet sayısı
    if mode == "each" {
        let mut list: Vec<&Device> = devices.iter().filter(|d| d.supported && d.percent.is_some()).collect();
        let fazla = list.len().saturating_sub(TRAY_SINIR);
        if fazla > 0 {
            // en düşük pilliler kalır; kalanlar özet simgesinde
            list.sort_by_key(|d| d.percent.unwrap_or(100));
            let gizli: Vec<&Device> = list.split_off(TRAY_SINIR - 1);
            let ozet_ipucu = gizli
                .iter()
                .map(|d| format!("{}: {}%", d.name, d.percent.unwrap_or(0)))
                .collect::<Vec<_>>()
                .join("\n");
            want.push((OZET_ID.to_string(), None, ozet_ipucu, gizli.len()));
        }
        list.sort_by(|a, b| a.id.cmp(&b.id)); // sabit sıra: simgeler yer değiştirmez
        for d in list {
            let part = d.part.as_ref().map(|p| format!(" ({p})")).unwrap_or_default();
            let sarj = if d.charging == Some(true) { if lang == "en" { ", charging" } else { ", şarj oluyor" } } else { "" };
            let tip = format!("{}{}: {}%{}", d.name, part, d.percent.unwrap_or(0), sarj);
            want.push((format!("dev-{}", d.id), Some((d.kind.clone(), d.percent.unwrap_or(0))), tip, 0));
        }
    }
    // Ana simge: cihaz simgeleri varken gizli; hiç cihaz simgesi yoksa (mod «Hiçbiri» ya da cihaz yok) geri gelir.
    // Geçiş temiz olsun diye: önce gösterilecekse hemen göster (simge hiç eksik kalmaz), gizlenecekse cihaz simgeleri kurulduktan sonra gizle.
    let ana_gorunur = want.is_empty();
    if ana_gorunur {
        if let Some(tray) = app.tray_by_id("main") {
            let _ = tray.set_visible(true);
        }
    }
    let light = plat::taskbar_is_light();
    let sablon = cfg!(target_os = "macos");
    let st = app.state::<AppState>();
    let mut cache = st.tray_cache.lock().unwrap();
    // Kalkan cihazların simgelerini kaldır
    let keep: HashSet<&String> = want.iter().map(|w| &w.0).collect();
    let stale: Vec<String> = cache.keys().filter(|k| !keep.contains(k)).cloned().collect();
    for id in stale {
        let _ = app.remove_tray_by_id(&id);
        cache.remove(&id);
    }
    for (id, kd, tip, extra) in want {
        let anahtar = match &kd {
            Some((k, p)) => format!("{k}|{p}|{tip}|{light}"),
            None => format!("ozet|{extra}|{tip}|{light}"),
        };
        if cache.get(&id) == Some(&anahtar) {
            continue; // aynı durum: gereksiz set_icon yok
        }
        let rgba = match &kd {
            Some((k, p)) => tray_icon::device_icon(k, Some(*p), !light, sablon),
            None => tray_icon::summary_icon(extra, !light, sablon),
        };
        let img = tauri::image::Image::new_owned(rgba, tray_icon::SIZE as u32, tray_icon::SIZE as u32);
        if let Some(tray) = app.tray_by_id(&id) {
            #[cfg(target_os = "macos")]
            let _ = tray.set_icon_templated(Some(img));
            #[cfg(not(target_os = "macos"))]
            let _ = tray.set_icon(Some(img));
            let _ = tray.set_tooltip(Some(tip.as_str()));
        } else {
            let dev_id = if kd.is_some() { id.strip_prefix("dev-").map(|s| s.to_string()) } else { None };
            let b = TrayIconBuilder::with_id(id.clone());
            #[cfg(target_os = "macos")]
            let b = b.icon_templated(img);
            #[cfg(not(target_os = "macos"))]
            let b = b.icon(img);
            let mut b = b
                .tooltip(tip.as_str())
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| tray_menu_event(app, event.id.as_ref()))
                .on_tray_icon_event(move |tray, event| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, rect, .. } = event {
                        tray_click(tray.app_handle(), rect, dev_id.clone());
                    }
                });
            if let Ok(menu) = build_menu(app, &lang) {
                b = b.menu(&menu);
            }
            if b.build(app).is_err() {
                continue; // oluşturulamadı: önbelleğe yazma, sonraki turda yeniden dene
            }
        }
        cache.insert(id, anahtar);
    }
    if !ana_gorunur && !cache.is_empty() {
        if let Some(tray) = app.tray_by_id("main") {
            let _ = tray.set_visible(false);
        }
    }
}

/// Tepsi simgesine (ana ya da cihaz) sol tık: popup'ı o simgenin altında aç/kapat; cihaz simgesiyse o cihazı vurgula.
fn tray_click(app: &AppHandle, rect: tauri::Rect, device: Option<String>) {
    let scale = app.get_webview_window("popup").and_then(|w| w.scale_factor().ok()).unwrap_or(1.0);
    let p = rect.position.to_physical::<f64>(scale);
    let s = rect.size.to_physical::<f64>(scale);
    *app.state::<AppState>().tray_rect.lock().unwrap() = Some((p.x, p.y, s.width, s.height));
    toggle_popup(app);
    if let Some(id) = device {
        let _ = app.emit("highlight-device", id);
    }
}

// ------------------------------------------------------------------ pencere yönetimi

fn position_popup(app: &AppHandle) {
    let Some(win) = app.get_webview_window("popup") else { return };
    let st = app.state::<AppState>();
    let rect = *st.tray_rect.lock().unwrap();
    let Ok(size) = win.outer_size() else { return };
    let (w, h) = (size.width as f64, size.height as f64);
    let scale = win.scale_factor().unwrap_or(1.0);
    let gap = 6.0 * scale;

    let (cx, cy, ty, th) = match rect {
        Some((x, y, rw, rh)) => (x + rw / 2.0, y + rh / 2.0, y, rh),
        None => {
            // Tepsi konumu bilinmiyor: birincil ekranın sağ üst/alt köşesi
            let Ok(Some(mon)) = app.primary_monitor() else { return };
            let p = mon.position();
            let s = mon.size();
            if cfg!(target_os = "macos") {
                (p.x as f64 + s.width as f64 - w / 2.0 - 12.0 * scale, p.y as f64 + 12.0 * scale, p.y as f64, 24.0 * scale)
            } else {
                (p.x as f64 + s.width as f64 - w / 2.0 - 12.0 * scale, p.y as f64 + s.height as f64 - 1.0, p.y as f64 + s.height as f64 - 48.0 * scale, 48.0 * scale)
            }
        }
    };
    let mon = app.monitor_from_point(cx, cy).ok().flatten().or_else(|| app.primary_monitor().ok().flatten());
    let (mx, my, mw, mh) = match &mon {
        Some(m) => (m.position().x as f64, m.position().y as f64, m.size().width as f64, m.size().height as f64),
        None => (0.0, 0.0, 1920.0, 1080.0),
    };
    let x = (cx - w / 2.0).clamp(mx + 8.0 * scale, (mx + mw - w - 8.0 * scale).max(mx));
    // Tepsi ekranın alt yarısındaysa (Windows) pencere yukarı, değilse (macOS menü çubuğu) aşağı açılır.
    let y = if cy > my + mh / 2.0 { ty - h - gap } else { ty + th + gap };
    let _ = win.set_position(tauri::PhysicalPosition::new(x.round() as i32, y.round() as i32));
}

fn show_popup(app: &AppHandle) {
    let Some(win) = app.get_webview_window("popup") else { return };
    position_popup(app);
    let _ = win.show();
    let _ = win.set_focus();
    // Pencere hemen gösterilir (önbellekteki liste); okuma arka planda, gelince arayüz güncellenir
    let stale = {
        let st = app.state::<AppState>();
        let m = st.store.lock().unwrap();
        m.last_scan.map(|t| t.elapsed() > Duration::from_secs(5)).unwrap_or(true)
    };
    if stale {
        scan_async(app);
    }
}

fn toggle_popup(app: &AppHandle) {
    let Some(win) = app.get_webview_window("popup") else { return };
    if win.is_visible().unwrap_or(false) {
        let _ = win.hide();
        return;
    }
    // Odak kaybıyla az önce kapandıysa aynı tıklamada yeniden açma
    let recent = app
        .state::<AppState>()
        .last_hidden
        .lock()
        .unwrap()
        .map(|t| t.elapsed() < Duration::from_millis(300))
        .unwrap_or(false);
    if !recent {
        show_popup(app);
    }
}

/// Ana pencereyi açar/öne getirir (popup kapanır). `page`: açılacak sayfa ("cihazlar", "ayarlar", "hakkinda").
/// macOS'ta ana pencere görünürken Dock simgesi vardır (Regular); kapanınca tepside kalır (Accessory).
fn show_main(app: &AppHandle, page: Option<&str>) {
    if let Some(w) = app.get_webview_window("popup") {
        let _ = w.hide();
    }
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
    if let Some(p) = page {
        let _ = app.emit("navigate", p.to_string());
    }
}

fn hide_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.hide();
    }
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);
}

fn menu_labels(lang: &str) -> (&'static str, &'static str, &'static str, &'static str) {
    if lang == "en" {
        ("Open", "Refresh", "Settings…", "Quit")
    } else {
        ("Aç", "Yenile", "Ayarlar…", "Çık")
    }
}

fn build_menu(app: &AppHandle, lang: &str) -> tauri::Result<Menu<tauri::Wry>> {
    let (open, refresh, settings, quit) = menu_labels(lang);
    let open_i = MenuItem::with_id(app, "open", open, true, None::<&str>)?;
    let refresh_i = MenuItem::with_id(app, "refresh", refresh, true, None::<&str>)?;
    let settings_i = MenuItem::with_id(app, "settings", settings, true, None::<&str>)?;
    let quit_i = MenuItem::with_id(app, "quit", quit, true, None::<&str>)?;
    Menu::with_items(app, &[&open_i, &refresh_i, &settings_i, &quit_i])
}

fn rebuild_tray_menu(app: &AppHandle, lang: &str) {
    let mut ids: Vec<String> = vec!["main".to_string()];
    ids.extend(app.state::<AppState>().tray_cache.lock().unwrap().keys().cloned());
    for id in ids {
        if let Some(tray) = app.tray_by_id(&id) {
            if let Ok(menu) = build_menu(app, lang) {
                let _ = tray.set_menu(Some(menu));
            }
        }
    }
}

/// Tepsi menüsü (ana simge ve her cihaz simgesi için aynı).
fn tray_menu_event(app: &AppHandle, id: &str) {
    match id {
        "open" => show_main(app, Some("cihazlar")),
        "refresh" => scan_async(app),
        "settings" => show_main(app, Some("ayarlar")),
        "quit" => app.exit(0),
        _ => {}
    }
}

#[cfg(target_os = "windows")]
fn tray_icon_bytes() -> &'static [u8] {
    if plat::taskbar_is_light() {
        include_bytes!("../icons/tray-dark.png")
    } else {
        include_bytes!("../icons/tray-white.png")
    }
}
#[cfg(not(target_os = "windows"))]
fn tray_icon_bytes() -> &'static [u8] {
    include_bytes!("../icons/tray-template.png")
}

// ------------------------------------------------------------------ giriş noktası

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let config = state::load_config();
    let lang = config.settings.language.clone();
    let store = Arc::new(Mutex::new(Store {
        config,
        devices: vec![],
        scanning: false,
        scanned_at: None,
        last_scan: None,
        notified: HashSet::new(),
    }));

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main(app, None);
        }))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .manage(AppState { store: store.clone(), tray_rect: Mutex::new(None), last_hidden: Mutex::new(None), tray_cache: Mutex::new(Default::default()) })
        .setup(move |app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            // Güncelleme/yeniden kurulum Windows başlangıç kaydını silebiliyor: açılışta yeniden yaz.
            #[cfg(target_os = "windows")]
            if app.state::<AppState>().store.lock().map(|m| m.config.settings.start_at_login).unwrap_or(false) {
                plat::set_login_item(true);
            }

            // Windows: kenarlıksız saydam popup'ta sistem gölgesi içeriğin çevresine beyaz çerçeve çiziyor.
            #[cfg(target_os = "windows")]
            if let Some(w) = app.get_webview_window("popup") {
                let _ = w.set_shadow(false);
            }

            let handle = app.handle().clone();
            let menu = build_menu(&handle, &lang)?;
            let mut tray = TrayIconBuilder::with_id("main")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .tooltip("tBatarya");
            if let Ok(img) = tauri::image::Image::from_bytes(tray_icon_bytes()) {
                #[cfg(target_os = "macos")]
                {
                    tray = tray.icon_templated(img);
                }
                #[cfg(not(target_os = "macos"))]
                {
                    tray = tray.icon(img);
                }
            } else if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.on_menu_event(|app, event| tray_menu_event(app, event.id.as_ref()))
            .on_tray_icon_event(|tray, event| {
                if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, rect, .. } = event {
                    tray_click(tray.app_handle(), rect, None);
                }
            })
            .build(app)?;

            // Girişte başlatılınca (--login) yalnız tepside; elle açılınca ana pencere görünür
            if !std::env::args().any(|a| a == "--login") {
                show_main(&handle, Some("cihazlar"));
            }

            // Popup sistem stili: macOS vibrancy (popover), Windows Mica. Saydam pencere + CSS'te şeffaf zemin.
            if let Some(popup) = handle.get_webview_window("popup") {
                use tauri::utils::config::WindowEffectsConfig;
                #[cfg(target_os = "macos")]
                let fx = Some(WindowEffectsConfig {
                    effects: vec![tauri::window::Effect::Popover],
                    state: Some(tauri::window::EffectState::Active),
                    radius: Some(10.0),
                    color: None,
                    ..Default::default()
                });
                #[cfg(target_os = "windows")]
                let fx = Some(WindowEffectsConfig {
                    effects: vec![tauri::window::Effect::Mica],
                    state: None,
                    radius: None,
                    color: None,
                    ..Default::default()
                });
                #[cfg(not(any(target_os = "macos", target_os = "windows")))]
                let fx: Option<WindowEffectsConfig> = None;
                if let Some(fx) = fx {
                    let _ = popup.set_effects(fx);
                }
            }

            // Bildirim izni (macOS'ta ilk seferde sorulur)
            let _ = handle.notification().request_permission();

            // Açılışta ilk tarama arka planda; ardından ayarlanabilir aralıkla yenileme
            scan_async(&handle);
            let poll_app = handle.clone();
            let poll_store = store.clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_secs(2));
                let due = {
                    let m = poll_store.lock().unwrap();
                    let every = Duration::from_secs(m.config.settings.refresh_seconds as u64);
                    !m.scanning && m.last_scan.map(|t| t.elapsed() >= every).unwrap_or(true)
                };
                if due {
                    scan_async(&poll_app);
                }
            });
            Ok(())
        })
        .on_window_event(|window, event| match event {
            tauri::WindowEvent::Focused(false) if window.label() == "popup" => {
                let _ = window.hide();
                *window.app_handle().state::<AppState>().last_hidden.lock().unwrap() = Some(Instant::now());
            }
            tauri::WindowEvent::CloseRequested { api, .. } if window.label() == "main" => {
                api.prevent_close();
                hide_main(window.app_handle());
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            get_app_info,
            get_config,
            get_devices,
            refresh_devices,
            update_settings,
            resize_popup,
            open_external,
            open_settings,
            quit_app
        ])
        .build(tauri::generate_context!())
        .expect("error while building batarya-yoneticisi");

    app.run(|_handle, _event| {
        // Dock simgesine tıklama (macOS): ana pencereyi aç
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::Reopen { .. } = _event {
            show_main(_handle, None);
        }
    });
}
