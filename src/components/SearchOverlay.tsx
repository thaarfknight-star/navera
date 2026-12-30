import React from 'react';
import { RefreshCw, Zap } from 'lucide-react';
import type { IndexStats, SearchMatch, SearchResponse } from '../types';

interface SearchOverlayProps {
  query: string;
  resp: SearchResponse | null;
  indexStats: IndexStats | null;
  hotkeyLabel: string;
  reindexing: boolean;
  t: Record<string, string>;
  onChangeQuery: (q: string) => void;
  onClose: () => void;
  onSelectMatch: (m: SearchMatch) => void;
  onReindex: () => void;
}

export function SearchOverlay({
  query,
  resp,
  indexStats,
  hotkeyLabel,
  reindexing,
  t,
  onChangeQuery,
  onClose,
  onSelectMatch,
  onReindex,
}: SearchOverlayProps) {
  return (
    <div className="fixed inset-0 z-50 flex items-start justify-center pt-20 bg-black/50 backdrop-blur-sm" onClick={onClose}>
      <div className="glass-modal w-full max-w-xl overflow-hidden" onClick={(e) => e.stopPropagation()}>
        <div className="flex items-center gap-2.5 px-4 py-3" style={{ borderBottom: '1px solid var(--border)' }}>
          <Zap className="w-4 h-4" style={{ color: 'var(--accent)' }} />
          <input
            autoFocus
            value={query}
            onChange={(e) => onChangeQuery(e.target.value)}
            placeholder={t.searchPlaceholder}
            className="flex-1 bg-transparent outline-none text-sm"
            aria-label="NTFS search input"
          />
          {resp && <span className="font-mono text-xs opacity-75">{resp.elapsedMs.toFixed(1)} ms</span>}
        </div>
        <div className="max-h-72 overflow-y-auto p-2 space-y-1">
          {resp?.calcResult && (
            <div className="px-3 py-2 rounded-xl text-xs font-mono" style={{ background: 'var(--accent-soft)', color: 'var(--accent)' }}>
              = {resp.calcResult}
            </div>
          )}
          {(resp?.matches ?? []).map((m) => (
            <div
              key={m.path}
              onClick={() => onSelectMatch(m)}
              className="flex items-center justify-between gap-2 px-3 py-2 rounded-xl text-xs cursor-pointer nav-hover"
            >
              <span className="truncate font-medium" dir="auto">
                {m.name}
              </span>
              <span className="font-mono text-[11px] opacity-70 truncate max-w-[220px]" dir="ltr">
                {m.parent}
              </span>
            </div>
          ))}
        </div>
        <div className="flex items-center justify-between px-4 py-2 text-xs" style={{ borderTop: '1px solid var(--border)', color: 'var(--text-muted)' }}>
          <div className="flex items-center gap-2">
            <span className="px-1.5 py-0.5 rounded font-mono uppercase text-[11px]" style={{ background: 'var(--accent-soft)', color: 'var(--accent)' }}>
              {indexStats?.source === 'ntfs-mft'
                ? 'NTFS MFT'
                : indexStats?.source === 'walk-fallback'
                ? 'FOLDER SCAN'
                : indexStats?.source ?? 'INDEX'}
            </span>
            <span className="font-mono">{(indexStats?.totalIndexed ?? resp?.totalIndexed ?? 0).toLocaleString()} items</span>
            <button
              disabled={reindexing}
              onClick={onReindex}
              className="flex items-center gap-1 px-1.5 py-0.5 rounded nav-hover disabled:opacity-40"
            >
              <RefreshCw className={`w-3.5 h-3.5 ${reindexing ? 'animate-spin' : ''}`} />
              <span>{t.reindex}</span>
            </button>
          </div>
          <span className="font-mono text-[11px]">
            Global: {hotkeyLabel} · ext:rs
          </span>
        </div>
      </div>
    </div>
  );
}
