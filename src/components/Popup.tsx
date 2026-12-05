import React, { useCallback, useEffect, useRef, useState } from "react";
import {
  BatteryCharging, Bluetooth, Gamepad2, Headphones, Keyboard, Laptop, Mouse, RefreshCw, Settings, Tablet, Usb, Circle, BatteryWarning
} from "lucide-react";
import { getDevices, onEvent, openSettings, refreshDevices, resizePopup } from "../api/tauri";
import { t, tv } from "../i18n";
import type { Config, Device, LanguageId, Snapshot } from "../types/app";
import { BosDurum, Dugme, SimgeDugmesi, UygulamaKabugu } from "./ayarlar";

// Tek ikon boyutu: 16 px, çizgi 2 (masaüstü standardı §3A).
const IKON = 16;
const CIZGI = 2;

const ICONS: Record<string, React.ReactNode> = {
  keyboard: <Keyboard size={IKON} strokeWidth={CIZGI} />,
  mouse: <Mouse size={IKON} strokeWidth={CIZGI} />,
  trackpad: <Tablet size={IKON} strokeWidth={CIZGI} />,
  headset: <Headphones size={IKON} strokeWidth={CIZGI} />,
  gamepad: <Gamepad2 size={IKON} strokeWidth={CIZGI} />,
  computer: <Laptop size={IKON} strokeWidth={CIZGI} />,
  other: <Circle size={IKON} strokeWidth={CIZGI} />
};

function ago(lang: LanguageId, ts: number, nowSec: number): string {
  const d = Math.max(0, nowSec - ts);
  if (d < 10) return t(lang, "justNow");
  if (d < 60) return `${d} ${t(lang, "secondsAgo")}`;
  return `${Math.floor(d / 60)} ${t(lang, "minutesAgo")}`;
}

const Row: React.FC<{ d: Device; lang: LanguageId; low: number; nowSec: number }> = ({ d, lang, low, nowSec }) => {
  const pct = d.percent;
  const isLow = d.supported && pct !== null && pct <= low && !d.charging;
  const part = d.part ? ` · ${t(lang, d.part)}` : "";
  return (
    <div className={`dev ${isLow ? "dev-low" : ""}`}>
      <div className="dev-icon">{ICONS[d.kind] ?? ICONS.other}</div>
      <div className="dev-main">
        <div className="dev-name">{d.name}{part}</div>
        <div className="dev-sub">
          {d.connection === "bluetooth" ? <Bluetooth size={IKON} strokeWidth={CIZGI} /> : d.connection === "dock" ? <Usb size={IKON} strokeWidth={CIZGI} /> : <Laptop size={IKON} strokeWidth={CIZGI} />}
          <span>{t(lang, d.connection)}</span>
          <span>·</span>
          {d.supported && pct !== null ? (
            <span>{ago(lang, d.updatedAt, nowSec)}</span>
          ) : (
            <span title={t(lang, "unsupportedHint")}>{t(lang, "unsupported")}</span>
          )}
        </div>
        {d.supported && pct !== null && (
          <div className="bar"><div className={`bar-fill ${isLow ? "bar-low" : ""}`} style={{ "--pil-dolu": `${pct}%` } as React.CSSProperties} /></div>
        )}
      </div>
      <div className="dev-pct">
        {d.supported && pct !== null ? (
          <>
            {d.charging && <BatteryCharging size={IKON} strokeWidth={CIZGI} className="dev-charge" aria-label={t(lang, "charging")} />}
            <span>{pct}%</span>
          </>
        ) : (
          <span className="dev-na">—</span>
        )}
      </div>
    </div>
  );
};

export const Popup: React.FC<{ config: Config; newVersion?: string | null }> = ({ config, newVersion }) => {
  const lang = config.settings.language;
  const [snap, setSnap] = useState<Snapshot | null>(null);
  const [nowSec, setNowSec] = useState(() => Math.floor(Date.now() / 1000));
  const shell = useRef<HTMLDivElement>(null);

  const reload = useCallback(() => {
    void getDevices().then(setSnap);
    setNowSec(Math.floor(Date.now() / 1000));
  }, []);

  useEffect(() => {
    reload();
    let un: (() => void) | undefined;
    void onEvent("devices-changed", reload).then((u) => (un = u));
    window.addEventListener("focus", reload);
    const tick = window.setInterval(() => setNowSec(Math.floor(Date.now() / 1000)), 10000);
    return () => {
      un?.();
      window.removeEventListener("focus", reload);
      window.clearInterval(tick);
    };
  }, [reload]);

  // İçeriğe göre pencere boyutu
  useEffect(() => {
    const el = shell.current;
    if (!el) return;
    const send = () => void resizePopup(Math.ceil(el.getBoundingClientRect().height));
    const ro = new ResizeObserver(send);
    ro.observe(el);
    send();
    return () => ro.disconnect();
  }, []);

  const devices = snap?.devices ?? [];
  const scanning = snap?.scanning ?? true;
  const first = !snap || (snap.scannedAt === null && snap.scanning);

  const logo = <img src="/logo.png" alt="" />;
  const bos = !first && devices.length === 0;
  return (
    <div ref={shell} className="bm-kabuk-kok">
      <UygulamaKabugu
        kip="kompakt" uygulama={t(lang, "appTitle")} simge={logo}
        baslikSag={
          <>
            <SimgeDugmesi simge={RefreshCw} etiket={t(lang, "refresh")} className={scanning ? "spin" : ""} onClick={() => void refreshDevices()} />
            <SimgeDugmesi simge={Settings} etiket={t(lang, "settings")} onClick={() => void openSettings()} />
          </>
        }
        durum={<span>{first ? t(lang, "scanning") : `${devices.length} ${t(lang, "deviceCount")}`}</span>}
      >
        {first && devices.length === 0 && <div className="pop-empty">{t(lang, "scanning")}</div>}
        {bos && (
          <BosDurum
            kompakt simge={BatteryWarning} baslik={t(lang, "noDevicesTitle")} aciklama={t(lang, "noDevices")}
            eylem={<Dugme gorunum="birincil" simge={RefreshCw} onClick={() => void refreshDevices()}>{t(lang, "refresh")}</Dugme>}
          />
        )}
        {devices.map((d) => (
          <Row key={d.id} d={d} lang={lang} low={config.settings.lowThreshold} nowSec={nowSec} />
        ))}
        {newVersion && (
          <button type="button" className="pop-guncelleme" onClick={() => void openSettings()}>
            {tv(lang, "updateBanner", newVersion)}
          </button>
        )}
      </UygulamaKabugu>
    </div>
  );
};
