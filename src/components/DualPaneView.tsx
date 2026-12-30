import React from 'react';
import { ArrowUp, FileText, Folder } from 'lucide-react';
import type { DirListing, FileEntry } from '../types';
import { formatBytes } from '../utils/i18n';

interface DualPaneViewProps {
  secondaryPath: string;
  secondaryListing: DirListing | null;
  secondarySelected: FileEntry | null;
  editingSecondaryPath: boolean;
  secondaryPathDraft: string;
  primarySelectedCount: number;
  dragOverPath: string | null;
  onSetSecondaryPath: (path: string) => void;
  onSelectSecondary: (item: FileEntry | null) => void;
  onOpenNative: (path: string) => void;
  onStartEditPath: () => void;
  onChangePathDraft: (val: string) => void;
  onFinishEditPath: (commit: boolean) => void;
  onTransferToSecondary: (mode: 'copy' | 'move') => void;
  onTransferToPrimary: (mode: 'copy' | 'move') => void;
  onDragStart: (e: React.DragEvent, item: FileEntry) => void;
  onDragOverPath: (path: string | null) => void;
  onDropTo: (e: React.DragEvent, destDir: string) => void;
}

export function DualPaneView({
  secondaryPath,
  secondaryListing,
  secondarySelected,
  editingSecondaryPath,
  secondaryPathDraft,
  primarySelectedCount,
  dragOverPath,
  onSetSecondaryPath,
  onSelectSecondary,
  onOpenNative,
  onStartEditPath,
  onChangePathDraft,
  onFinishEditPath,
  onTransferToSecondary,
  onTransferToPrimary,
  onDragStart,
  onDragOverPath,
  onDropTo,
}: DualPaneViewProps) {
  return (
    <div className="flex-1 flex flex-col min-w-0 overflow-hidden" style={{ borderInlineStart: '1px solid var(--border)' }}>
      <div className="flex items-center justify-between gap-1.5 px-2.5 py-1.5 text-xs" style={{ borderBottom: '1px solid var(--border)' }}>
        <div className="flex items-center gap-1 min-w-0 flex-1">
          <button
            disabled={!secondaryListing?.parent}
            onClick={() => secondaryListing?.parent && onSetSecondaryPath(secondaryListing.parent)}
            className="p-1 rounded-lg nav-hover disabled:opacity-30 shrink-0"
            title="Up One Level"
            aria-label="Secondary pane up one level"
          >
            <ArrowUp className="w-3.5 h-3.5" />
          </button>
          {editingSecondaryPath ? (
            <input
              autoFocus
              dir="ltr"
              value={secondaryPathDraft}
              onChange={(e) => onChangePathDraft(e.target.value)}
              onBlur={() => onFinishEditPath(false)}
              onKeyDown={(e) => {
                if (e.key === 'Enter') onFinishEditPath(true);
                else if (e.key === 'Escape') onFinishEditPath(false);
              }}
              className="flex-1 min-w-0 px-2 py-0.5 rounded text-xs font-mono outline-none"
              style={{ background: 'var(--surface-active)', border: '1px solid var(--accent)' }}
              aria-label="Secondary pane path input"
            />
          ) : (
            <div
              onClick={onStartEditPath}
              dir="ltr"
              className="flex-1 min-w-0 px-2 py-0.5 rounded font-mono truncate cursor-text"
              style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}
              title="Click to edit secondary path"
            >
              {secondaryPath}
            </div>
          )}
        </div>
        <div className="flex items-center gap-1 shrink-0">
          <button
            disabled={!secondarySelected}
            onClick={() => onTransferToPrimary('copy')}
            className="px-2 py-0.5 rounded text-[11px] font-sans disabled:opacity-35"
            style={{ background: 'var(--accent-soft)', color: 'var(--accent)' }}
            title="Copy selected item from right pane to left pane"
          >
            ← Copy
          </button>
          <button
            disabled={!secondarySelected}
            onClick={() => onTransferToPrimary('move')}
            className="px-2 py-0.5 rounded text-[11px] font-sans disabled:opacity-35 nav-hover"
            style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}
            title="Move selected item from right pane to left pane"
          >
            ← Move
          </button>
          <button
            disabled={primarySelectedCount === 0}
            onClick={() => onTransferToSecondary('copy')}
            className="px-2 py-0.5 rounded text-[11px] font-sans disabled:opacity-35"
            style={{ background: 'var(--accent-soft)', color: 'var(--accent)' }}
            title="Copy selected item(s) from left pane to right pane"
          >
            Copy →
          </button>
          <button
            disabled={primarySelectedCount === 0}
            onClick={() => onTransferToSecondary('move')}
            className="px-2 py-0.5 rounded text-[11px] font-sans disabled:opacity-35 nav-hover"
            style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}
            title="Move selected item(s) from left pane to right pane"
          >
            Move →
          </button>
        </div>
      </div>
      <div
        className="flex-1 overflow-y-auto p-2 space-y-0.5"
        role="listbox"
        aria-label="Secondary pane files"
        onDragOver={(e) => {
          e.preventDefault();
          onDragOverPath(secondaryPath);
        }}
        onDragLeave={() => onDragOverPath(null)}
        onDrop={(e) => onDropTo(e, secondaryPath)}
        style={{ outline: dragOverPath === secondaryPath ? '1px dashed var(--accent)' : 'none' }}
      >
        {(secondaryListing?.items ?? []).map((item) => (
          <div
            key={item.id}
            role="option"
            tabIndex={0}
            aria-selected={secondarySelected?.id === item.id}
            draggable
            onDragStart={(e) => onDragStart(e, item)}
            onClick={() => onSelectSecondary(item)}
            onDoubleClick={() => (item.isDir ? onSetSecondaryPath(item.path) : onOpenNative(item.path))}
            className="flex items-center justify-between gap-2 px-2.5 py-1.5 rounded-lg text-xs cursor-pointer nav-hover"
            style={{
              background: secondarySelected?.id === item.id ? 'var(--surface-active)' : undefined,
            }}
          >
            <span className="flex items-center gap-2 min-w-0">
              {item.isDir ? (
                <Folder className="w-3.5 h-3.5 shrink-0" style={{ color: 'var(--accent)' }} />
              ) : (
                <FileText className="w-3.5 h-3.5 shrink-0" style={{ color: 'var(--accent-2)' }} />
              )}
              <span className="truncate" dir="auto">
                {item.name}
              </span>
            </span>
            <span className="font-mono text-[11px] opacity-70 whitespace-nowrap">{formatBytes(item.sizeBytes)}</span>
          </div>
        ))}
      </div>
    </div>
  );
}
