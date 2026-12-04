import React, { useEffect, useState } from "react";
import { Info, Settings as Cog } from "lucide-react";
import { getAppInfo, updateSettings } from "../api/tauri";
import { t } from "../i18n";
import type { AppInfo, Config, ThemeId } from "../types/app";

type Tab = "general" | "about";

const THEMES: Array<{ id: ThemeId; key: string; color: string }> = [
  { id: "system", key: "themeSystem", color: "#475569" },
  { id: "dark", key: "themeDark", color: "#2563eb" },
  { id: "light", key: "themeLight", color: "#f8fafc" },
  { id: "emerald", key: "themeEmerald", color: "#10b981" },
  { id: "amethyst", key: "themeAmethyst", color: "#8b5cf6" },
  { id: "amber", key: "themeAmber", color: "#f59e0b" },
  { id: "rose", key: "themeRose", color: "#f43f5e" },
  { id: "ocean", key: "themeOcean", color: "#0ea5e9" },
  { id: "cyber", key: "themeCyber", color: "#06b6d4" },
  { id: "coffee", key: "themeCoffee", color: "#c08457" }
];

const INTERVALS = [30, 60, 120, 300, 600];

interface Props {
  config: Config;
  reload: () => void;
}

const Switch: React.FC<{ on: boolean; onChange: (v: boolean) => void }> = ({ on, onChange }) => (
  <button type="button" role="switch" aria-checked={on} className={`switch ${on ? "on" : ""}`} onClick={() => onChange(!on)}>
    <span className="switch-knob" />
  </button>
);

export const SettingsView: React.FC<Props> = ({ config, reload }) => {
  const lang = config.settings.language;
  const [tab, setTab] = useState<Tab>("general");
  const [info, setInfo] = useState<AppInfo | null>(null);

  useEffect(() => void getAppInfo().then(setInfo), []);

  const tabs: Array<{ id: Tab; label: string; icon: React.ReactNode }> = [
    { id: "general", label: t(lang, "tabGeneral"), icon: <Cog size={15} /> },
    { id: "about", label: t(lang, "tabAbout"), icon: <Info size={15} /> }
  ];

  return (
    <div className="settings-shell">
      <aside className="settings-side">
        <div className="settings-brand">
          <img src="/logo.png" alt="" />
          <div>
            {t(lang, "appTitle")}
            <small>{info ? info.version : ""}</small>
          </div>
        </div>
        {tabs.map((x) => (
          <button key={x.id} type="button" className={`nav-item ${tab === x.id ? "active" : ""}`} onClick={() => setTab(x.id)}>
            <span className="nav-item-left">{x.icon}<span>{x.label}</span></span>
          </button>
        ))}
      </aside>
      <main className="settings-main">
        {tab === "general" ? <General config={config} info={info} reload={reload} /> : <About lang={lang} info={info} />}
      </main>
    </div>
  );
};

const General: React.FC<{ config: Config; info: AppInfo | null; reload: () => void }> = ({ config, info, reload }) => {
  const lang = config.settings.language;
  const s = config.settings;
  const save = (next: typeof s) => void updateSettings(next).then(reload);
  const intervals = INTERVALS.includes(s.refreshSeconds) ? INTERVALS : [...INTERVALS, s.refreshSeconds].sort((a, b) => a - b);
  const fmt = (n: number) => (n % 60 === 0 ? `${n / 60} ${t(lang, "min")}` : `${n} ${t(lang, "sec")}`);
  return (
    <div className="stack">
      <h2>{t(lang, "tabGeneral")}</h2>
      <div className="card stack">
        <div className="row-between">
          <span>{t(lang, "language")}</span>
          <select className="tarus-select" value={s.language} onChange={(e) => save({ ...s, language: e.target.value as "tr" | "en" })}>
            <option value="tr">Türkçe</option>
            <option value="en">English</option>
          </select>
        </div>
        <div>
          <div style={{ marginBottom: 8 }}>{t(lang, "theme")}</div>
          <div className="theme-grid">
            {THEMES.map((th) => (
              <button key={th.id} type="button" className={`theme-btn ${s.theme === th.id ? "active" : ""}`} onClick={() => save({ ...s, theme: th.id })}>
                <span className="theme-dot" style={{ background: th.color }} />
                {t(lang, th.key)}
              </button>
            ))}
          </div>
        </div>
      </div>
      <div className="card stack">
        <div className="row-between">
          <div>
            <div>{t(lang, "startAtLogin")}</div>
            <div className="muted">{t(lang, "startAtLoginDesc")}</div>
          </div>
          <Switch on={s.startAtLogin} onChange={(v) => save({ ...s, startAtLogin: v })} />
        </div>
      </div>
      <div className="card stack">
        <div className="row-between">
          <div>
            <div>{t(lang, "notifyLow")}</div>
            <div className="muted">{t(lang, "notifyLowDesc")}</div>
          </div>
          <Switch on={s.notifyLow} onChange={(v) => save({ ...s, notifyLow: v })} />
        </div>
        <div className="row-between">
          <span>{t(lang, "threshold")}</span>
          <span className="level">
            <input className="tarus-range" type="range" min={5} max={50} step={5} value={s.lowThreshold} style={{ width: 140 }}
              onChange={(e) => save({ ...s, lowThreshold: Number(e.target.value) })} />
            <b>{s.lowThreshold}%</b>
          </span>
        </div>
        <div className="row-between">
          <div>
            <div>{t(lang, "trayShow")}</div>
            <div className="muted">{t(lang, "trayShowDesc")}</div>
          </div>
          <Switch on={s.trayShowLowest} onChange={(v) => save({ ...s, trayShowLowest: v })} />
        </div>
        <div className="row-between">
          <span>{t(lang, "refreshEvery")}</span>
          <select className="tarus-select" value={s.refreshSeconds} onChange={(e) => save({ ...s, refreshSeconds: Number(e.target.value) })}>
            {intervals.map((n) => <option key={n} value={n}>{fmt(n)}</option>)}
          </select>
        </div>
        <div className="row-between">
          <span>{t(lang, "showInternal")}</span>
          <Switch on={s.showInternal} onChange={(v) => save({ ...s, showInternal: v })} />
        </div>
      </div>
      <div className="muted">{t(lang, "readOnly")}</div>
      {info && (
        <div className="muted">
          {t(lang, "dataLocation")}: <span className="mono">{info.configPath}</span>
          {info.portable && <div>{t(lang, "portableOn")}</div>}
        </div>
      )}
    </div>
  );
};

const About: React.FC<{ lang: "tr" | "en"; info: AppInfo | null }> = ({ lang, info }) => (
  <div className="stack">
    <h2>{t(lang, "appTitle")}</h2>
    <div className="card stack">
      <p style={{ margin: 0 }}>{t(lang, "aboutDesc")}</p>
      <div className="muted">{t(lang, "version")}: {info?.version} · {t(lang, "platform")}: {info?.platform}</div>
      <div className="muted">{t(lang, "license")}</div>
      <div className="mono" style={{ color: "var(--link-blue)", fontSize: 12 }}>https://github.com/tarusatolye/batarya-yoneticisi</div>
      <div className="muted">tarus.tr</div>
    </div>
  </div>
);
