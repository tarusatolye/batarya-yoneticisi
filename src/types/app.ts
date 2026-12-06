export type LanguageId = "tr" | "en";
export type ThemeId = "system" | "karanlik" | "modern" | "sage" | "ocean" | "forest" | "sunset" | "violet" | "sand";
export type DeviceKind = "keyboard" | "mouse" | "trackpad" | "headset" | "gamepad" | "computer" | "other";
export type Connection = "bluetooth" | "dock" | "internal";

export interface Device {
  id: string;
  name: string;
  kind: DeviceKind;
  connection: Connection;
  percent: number | null;
  charging: boolean | null;
  supported: boolean;
  part: "left" | "right" | "case" | null;
  detail: string | null;
  source: string;
  updatedAt: number;
}

export interface Snapshot {
  devices: Device[];
  scanning: boolean;
  scannedAt: number | null;
}

export interface Settings {
  language: LanguageId;
  theme: ThemeId;
  startAtLogin: boolean;
  lowThreshold: number;
  notifyLow: boolean;
  /** Tepside cihaz simgeleri: "none" (yalnız uygulama simgesi) | "each" (her cihaz ayrı) */
  trayMode: "none" | "each";
  refreshSeconds: number;
  showInternal: boolean;
  autoUpdateCheck: boolean;
  lastUpdateCheck: number;
}

export interface Config {
  settings: Settings;
}

export interface AppInfo {
  version: string;
  platform: string;
  portable: boolean;
  configPath: string;
}
