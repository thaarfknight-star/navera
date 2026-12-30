import React from 'react';
import { RotateCcw, X } from 'lucide-react';
import type {
  NaveraConfig,
  ShellReplacementStatus,
  SurfacePrefs,
  ThemeName,
  WindowsIntegrationStatus,
} from '../types';

interface SettingsDrawerProps {
  config: NaveraConfig;
  activePrefs: SurfacePrefs;
  winIntegration: WindowsIntegrationStatus;
  barVisible: boolean;
  shellStatus: ShellReplacementStatus;
  t: Record<string, string>;
  onClose: () => void;
  onReset: () => void;
  onSetTheme: (theme: ThemeName) => void;
  onUpdateSurface: (key: keyof SurfacePrefs, val: number) => void;
  onToggleContextMenu: (enabled: boolean) => void;
  onToggleDefaultExplorer: (enabled: boolean) => void;
  onToggleBar: () => void;
  onRestoreWindowsShell: () => void;
}

export function SettingsDrawer({
  config,
  activePrefs,
  winIntegration,
  barVisible,
  shellStatus,
  t,
  onClose,
  onReset,
  onSetTheme,
  onUpdateSurface,
  onToggleContextMenu,
  onToggleDefaultExplorer,
  onToggleBar,
  onRestoreWindowsShell,
}: SettingsDrawerProps) {
  return (
    <div className="fixed top-14 end-4 bottom-6 z-40 w-80 glass-modal overflow-hidden flex flex-col">
      <div className="flex items-center justify-between px-4 py-3" style={{ borderBottom: '1px solid var(--border)' }}>
        <div className="flex items-center gap-2">
          <span className="font-semibold text-sm">{t.settings}</span>
          <button
            onClick={onReset}
            className="flex items-center gap-1 px-2 py-0.5 rounded-lg text-xs nav-hover"
            style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}
          >
            <RotateCcw className="w-3 h-3" /> {t.reset}
          </button>
        </div>
        <button onClick={onClose} className="p-1 rounded-lg nav-hover" aria-label="Close settings">
          <X className="w-4 h-4" />
        </button>
      </div>
      <div className="p-4 space-y-4 text-xs overflow-y-auto">
        <div className="grid grid-cols-3 gap-1.5">
          {(['carbon', 'liquid', 'light'] as ThemeName[]).map((th) => (
            <button
              key={th}
              onClick={() => onSetTheme(th)}
              className="p-2 rounded-xl text-center font-medium nav-hover"
              style={{
                background: 'var(--surface)',
                border: `1px solid ${config.theme === th ? 'var(--accent)' : 'var(--border)'}`,
              }}
            >
              {th === 'liquid' ? 'Liquid Glass' : th === 'carbon' ? 'Carbon Rust' : 'Arctic Light'}
            </button>
          ))}
        </div>

        {(
          [
            ['Border Radius', 'radius', 0, 40, 'px'],
            ['Frost', 'frost', 0, 100, '%'],
            ['Blur', 'blur', 0, 36, 'px'],
            ['Refraction', 'refraction', 0, 40, ''],
            ['Bezel Depth', 'bezel', 0, 100, '%'],
          ] as const
        ).map(([label, key, min, max, unit]) => (
          <div key={key}>
            <div className="flex justify-between mb-1">
              <span className="font-semibold" style={{ color: 'var(--accent)' }}>
                {label}
              </span>
              <span className="font-mono text-xs">
                {activePrefs[key]}
                {unit}
              </span>
            </div>
            <input
              type="range"
              min={min}
              max={max}
              value={activePrefs[key]}
              onChange={(e) => onUpdateSurface(key, Number(e.target.value))}
              className="nav-slider"
              aria-label={label}
            />
          </div>
        ))}

        <div className="pt-3 space-y-2.5" style={{ borderTop: '1px solid var(--border)' }}>
          <div className="text-[11px] font-semibold uppercase tracking-wider" style={{ color: 'var(--text-muted)' }}>
            {t.windowsIntegration}
          </div>
          <label
            className="flex items-center justify-between gap-2 p-2.5 rounded-xl cursor-pointer"
            style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}
          >
            <div>
              <div className="font-medium">{t.contextMenu}</div>
              <div className="text-[11px] opacity-75">{t.contextMenuDesc}</div>
            </div>
            <input
              type="checkbox"
              checked={winIntegration.contextMenuEnabled}
              onChange={(e) => onToggleContextMenu(e.target.checked)}
            />
          </label>
          <label
            className="flex items-center justify-between gap-2 p-2.5 rounded-xl cursor-pointer"
            style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}
          >
            <div>
              <div className="font-medium">{t.defaultExplorer}</div>
              <div className="text-[11px] opacity-75">{t.defaultExplorerDesc}</div>
            </div>
            <input
              type="checkbox"
              checked={winIntegration.defaultExplorerEnabled}
              onChange={(e) => onToggleDefaultExplorer(e.target.checked)}
            />
          </label>
          <label
            className="flex items-center justify-between gap-2 p-2.5 rounded-xl cursor-pointer"
            style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}
          >
            <div>
              <div className="font-medium">{t.floatingBar}</div>
              <div className="text-[11px] opacity-75">{t.floatingBarDesc}</div>
            </div>
            <input type="checkbox" checked={barVisible} onChange={onToggleBar} />
          </label>
          {shellStatus.shellReplaced && (
            <div className="p-2.5 rounded-xl space-y-2" style={{ background: 'var(--surface)', border: '1px solid var(--accent)' }}>
              <div className="font-medium text-xs">Legacy Shell Replacement Active</div>
              <div className="text-[11px] opacity-80 leading-snug">
                Windows Explorer shell is currently overridden. Restore the default Windows taskbar &amp; desktop shell anytime:
              </div>
              <button
                onClick={onRestoreWindowsShell}
                className="w-full px-2 py-1.5 rounded-lg text-xs font-medium text-white"
                style={{ background: 'var(--accent)' }}
              >
                Restore Default Windows Shell
              </button>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
