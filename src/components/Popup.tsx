import React, { useEffect, useRef, useState } from "react";
import { BatteryWarning, Download, RefreshCw, Settings } from "lucide-react";
import { onVurgu, openSettings, refreshDevices, resizePopup } from "../api/tauri";
import { t, tv } from "../i18n";
import type { Config } from "../types/app";
import { BosDurum, Dugme, SimgeDugmesi, UygulamaKabugu } from "./ayarlar";
import { CihazSatiri, useCihazlar } from "./Cihazlar";

export const Popup: React.FC<{ config: Config; newVersion?: string | null }> = ({ config, newVersion }) => {
  const lang = config.settings.language;
  const { devices, scanning, first, nowSec } = useCihazlar();
  const shell = useRef<HTMLDivElement>(null);
  // Tepsideki cihaz simgesine tıklanınca o cihaz kısa süre vurgulanır
  const [vurgu, setVurgu] = useState<string | null>(null);
  useEffect(() => {
    let un: (() => void) | undefined;
    let zaman: number | undefined;
    void onVurgu((id) => {
      setVurgu(id);
      window.clearTimeout(zaman);
      zaman = window.setTimeout(() => setVurgu(null), 4000);
    }).then((u) => (un = u));
    return () => { un?.(); window.clearTimeout(zaman); };
  }, []);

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

  const logo = <img src="/logo.png" alt="" />;
  const bos = !first && devices.length === 0;
  return (
    <div ref={shell} className="bm-kabuk-kok">
      <UygulamaKabugu
        kip="kompakt" uygulama={t(lang, "appTitle")} simge={logo} surum=""
        baslikSag={
          <>
            <SimgeDugmesi simge={RefreshCw} etiket={t(lang, "refresh")} className={scanning ? "animate-spin" : ""} onClick={() => void refreshDevices()} />
            <SimgeDugmesi simge={Settings} etiket={t(lang, "settings")} onClick={() => void openSettings("ayarlar")} />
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
          <CihazSatiri key={d.id} d={d} lang={lang} low={config.settings.lowThreshold} nowSec={nowSec} vurgu={vurgu === d.id} />
        ))}
        {newVersion && (
          <Dugme gorunum="birincil" simge={Download} className="pop-guncelleme" onClick={() => void openSettings("hakkinda")}>
            {tv(lang, "updateBanner", newVersion)}
          </Dugme>
        )}
      </UygulamaKabugu>
    </div>
  );
};
