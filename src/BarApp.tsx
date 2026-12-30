import React, { useEffect, useState } from 'react';
import { Download, FileText, Folder, Monitor, X, Zap } from 'lucide-react';
import {
  DEFAULT_CONFIG,
  focusMain,
  getSpecialFolders,
  hideBar,
  loadConfig,
  onThemeChanged,
  openInExplorer,
  toggleLauncher,
} from './api';
import type { NaveraConfig, SpecialFolder, SurfacePrefs } from './types';

function applySurfaceTheme(config: NaveraConfig) {
  const t = config.theme;
  const p: SurfacePrefs = config[t];
  const root = document.documentElement;
  root.setAttribute('data-theme', t);

  const frostFrac = p.frost / 100;
  const bezelFrac = p.bezel / 100;
  let frostBg: string;

  if (t === 'liquid') {
    frostBg = `rgba(255, 255, 255, ${+(frostFrac * 0.28).toFixed(3)})`;
  } else if (t === 'carbon') {
    frostBg = `rgba(15, 18, 25, ${+frostFrac.toFixed(3)})`;
  } else {
    frostBg = `rgba(255, 255, 255, ${+frostFrac.toFixed(3)})`;
  }

  const sat = (1.35 + (p.refraction / 40) * 0.55).toFixed(2);
  const bri = (1.03 + (p.refraction / 40) * 0.12).toFixed(2);
  const effBlur = p.blur > 0 ? p.blur : p.refraction > 0 ? Math.max(6, Math.round(p.refraction * 0.5)) : 0;
  const backdrop = `blur(${effBlur}px) saturate(${sat}) brightness(${bri})`;
  const webkitBackdrop = `blur(${Math.max(p.blur, p.refraction > 0 ? 8 : p.blur)}px) saturate(1.8) brightness(1.15) contrast(1.05)`;

  const rimPx = +(bezelFrac * 3).toFixed(2);
  const rimAlpha = +bezelFrac.toFixed(2);
  const innerGlow = Math.round(bezelFrac * 24);
  const innerAlpha = +(bezelFrac * 0.4).toFixed(2);
  const outline = t === 'light' ? 'rgba(15, 23, 42, 0.14)' : 'rgba(255, 255, 255, 0.15)';
  const spec = `rgba(255, 255, 255, ${t === 'light' ? Math.min(0.95, rimAlpha) : rimAlpha})`;

  const shadow = [
    `inset 0 0 0 1px ${outline}`,
    `inset ${rimPx}px ${rimPx}px 0 ${spec}`,
    `inset 0 0 ${innerGlow}px rgba(255, 255, 255, ${innerAlpha})`,
    `0 8px 32px rgba(0, 0, 0, ${t === 'light' ? 0.14 : 0.25})`,
  ].join(', ');

  root.style.setProperty('--lg-radius', `${Math.min(p.radius, 22)}px`);
  root.style.setProperty('--lg-frost-bg', frostBg);
  root.style.setProperty('--lg-backdrop', backdrop);
  root.style.setProperty('--lg-webkit-backdrop', webkitBackdrop);
  root.style.setProperty('--lg-shadow', shadow);
}

export default function BarApp() {
  const [config, setConfig] = useState<NaveraConfig>(DEFAULT_CONFIG);
  const [folders, setFolders] = useState<SpecialFolder[]>([]);
  const [now, setNow] = useState(() => new Date());

  useEffect(() => {
    applySurfaceTheme(config);
  }, [config]);

  useEffect(() => {
    loadConfig().then(setConfig).catch(() => {});
    getSpecialFolders().then((f) => setFolders(f.slice(0, 3))).catch(() => {});
    let unlistenTheme: (() => void) | null = null;
    onThemeChanged((cfg) => setConfig(cfg)).then((fn) => {
      unlistenTheme = fn;
    });
    const timer = window.setInterval(() => setNow(new Date()), 1000);
    return () => {
      window.clearInterval(timer);
      if (unlistenTheme) unlistenTheme();
    };
  }, []);

  const iconFor = (id: string) => {
    if (id === 'desktop') return <Monitor className="w-3.5 h-3.5" />;
    if (id === 'downloads') return <Download className="w-3.5 h-3.5" />;
    if (id === 'documents') return <FileText className="w-3.5 h-3.5" />;
    return <Folder className="w-3.5 h-3.5" />;
  };

  return (
    <div className="h-screen w-screen px-2 py-1 flex items-center select-none bg-transparent">
      <div
        className="glass-modal w-full h-full px-3 flex items-center justify-between gap-2 text-xs"
        data-tauri-drag-region
      >
        <div className="flex items-center gap-1.5">
          <button
            onClick={() => focusMain()}
            className="px-2 py-1 rounded-lg font-semibold tracking-tight nav-hover"
            style={{ color: 'var(--accent)' }}
            aria-label="Open Navera main window"
          >
            Navera
          </button>
          <button
            onClick={() => toggleLauncher()}
            className="flex items-center gap-1 px-2 py-1 rounded-lg nav-hover"
            style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}
            title="Open Quick Search (Alt+Space)"
            aria-label="Open Quick Search"
          >
            <Zap className="w-3.5 h-3.5" style={{ color: 'var(--accent)' }} />
            <span>Search</span>
            <span className="font-mono text-[11px] opacity-70">Alt+Space</span>
          </button>
        </div>

        <div className="flex items-center gap-1">
          {folders.map((sf) => (
            <button
              key={sf.id}
              onClick={() => openInExplorer(sf.path)}
              className="flex items-center gap-1 px-2 py-1 rounded-lg nav-hover"
              title={`Open ${sf.label} in Navera`}
            >
              {iconFor(sf.id)}
              <span dir="auto">{sf.label}</span>
            </button>
          ))}
        </div>

        <div className="flex items-center gap-2">
          <span className="font-mono text-xs opacity-90">
            {now.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}
          </span>
          <button
            onClick={() => hideBar()}
            className="p-1 rounded-lg nav-hover opacity-80 hover:opacity-100"
            title="Hide Navera Bar"
            aria-label="Hide Navera Bar"
          >
            <X className="w-3.5 h-3.5" />
          </button>
        </div>
      </div>
    </div>
  );
}
