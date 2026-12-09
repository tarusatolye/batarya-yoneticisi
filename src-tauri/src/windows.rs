//! Windows arka ucu: Bluetooth pil özelliği (PnP `DEVPKEY_Bluetooth_Battery`), Win32_Battery,
//! kayıt defteri (girişte başlat, görev çubuğu teması).
//!
//! Bluetooth Classic (HFP pil göstergesi) ve BLE (GATT Battery Service 0x180F) cihazlarının pil
//! yüzdesini Windows, aygıt düğümünde `{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2` özelliği olarak
//! sunar; ayrı bir WinRT GATT oturumu açmadan bu değer okunur. Logitech alıcıları `hidpp.rs`'tedir.
//! NOT: Bu dosya macOS geliştirme makinesinde derlenip çalıştırılamadı (yalnız `cargo check --target`).

use crate::battery::{parse_windows_json, Device};
use std::ffi::c_void;
use std::os::windows::process::CommandExt;
use std::process::Command;
use windows::core::PCWSTR;
use windows::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegGetValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE,
    REG_SZ, RRF_RT_REG_DWORD,
};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

const SCRIPT: &str = r#"
$ErrorActionPreference='SilentlyContinue'
[Console]::OutputEncoding=[System.Text.Encoding]::UTF8
$key='{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2'
$connKey='{83DA6326-97A6-4088-9453-A1923F573B29} 15'
$bt=@()
$dev=@{}
Get-PnpDevice -PresentOnly | Where-Object { $_.Status -eq 'OK' -and $_.InstanceId -match '^(BTHENUM|BTHLE|BTH\\|HID\\)' } | ForEach-Object { $dev[$_.InstanceId]=$_ }
# Aygıt başına ayrı çağrı ~30 sn sürüyor; hepsini tek boru hattında sor.
$dev.Values | Get-PnpDeviceProperty -KeyName $key | Where-Object { $_.Type -ne 'Empty' -and $_.Data -ne $null } | ForEach-Object {
  $c = Get-PnpDeviceProperty -InstanceId $_.InstanceId -KeyName $connKey
  if ($c -and $c.Data -ne $null -and -not [bool]$c.Data) { return }
  $x = $dev[$_.InstanceId]
  $bt += [pscustomobject]@{ id=$x.InstanceId; name=$x.FriendlyName; cls=$x.Class; pct=[int]$_.Data }
}
$b = Get-CimInstance Win32_Battery | Select-Object -First 1
$batt = $null
if ($b -and $b.EstimatedChargeRemaining -ne $null) { $batt = [pscustomobject]@{ pct=[int]$b.EstimatedChargeRemaining; status=[int]$b.BatteryStatus } }
ConvertTo-Json -InputObject ([pscustomobject]@{ bt=@($bt); batt=$batt; host=$env:COMPUTERNAME }) -Compress -Depth 4
"#;

pub fn read_devices() -> Vec<Device> {
    let out = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", SCRIPT])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    match out {
        Ok(o) => parse_windows_json(String::from_utf8_lossy(&o.stdout).trim()),
        Err(_) => vec![],
    }
}

pub fn attach_console() {
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

/// Görev çubuğu açık temada mı? (tepsi simgesi rengi için)
pub fn taskbar_is_light() -> bool {
    let sub = wide("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
    let val = wide("SystemUsesLightTheme");
    let mut data: u32 = 0;
    let mut cb: u32 = std::mem::size_of::<u32>() as u32;
    let r = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(sub.as_ptr()),
            PCWSTR(val.as_ptr()),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut data as *mut u32 as *mut c_void),
            Some(&mut cb),
        )
    };
    r.is_ok() && data == 1
}

/// Girişte başlat: HKCU\...\Run
pub fn set_login_item(enabled: bool) {
    let sub = wide("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    let name = wide("BataryaYoneticisi");
    let mut hkey = HKEY::default();
    unsafe {
        if RegOpenKeyExW(HKEY_CURRENT_USER, PCWSTR(sub.as_ptr()), 0, KEY_SET_VALUE, &mut hkey).is_err() {
            return;
        }
        if enabled {
            if let Ok(exe) = std::env::current_exe() {
                let cmd = format!("\"{}\" --login", exe.to_string_lossy());
                let w: Vec<u16> = wide(&cmd);
                let bytes = std::slice::from_raw_parts(w.as_ptr() as *const u8, w.len() * 2);
                let _ = RegSetValueExW(hkey, PCWSTR(name.as_ptr()), 0, REG_SZ, Some(bytes));
            }
        } else {
            let _ = RegDeleteValueW(hkey, PCWSTR(name.as_ptr()));
        }
        let _ = RegCloseKey(hkey);
    }
}
