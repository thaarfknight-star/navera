import React from 'react';
import { Archive, Copy, Trash2 } from 'lucide-react';
import type { FileEntry, FilePreview } from '../types';
import { formatBytes } from '../utils/i18n';

interface InspectorPanelProps {
  selected: FileEntry | null;
  preview: FilePreview | null;
  emptyLabel: string;
  onCopyPath: (path: string) => void;
  onCompressZip: (item: FileEntry) => void;
  onDelete: () => void;
}

export function InspectorPanel({
  selected,
  preview,
  emptyLabel,
  onCopyPath,
  onCompressZip,
  onDelete,
}: InspectorPanelProps) {
  return (
    <aside className="inspector-panel w-64 lg:w-72 shrink-0 p-3 flex flex-col overflow-hidden">
      {selected ? (
        <>
          <div className="pb-3 mb-3" style={{ borderBottom: '1px solid var(--border)' }}>
            <div className="text-xs font-semibold truncate" dir="auto">
              {selected.name}
            </div>
            <div className="text-[11px]" style={{ color: 'var(--text-muted)' }}>
              {selected.fileType} · {formatBytes(selected.sizeBytes)}
            </div>
          </div>
          {preview?.previewKind === 'image' && preview.mime ? (
            <div
              className="flex-1 rounded-xl overflow-hidden flex items-center justify-center p-2"
              style={{ background: 'var(--code-bg)', border: '1px solid var(--border)' }}
            >
              <img
                src={preview.content.startsWith('data:') ? preview.content : `data:${preview.mime};base64,${preview.content}`}
                alt={selected.name}
                className="max-w-full max-h-full object-contain rounded-lg"
              />
            </div>
          ) : (
            <pre
              className="flex-1 p-2.5 rounded-xl text-xs font-mono overflow-auto whitespace-pre-wrap select-text"
              style={{ background: 'var(--code-bg)', border: '1px solid var(--border)', color: 'var(--text-secondary)' }}
            >
              {preview?.content ?? 'Loading preview...'}
            </pre>
          )}
          <div className="grid grid-cols-3 gap-1.5 pt-2.5">
            <button
              onClick={() => onCopyPath(selected.path)}
              className="flex items-center justify-center gap-1 py-1.5 rounded-lg text-xs nav-hover"
              style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}
            >
              <Copy className="w-3 h-3" /> Path
            </button>
            <button
              onClick={() => onCompressZip(selected)}
              className="flex items-center justify-center gap-1 py-1.5 rounded-lg text-xs"
              style={{ background: 'var(--accent-soft)', color: 'var(--accent)' }}
            >
              <Archive className="w-3 h-3" /> ZIP
            </button>
            <button
              onClick={onDelete}
              className="flex items-center justify-center gap-1 py-1.5 rounded-lg text-xs bg-red-500/15 text-red-400 hover:bg-red-500/25"
            >
              <Trash2 className="w-3 h-3" /> Trash
            </button>
          </div>
        </>
      ) : (
        <div className="m-auto text-xs opacity-70 text-center px-4">{emptyLabel}</div>
      )}
    </aside>
  );
}
