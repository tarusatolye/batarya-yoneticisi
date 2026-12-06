import React, { useCallback, useEffect, useState } from "react";
import {
  BatteryCharging, Bluetooth, Gamepad2, Headphones, Keyboard, Laptop, Mouse, Tablet, Usb, Circle
} from "lucide-react";
import { getDevices, onEvent } from "../api/tauri";
import { t } from "../i18n";
import type { Device, LanguageId, Snapshot } from "../types/app";
import { IlerlemeCubugu, Kart } from "./ayarlar";

// Tek ikon boyutu: 16 px, çizgi 2 (masaüstü standardı §3A).
export const IKON = 16;
export const CIZGI = 2;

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

export const CihazSatiri: React.FC<{ d: Device; lang: LanguageId; low: number; nowSec: number; vurgu?: boolean }> = ({ d, lang, low, nowSec, vurgu }) => {
  const pct = d.percent;
  const isLow = d.supported && pct !== null && pct <= low && !d.charging;
  const part = d.part ? ` · ${t(lang, d.part)}` : "";
  return (
    <Kart className={`dev ${isLow ? "dev-low" : ""} ${vurgu ? "dev-vurgu" : ""}`}>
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
          <IlerlemeCubugu deger={pct} durum={isLow ? "dusuk" : "vurgu"} etiket={`${d.name} ${pct}%`} className="bm-pil" />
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
    </Kart>
  );
};

/** Cihaz listesi durumu: ilk yükleme, devices-changed olayı, odak ve 10 sn'lik "az önce" sayacı. */
export function useCihazlar() {
  const [snap, setSnap] = useState<Snapshot | null>(null);
  const [nowSec, setNowSec] = useState(() => Math.floor(Date.now() / 1000));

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

  const devices = snap?.devices ?? [];
  const scanning = snap?.scanning ?? true;
  const first = !snap || (snap.scannedAt === null && snap.scanning);
  return { devices, scanning, first, nowSec };
}
