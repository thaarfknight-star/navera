import React, { useEffect, useRef, useState } from 'react';
import { CornerDownLeft, FileText, Folder, RefreshCw, Zap } from 'lucide-react';
import {
  DEFAULT_CONFIG,
  getIndexStats,
  hideLauncher,
  indexAllDrives,
  loadConfig,
  onIndexReady,
  onLauncherShown,
  onThemeChanged,
  openInExplorer,
  openNative,
  searchIndex,
} from './api';
import type { IndexStats, NaveraConfig, SearchMatch, SearchResponse, SurfacePrefs } from './types';

function applySurfaceTheme(config: NaveraConfig) {
  const t = config.theme;
  const p: SurfacePrefs = config[t];
  const root = document.documentElement;
  root.setAttribute('data-theme', t);

  const frostFrac = p.frost / 100;
  const bezelFrac = p.bezel / 100;
  let frostBg: string;
  let panelBg: string;

  if (t === 'liquid') {
    const alpha = +(0.62 + frostFrac * 0.28).toFixed(3);
    const panelAlpha = +(0.44 + frostFrac * 0.24).toFixed(3);
    frostBg = `rgba(12, 16, 26, ${alpha})`;
    panelBg = `rgba(10, 14, 22, ${panelAlpha})`;
  } else if (t === 'carbon') {
    frostBg = `rgba(15, 18, 25, ${+Math.max(0.78, frostFrac).toFixed(3)})`;
    panelBg = `rgba(11, 14, 20, ${+(Math.max(0.78, frostFrac) * 0.86).toFixed(3)})`;
  } else {
    frostBg = `rgba(255, 255, 255, ${+Math.max(0.84, frostFrac).toFixed(3)})`;
    panelBg = `rgba(244, 247, 251, ${+(Math.max(0.84, frostFrac) * 0.9).toFixed(3)})`;
  }

  const sat = (1.35 + (p.refraction / 40) * 0.55).toFixed(2);
  const bri = (1.02 + (p.refraction / 40) * 0.08).toFixed(2);
  const effBlur = p.blur > 0 ? p.blur : p.refraction > 0 ? Math.max(8, Math.round(p.refraction * 0.6)) : 0;
  const backdrop = `blur(${effBlur}px) saturate(${sat}) brightness(${bri})`;
  const webkitBackdrop = `blur(${Math.max(p.blur, p.refraction > 0 ? 10 : p.blur)}px) saturate(1.6) brightness(1.06)`;

  const rimPx = +(bezelFrac * 2.5).toFixed(2);
  const rimAlpha = +(bezelFrac * 0.55).toFixed(2);
  const innerGlow = Math.round(bezelFrac * 20);
  const innerAlpha = +(bezelFrac * 0.25).toFixed(2);
  const outline = t === 'light' ? 'rgba(15, 23, 42, 0.16)' : 'rgba(255, 255, 255, 0.18)';
  const spec = `rgba(255, 255, 255, ${t === 'light' ? Math.min(0.9, rimAlpha) : rimAlpha})`;

  const shadow = [
    `inset 0 0 0 1px ${outline}`,
    `inset ${rimPx}px ${rimPx}px 0 ${spec}`,
    `inset 0 0 ${innerGlow}px rgba(255, 255, 255, ${innerAlpha})`,
    `0 12px 40px rgba(0, 0, 0, ${t === 'light' ? 0.18 : 0.38})`,
  ].join(', ');

  root.style.setProperty('--lg-radius', `${p.radius}px`);
  root.style.setProperty('--lg-frost-bg', frostBg);
  root.style.setProperty('--lg-panel-bg', panelBg);
  root.style.setProperty('--lg-backdrop', backdrop);
  root.style.setProperty('--lg-webkit-backdrop', webkitBackdrop);
  root.style.setProperty('--lg-shadow', shadow);
}

export default function LauncherApp() {
  const [config, setConfig] = useState<NaveraConfig>(DEFAULT_CONFIG);
  const [query, setQuery] = useState('');
  const [resp, setResp] = useState<SearchResponse | null>(null);
  const [stats, setStats] = useState<IndexStats | null>(null);
  const [reindexing, setReindexing] = useState(false);
  const [activeIdx, setActiveIdx] = useState(0);
  const inputRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    applySurfaceTheme(config);
  }, [config]);

  useEffect(() => {
    loadConfig().then(setConfig).catch(() => {});
    getIndexStats().then(setStats).catch(() => {});

    let unlistenShown: (() => void) | null = null;
    let unlistenReady: (() => void) | null = null;
    let unlistenTheme: (() => void) | null = null;

    onLauncherShown(() => {
      loadConfig().then(setConfig).catch(() => {});
      getIndexStats().then(setStats).catch(() => {});
      setQuery('');
      setActiveIdx(0);
      window.setTimeout(() => inputRef.current?.focus(), 20);
    }).then((fn) => {
      unlistenShown = fn;
    });

    onIndexReady((s) => setStats(s)).then((fn) => {
      unlistenReady = fn;
    });

    onThemeChanged((cfg) => setConfig(cfg)).then((fn) => {
      unlistenTheme = fn;
    });

    return () => {
      if (unlistenShown) unlistenShown();
      if (unlistenReady) unlistenReady();
      if (unlistenTheme) unlistenTheme();
    };
  }, []);

  const searchReqIdRef = useRef(0);
  useEffect(() => {
    const reqId = ++searchReqIdRef.current;
    const timer = window.setTimeout(() => {
      searchIndex(query)
        .then((r) => {
          if (reqId === searchReqIdRef.current) {
            setResp(r);
            setActiveIdx(0);
          }
        })
        .catch(() => {});
    }, 100);
    return () => window.clearTimeout(timer);
  }, [query]);

  const matches: SearchMatch[] = resp?.matches ?? [];

  const activateMatch = (m: SearchMatch, revealInExplorer: boolean) => {
    if (revealInExplorer || m.isDir) {
      openInExplorer(m.isDir ? m.path : m.parent);
    } else {
      openNative(m.path);
      hideLauncher();
    }
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === 'Escape') {
      e.preventDefault();
      hideLauncher();
    } else if (e.key === 'ArrowDown') {
      e.preventDefault();
      setActiveIdx((i) => Math.min(Math.max(0, matches.length - 1), i + 1));
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      setActiveIdx((i) => Math.max(0, i - 1));
    } else if (e.key === 'Enter') {
      e.preventDefault();
      if (matches[activeIdx]) {
        activateMatch(matches[activeIdx], e.ctrlKey || e.metaKey);
      } else if (resp?.calcResult) {
        navigator.clipboard?.writeText(resp.calcResult);
        hideLauncher();
      }
    }
  };

  const activePrefs = config[config.theme];

  return (
    <div className="h-screen w-screen p-2 flex flex-col select-none bg-transparent" onKeyDown={handleKeyDown}>
      <svg width="0" height="0" style={{ position: 'absolute', pointerEvents: 'none' }} aria-hidden="true">
        <defs>
          <filter id="lg-filter" x="-10%" y="-10%" width="120%" height="120%" colorInterpolationFilters="sRGB">
            <feTurbulence type="fractalNoise" baseFrequency="0.008 0.008" numOctaves={2} seed={7} result="noise" />
            <feGaussianBlur in="noise" stdDeviation="2.5" result="smoothNoise" />
            <feDisplacementMap in="SourceGraphic" in2="smoothNoise" scale={activePrefs.refraction} xChannelSelector="R" yChannelSelector="G" />
          </filter>
        </defs>
      </svg>

      <div className="glass-modal flex-1 min-h-0 flex flex-col overflow-hidden">
        {/* Search Header */}
        <div className="flex items-center gap-2.5 px-4 py-3.5" style={{ borderBottom: '1px solid var(--border)' }} data-tauri-drag-region>
          <Zap className="w-4 h-4 shrink-0" style={{ color: 'var(--accent)' }} />
          <input
            ref={inputRef}
            autoFocus
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Search NTFS files (e.g. ext:rs navera) or calculate (2^10)..."
            className="flex-1 bg-transparent outline-none text-sm"
            aria-label="Quick search input"
          />
          {resp && (
            <span className="font-mono text-xs opacity-75 shrink-0">
              {resp.elapsedMs.toFixed(1)} ms
            </span>
          )}
        </div>

        {/* Results */}
        <div className="flex-1 overflow-y-auto p-2 space-y-1" role="listbox" aria-label="Search results">
          {resp?.calcResult && (
            <button
              onClick={() => {
                navigator.clipboard?.writeText(resp.calcResult!);
                hideLauncher();
              }}
              className="w-full text-left px-3 py-2.5 rounded-xl text-sm font-mono flex items-center justify-between"
              style={{ background: 'var(--accent-soft)', color: 'var(--accent)' }}
            >
              <span>= {resp.calcResult}</span>
              <span className="text-xs font-sans opacity-85">Enter to copy</span>
            </button>
          )}
          {matches.map((m, idx) => (
            <div
              key={m.path}
              role="option"
              aria-selected={idx === activeIdx}
              onMouseEnter={() => setActiveIdx(idx)}
              onClick={(e) => activateMatch(m, e.ctrlKey || e.metaKey)}
              className="flex items-center justify-between gap-2 px-3 py-2 rounded-xl text-xs cursor-pointer nav-hover"
              style={{ background: idx === activeIdx ? 'var(--surface-active)' : undefined }}
            >
              <div className="flex items-center gap-2 min-w-0">
                {m.isDir ? (
                  <Folder className="w-4 h-4 shrink-0" style={{ color: 'var(--accent)' }} />
                ) : (
                  <FileText className="w-4 h-4 shrink-0" style={{ color: 'var(--accent-2)' }} />
                )}
                <span className="truncate font-medium" dir="auto">{m.name}</span>
              </div>
              <span className="font-mono text-[11px] opacity-75 truncate max-w-[240px]" dir="ltr">{m.parent}</span>
            </div>
          ))}
          {matches.length === 0 && !resp?.calcResult && (
            <div className="py-12 text-center text-xs opacity-70">
              No matching files found. Try <span className="font-mono">ext:rs</span> or re-index below.
            </div>
          )}
        </div>

        {/* Footer Status */}
        <div
          className="flex items-center justify-between px-3.5 py-2 text-xs"
          style={{ borderTop: '1px solid var(--border)', color: 'var(--text-muted)' }}
        >
          <div className="flex items-center gap-2">
            <span
              className="px-1.5 py-0.5 rounded font-mono uppercase text-[11px]"
              style={{ background: 'var(--accent-soft)', color: 'var(--accent)' }}
            >
              {stats?.source === 'ntfs-mft' ? 'NTFS MFT' : stats?.source === 'walk-fallback' ? 'FOLDER SCAN' : stats?.source ?? 'INDEX'}
            </span>
            <span className="font-mono">{(stats?.totalIndexed ?? resp?.totalIndexed ?? 0).toLocaleString()} items</span>
            <button
              disabled={reindexing}
              onClick={async () => {
                setReindexing(true);
                try {
                  const s = await indexAllDrives();
                  setStats(s);
                } finally {
                  setReindexing(false);
                }
              }}
              className="flex items-center gap-1 px-1.5 py-0.5 rounded nav-hover disabled:opacity-40"
              title="Rebuild NTFS Index"
            >
              <RefreshCw className={`w-3.5 h-3.5 ${reindexing ? 'animate-spin' : ''}`} />
              <span>Re-index</span>
            </button>
          </div>
          <div className="flex items-center gap-2 font-mono text-[11px]">
            <span className="flex items-center gap-0.5"><CornerDownLeft className="w-3 h-3" /> Open</span>
            <span>Ctrl+Enter Reveal</span>
            <span>Esc Close</span>
          </div>
        </div>
      </div>
    </div>
  );
}
