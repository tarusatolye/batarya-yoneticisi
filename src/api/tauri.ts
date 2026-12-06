import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { AppInfo, Config, Settings, Snapshot } from "../types/app";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

// Tarayıcıda (npm run dev) arayüzü denemek için sahte veri (yalnız önizleme; uygulamada kullanılmaz)
const now = Math.floor(Date.now() / 1000);
const MOCK_SNAPSHOT: Snapshot = {
  scanning: false,
  scannedAt: now,
  devices: [
    { id: "1", name: "MX Master 3S", kind: "mouse", connection: "bluetooth", percent: 18, charging: false, supported: true, part: null, detail: null, source: "mock", updatedAt: now },
    { id: "2", name: "MX KEYS S", kind: "keyboard", connection: "bluetooth", percent: 50, charging: null, supported: true, part: null, detail: null, source: "mock", updatedAt: now },
    { id: "3", name: "Dock klavye", kind: "keyboard", connection: "dock", percent: 82, charging: true, supported: true, part: null, detail: null, source: "mock", updatedAt: now },
    { id: "4", name: "Gamepad", kind: "gamepad", connection: "bluetooth", percent: null, charging: null, supported: false, part: null, detail: null, source: "mock", updatedAt: now }
  ]
};
const MOCK_CONFIG: Config = {
  settings: { language: "tr", theme: "system", startAtLogin: false, lowThreshold: 20, notifyLow: true, trayMode: "none", refreshSeconds: 60, showInternal: true, autoUpdateCheck: true, lastUpdateCheck: 0 }
};
let mockConfig: Config = JSON.parse(JSON.stringify(MOCK_CONFIG));

export const getAppInfo = (): Promise<AppInfo> =>
  isTauriRuntime()
    ? invoke("get_app_info")
    : Promise.resolve({ version: "0.1.0", platform: "browser", portable: false, configPath: "(önizleme)" });

export const getConfig = (): Promise<Config> =>
  isTauriRuntime() ? invoke("get_config") : Promise.resolve(mockConfig);

export const getDevices = (): Promise<Snapshot> =>
  isTauriRuntime() ? invoke("get_devices") : Promise.resolve(MOCK_SNAPSHOT);

export const refreshDevices = (): Promise<void> =>
  isTauriRuntime() ? invoke("refresh_devices") : Promise.resolve();

export const updateSettings = (settings: Settings): Promise<Settings> => {
  if (!isTauriRuntime()) { mockConfig = { settings }; return Promise.resolve(settings); }
  return invoke("update_settings", { settings });
};

export const openExternal = (url: string) => isTauriRuntime() ? invoke<void>("open_external", { url }) : Promise.resolve(void window.open(url, "_blank"));
export const resizePopup = (height: number) => isTauriRuntime() ? invoke<void>("resize_popup", { height }) : Promise.resolve();
export const openSettings = (page?: string) => isTauriRuntime() ? invoke<void>("open_settings", { page }) : Promise.resolve();

/** Rust'ın ana pencereyi açarken gönderdiği sayfa olayı ("cihazlar" | "ayarlar" | "hakkinda"). */
export async function onNavigate(cb: (page: string) => void): Promise<UnlistenFn> {
  if (!isTauriRuntime()) return () => {};
  return listen<string>("navigate", (e) => cb(e.payload));
}

export async function onVurgu(cb: (id: string) => void): Promise<UnlistenFn> {
  if (!isTauriRuntime()) return () => {};
  return listen<string>("highlight-device", (e) => cb(e.payload));
}

export async function onEvent(name: string, cb: () => void): Promise<UnlistenFn> {
  if (!isTauriRuntime()) return () => {};
  return listen(name, cb);
}
