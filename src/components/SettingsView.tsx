import React, { useEffect, useState } from "react";
import { getAppInfo, openExternal, updateSettings } from "../api/tauri";
import { t } from "../i18n";
import { checkForUpdate, downloadAndInstall, restart, type UpdateState } from "../updater";
import type { AppInfo, Config } from "../types/app";
import {
  Anahtar, AyarBolumu, AyarlarSayfasi, AyarSatiri, GenelBolumu, GuncellemeKarti, HakkindaBolumu, Secim, TemaBolumu
} from "./ayarlar";

// Ayarlar penceresi: ortak kit (masaüstü standardı §3A). Kayıt anında; Kaydet/Vazgeç yok.
const REPO_URL = "https://github.com/tarusatolye/batarya-yoneticisi";
const SOZLESME_URL = `${REPO_URL}/blob/main/KULLANIM-SOZLESMESI.md`;
// Üçüncü taraf yazılımlar (lisanslar paket meta verisinden).
const UCUNCU_TARAF = [
  { ad: "Tauri", lisans: "Apache-2.0 / MIT", url: "https://github.com/tauri-apps/tauri" },
  { ad: "React", lisans: "MIT", url: "https://github.com/facebook/react" },
  { ad: "lucide-react", lisans: "ISC", url: "https://github.com/lucide-icons/lucide" },
  { ad: "Tailwind CSS", lisans: "MIT", url: "https://github.com/tailwindlabs/tailwindcss" },
  { ad: "hidapi (Rust)", lisans: "MIT", url: "https://github.com/ruslin/hidapi-rs" },
  { ad: "serde / serde_json", lisans: "MIT / Apache-2.0", url: "https://github.com/serde-rs/serde" },
  { ad: "core-foundation (Rust)", lisans: "MIT / Apache-2.0", url: "https://github.com/servo/core-foundation-rs" }
];

const INTERVALS = [30, 60, 120, 300, 600];
const LEGACY_THEMES: Record<string, string> = {
  dark: "karanlik", light: "modern", emerald: "forest", amethyst: "violet",
  amber: "sunset", rose: "sunset", cyber: "ocean", coffee: "sand"
};

interface Props {
  config: Config;
  reload: () => void;
}

export const SettingsView: React.FC<Props> = ({ config, reload }) => {
  const s = config.settings;
  const lang = s.language;
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [durum, setDurum] = useState<UpdateState>({ kind: "idle" });
  useEffect(() => void getAppInfo().then(setInfo), []);

  const save = (next: typeof s) => void updateSettings(next).then(reload);
  const intervals = INTERVALS.includes(s.refreshSeconds) ? INTERVALS : [...INTERVALS, s.refreshSeconds].sort((a, b) => a - b);
  const fmt = (n: number) => (n % 60 === 0 ? `${n / 60} ${t(lang, "min")}` : `${n} ${t(lang, "sec")}`);
  const logo = <img src="/logo.png" alt="" />;

  const denetle = async () => {
    setDurum({ kind: "checking" });
    try {
      const u = await checkForUpdate();
      void updateSettings({ ...s, lastUpdateCheck: Date.now() }).then(reload);
      if (!u) return setDurum({ kind: "none" });
      setDurum({ kind: "downloading", version: u.version, percent: null });
      await downloadAndInstall((percent) => setDurum({ kind: "downloading", version: u.version, percent }));
      setDurum({ kind: "ready", version: u.version });
    } catch (e) {
      console.error(e);
      setDurum({ kind: "error", message: String(e) });
    }
  };

  const pil = (
    <>
      <AyarBolumu aciklama={t(lang, "readOnly")}>
        <AyarSatiri etiket={t(lang, "notifyLow")} aciklama={t(lang, "notifyLowDesc")}>
          <Anahtar acik={s.notifyLow} onDegis={(v) => save({ ...s, notifyLow: v })} etiket={t(lang, "notifyLow")} />
        </AyarSatiri>
        <AyarSatiri etiket={t(lang, "threshold")}>
          <span className="bm-esik">
            <input
              className="tarus-kaydirici" type="range" min={5} max={50} step={5} value={s.lowThreshold}
              aria-label={t(lang, "threshold")}
              style={{ "--kaydirici-dolu": `${((s.lowThreshold - 5) / 45) * 100}%` } as React.CSSProperties}
              onChange={(e) => save({ ...s, lowThreshold: Number(e.target.value) })}
            />
            <b>{s.lowThreshold}%</b>
          </span>
        </AyarSatiri>
        <AyarSatiri etiket={t(lang, "trayShow")} aciklama={t(lang, "trayShowDesc")}>
          <Anahtar acik={s.trayShowLowest} onDegis={(v) => save({ ...s, trayShowLowest: v })} etiket={t(lang, "trayShow")} />
        </AyarSatiri>
        <AyarSatiri etiket={t(lang, "refreshEvery")}>
          <Secim
            deger={String(s.refreshSeconds)} etiket={t(lang, "refreshEvery")}
            onDegis={(v) => save({ ...s, refreshSeconds: Number(v) })}
            secenekler={intervals.map((n) => ({ value: String(n), label: fmt(n) }))}
          />
        </AyarSatiri>
        <AyarSatiri etiket={t(lang, "showInternal")}>
          <Anahtar acik={s.showInternal} onDegis={(v) => save({ ...s, showInternal: v })} etiket={t(lang, "showInternal")} />
        </AyarSatiri>
      </AyarBolumu>
    </>
  );

  return (
    <AyarlarSayfasi
      dil={lang} uygulama={t(lang, "appTitle")} simge={logo} surum={info?.version ?? ""}
      tema={<TemaBolumu dil={lang} tema={LEGACY_THEMES[s.theme] ?? s.theme} onDegis={(th) => save({ ...s, theme: th })} />}
      genel={
        <GenelBolumu
          dil={lang} onDil={(l) => save({ ...s, language: l })}
          giristeBaslat={s.startAtLogin} onGiristeBaslat={(v) => save({ ...s, startAtLogin: v })}
          ayarDosyasi={info ? info.configPath + (info.portable ? ` (${t(lang, "portableOn")})` : "") : undefined}
        />
      }
      ozel={[{ id: "pil", tur: "pil", ad: t(lang, "tabPil"), icerik: pil }]}
      hakkinda={
        <HakkindaBolumu
          dil={lang} uygulama={t(lang, "appTitle")} simge={logo} surum={info?.version ?? ""}
          aciklama={t(lang, "aboutDesc")} depoUrl={REPO_URL} sozlesmeUrl={SOZLESME_URL}
          ucuncuTaraf={UCUNCU_TARAF} onBaglanti={(url) => void openExternal(url)}
          guncelleme={
            <GuncellemeKarti
              dil={lang} durum={durum} otomatik={s.autoUpdateCheck}
              onOtomatik={(v) => save({ ...s, autoUpdateCheck: v })}
              onDenetle={() => void denetle()} onYenidenBaslat={() => void restart()}
            />
          }
        />
      }
    />
  );
};
