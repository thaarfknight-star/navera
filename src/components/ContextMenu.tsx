import React from 'react';
import {
  Archive,
  Clipboard,
  Copy,
  ExternalLink,
  Info,
  Pencil,
  Scissors,
  Terminal,
  Trash2,
} from 'lucide-react';
import type { ClipboardState, FileEntry } from '../types';

export interface ContextMenuState {
  x: number;
  y: number;
  item: FileEntry | null;
}

interface ContextMenuProps {
  menu: ContextMenuState;
  clipboard: ClipboardState | null;
  activePath: string;
  selectedEntries: FileEntry[];
  t: Record<string, string>;
  onClose: () => void;
  onOpen: (item: FileEntry) => void;
  onRename: (item: FileEntry) => void;
  onCut: (items: FileEntry[]) => void;
  onCopy: (items: FileEntry[]) => void;
  onPaste: (targetDir: string) => void;
  onOpenTerminal: (dir: string) => void;
  onCompressZip: (item: FileEntry) => void;
  onProperties: (item: FileEntry) => void;
  onDelete: (items: FileEntry[]) => void;
}

export function ContextMenu({
  menu,
  clipboard,
  activePath,
  selectedEntries,
  t,
  onClose,
  onOpen,
  onRename,
  onCut,
  onCopy,
  onPaste,
  onOpenTerminal,
  onCompressZip,
  onProperties,
  onDelete,
}: ContextMenuProps) {
  const targets = selectedEntries.length > 0 ? selectedEntries : menu.item ? [menu.item] : [];

  return (
    <div
      className="fixed z-50 w-52 glass-modal p-1.5 text-xs space-y-0.5"
      style={{ left: menu.x, top: menu.y }}
      onClick={(e) => e.stopPropagation()}
    >
      {menu.item && (
        <>
          <button
            onClick={() => {
              const it = menu.item!;
              onClose();
              onOpen(it);
            }}
            className="w-full flex items-center gap-2 px-2.5 py-1.5 rounded-lg nav-hover"
          >
            <ExternalLink className="w-3.5 h-3.5" style={{ color: 'var(--accent)' }} />
            <span>{t.open}</span>
          </button>
          <button
            onClick={() => {
              const it = menu.item!;
              onClose();
              onRename(it);
            }}
            className="w-full flex items-center justify-between px-2.5 py-1.5 rounded-lg nav-hover"
          >
            <span className="flex items-center gap-2">
              <Pencil className="w-3.5 h-3.5" /> {t.rename}
            </span>
            <span className="text-[11px] opacity-60">F2</span>
          </button>
          <button
            onClick={() => {
              onClose();
              onCut(targets);
            }}
            className="w-full flex items-center justify-between px-2.5 py-1.5 rounded-lg nav-hover"
          >
            <span className="flex items-center gap-2">
              <Scissors className="w-3.5 h-3.5" /> {t.cut}
            </span>
            <span className="text-[11px] opacity-60">Ctrl+X</span>
          </button>
          <button
            onClick={() => {
              onClose();
              onCopy(targets);
            }}
            className="w-full flex items-center justify-between px-2.5 py-1.5 rounded-lg nav-hover"
          >
            <span className="flex items-center gap-2">
              <Copy className="w-3.5 h-3.5" /> {t.copy}
            </span>
            <span className="text-[11px] opacity-60">Ctrl+C</span>
          </button>
        </>
      )}
      {clipboard && clipboard.items.length > 0 && (
        <button
          onClick={() => {
            const target = menu.item?.isDir ? menu.item.path : activePath;
            onClose();
            onPaste(target);
          }}
          className="w-full flex items-center justify-between px-2.5 py-1.5 rounded-lg nav-hover"
        >
          <span className="flex items-center gap-2">
            <Clipboard className="w-3.5 h-3.5" /> {t.paste}
          </span>
          <span className="text-[11px] opacity-60">Ctrl+V</span>
        </button>
      )}
      <button
        onClick={() => {
          const dir = menu.item?.isDir ? menu.item.path : activePath;
          onClose();
          onOpenTerminal(dir);
        }}
        className="w-full flex items-center gap-2 px-2.5 py-1.5 rounded-lg nav-hover"
      >
        <Terminal className="w-3.5 h-3.5" />
        <span>{t.openInTerminal}</span>
      </button>
      {menu.item && (
        <>
          <button
            onClick={() => {
              const it = menu.item!;
              onClose();
              onCompressZip(it);
            }}
            className="w-full flex items-center gap-2 px-2.5 py-1.5 rounded-lg nav-hover"
          >
            <Archive className="w-3.5 h-3.5" />
            <span>{t.compressZip}</span>
          </button>
          <button
            onClick={() => {
              const it = menu.item!;
              onClose();
              onProperties(it);
            }}
            className="w-full flex items-center gap-2 px-2.5 py-1.5 rounded-lg nav-hover"
          >
            <Info className="w-3.5 h-3.5" />
            <span>{t.properties}</span>
          </button>
          <button
            onClick={() => {
              onClose();
              onDelete(targets);
            }}
            className="w-full flex items-center justify-between px-2.5 py-1.5 rounded-lg text-red-400 hover:bg-red-500/15"
          >
            <span className="flex items-center gap-2">
              <Trash2 className="w-3.5 h-3.5" /> {t.moveToTrash}
            </span>
            <span className="text-[11px] opacity-65">Del</span>
          </button>
        </>
      )}
    </div>
  );
}
