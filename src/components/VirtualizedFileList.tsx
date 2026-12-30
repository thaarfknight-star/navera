import React, { useEffect, useRef, useState } from 'react';
import { ArrowDown, ArrowUp, FileCode2, FileText, Folder } from 'lucide-react';
import type { FileEntry, SortDir, SortField, ViewMode } from '../types';
import { formatBytes, formatDate } from '../utils/i18n';

const ROW_HEIGHT = 34;
const OVERSCAN = 12;

interface VirtualizedFileListProps {
  items: FileEntry[];
  viewMode: ViewMode;
  sortField: SortField;
  sortDir: SortDir;
  activePath: string;
  selected: FileEntry | null;
  selectedIds: Set<string>;
  dragOverPath: string | null;
  renamingPath: string | null;
  renameDraft: string;
  isCut: (item: FileEntry) => boolean;
  t: Record<string, string>;
  onToggleSort: (field: SortField) => void;
  onItemClick: (e: React.MouseEvent, item: FileEntry, idx: number) => void;
  onItemDoubleClick: (item: FileEntry) => void;
  onContextMenu: (e: React.MouseEvent, item: FileEntry | null) => void;
  onDragStart: (e: React.DragEvent, item: FileEntry) => void;
  onDragOverPath: (path: string | null) => void;
  onDropTo: (e: React.DragEvent, destDir: string) => void;
  onRenameDraftChange: (val: string) => void;
  onCommitRename: () => void;
  onCancelRename: () => void;
}

export function VirtualizedFileList({
  items,
  viewMode,
  sortField,
  sortDir,
  activePath,
  selected,
  selectedIds,
  dragOverPath,
  renamingPath,
  renameDraft,
  isCut,
  t,
  onToggleSort,
  onItemClick,
  onItemDoubleClick,
  onContextMenu,
  onDragStart,
  onDragOverPath,
  onDropTo,
  onRenameDraftChange,
  onCommitRename,
  onCancelRename,
}: VirtualizedFileListProps) {
  const scrollRef = useRef<HTMLDivElement | null>(null);
  const [scrollTop, setScrollTop] = useState(0);
  const [viewportHeight, setViewportHeight] = useState(600);

  useEffect(() => {
    const el = scrollRef.current;
    if (!el) return;
    const updateSize = () => setViewportHeight(el.clientHeight || 600);
    updateSize();
    if (typeof ResizeObserver !== 'undefined') {
      const ro = new ResizeObserver(updateSize);
      ro.observe(el);
      return () => ro.disconnect();
    }
  }, []);

  // Reset scroll to top when switching directories
  useEffect(() => {
    if (scrollRef.current) {
      scrollRef.current.scrollTop = 0;
      setScrollTop(0);
    }
  }, [activePath]);

  // Keep keyboard-selected item scrolled into view in virtualized list mode
  useEffect(() => {
    if (viewMode === 'grid' || !selected || !scrollRef.current) return;
    const idx = items.findIndex((i) => i.id === selected.id);
    if (idx < 0) return;
    const el = scrollRef.current;
    const rowTop = idx * ROW_HEIGHT;
    const rowBottom = rowTop + ROW_HEIGHT;
    const headerOffset = 32;
    if (rowTop < el.scrollTop) {
      el.scrollTop = rowTop;
    } else if (rowBottom > el.scrollTop + el.clientHeight - headerOffset) {
      el.scrollTop = Math.max(0, rowBottom - el.clientHeight + headerOffset);
    }
  }, [selected?.id, items, viewMode]);

  const isSelected = (item: FileEntry) => selectedIds.has(item.id) || selected?.id === item.id;

  const sortArrow = (field: SortField) =>
    sortField === field ? (
      sortDir === 'asc' ? <ArrowUp className="w-3 h-3 inline ms-1" /> : <ArrowDown className="w-3 h-3 inline ms-1" />
    ) : null;

  const totalHeight = items.length * ROW_HEIGHT;
  const startIdx = Math.max(0, Math.floor(scrollTop / ROW_HEIGHT) - OVERSCAN);
  const visibleCount = Math.ceil(viewportHeight / ROW_HEIGHT) + OVERSCAN * 2;
  const endIdx = Math.min(items.length, startIdx + visibleCount);
  const slice = viewMode === 'grid' ? items : items.slice(startIdx, endIdx);

  return (
    <div
      ref={scrollRef}
      onScroll={(e) => setScrollTop(e.currentTarget.scrollTop)}
      className="flex-1 overflow-y-auto p-2.5"
      role="listbox"
      aria-multiselectable="true"
      aria-label="Files and folders"
      onContextMenu={(e) => onContextMenu(e, null)}
      onDragOver={(e) => {
        e.preventDefault();
        onDragOverPath(activePath);
      }}
      onDragLeave={() => onDragOverPath(null)}
      onDrop={(e) => onDropTo(e, activePath)}
      style={{ outline: dragOverPath === activePath ? '1px dashed var(--accent)' : 'none' }}
    >
      {viewMode === 'grid' ? (
        <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-4 gap-2">
          {slice.map((item, idx) => (
            <div
              key={item.id}
              role="option"
              tabIndex={0}
              aria-selected={isSelected(item)}
              draggable
              onDragStart={(e) => onDragStart(e, item)}
              onDragOver={(e) => {
                if (item.isDir) {
                  e.preventDefault();
                  e.stopPropagation();
                  onDragOverPath(item.path);
                }
              }}
              onDragLeave={() => onDragOverPath(null)}
              onDrop={(e) => {
                if (item.isDir) onDropTo(e, item.path);
              }}
              onClick={(e) => onItemClick(e, item, idx)}
              onDoubleClick={() => onItemDoubleClick(item)}
              onContextMenu={(e) => onContextMenu(e, item)}
              className="p-3 rounded-xl cursor-pointer flex flex-col items-center text-center gap-2 nav-hover"
              style={{
                background:
                  dragOverPath === item.path
                    ? 'var(--accent-soft)'
                    : isSelected(item)
                    ? 'var(--surface-active)'
                    : undefined,
                outline: dragOverPath === item.path ? '1px dashed var(--accent)' : 'none',
                opacity: isCut(item) ? 0.5 : 1,
              }}
            >
              {item.isDir ? (
                <Folder className="w-7 h-7" style={{ color: 'var(--accent)' }} />
              ) : (
                <FileCode2 className="w-7 h-7" style={{ color: 'var(--accent-2)' }} />
              )}
              {renamingPath === item.path ? (
                <input
                  autoFocus
                  value={renameDraft}
                  onChange={(e) => onRenameDraftChange(e.target.value)}
                  onBlur={onCommitRename}
                  onClick={(e) => e.stopPropagation()}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter') onCommitRename();
                    else if (e.key === 'Escape') onCancelRename();
                  }}
                  className="w-full px-1.5 py-0.5 rounded text-xs text-center outline-none"
                  style={{ background: 'var(--surface)', border: '1px solid var(--accent)' }}
                />
              ) : (
                <div className="text-xs font-medium truncate w-full" dir="auto">
                  {item.name}
                </div>
              )}
            </div>
          ))}
        </div>
      ) : (
        <div>
          {/* Sticky Sortable Header */}
          <div
            className="sticky top-0 z-10 grid grid-cols-12 gap-2 px-3 py-1.5 text-[11px] font-semibold uppercase tracking-wider backdrop-blur-md"
            style={{
              color: 'var(--text-muted)',
              borderBottom: '1px solid var(--border)',
              background: 'var(--lg-panel-bg, transparent)',
            }}
          >
            <button onClick={() => onToggleSort('name')} className="col-span-8 lg:col-span-5 text-start hover:opacity-100">
              {t.name}
              {sortArrow('name')}
            </button>
            <button onClick={() => onToggleSort('fileType')} className="hidden lg:block lg:col-span-3 text-start hover:opacity-100">
              {t.type}
              {sortArrow('fileType')}
            </button>
            <button onClick={() => onToggleSort('modifiedEpoch')} className="col-span-2 text-start whitespace-nowrap hover:opacity-100">
              {t.modified}
              {sortArrow('modifiedEpoch')}
            </button>
            <button onClick={() => onToggleSort('sizeBytes')} className="col-span-2 text-end whitespace-nowrap hover:opacity-100">
              {t.size}
              {sortArrow('sizeBytes')}
            </button>
          </div>

          {/* Virtualized Rows Container */}
          <div style={{ height: totalHeight, position: 'relative' }}>
            <div style={{ transform: `translateY(${startIdx * ROW_HEIGHT}px)` }}>
              {slice.map((item, localIdx) => {
                const idx = startIdx + localIdx;
                return (
                  <div
                    key={item.id}
                    role="option"
                    tabIndex={0}
                    aria-selected={isSelected(item)}
                    draggable
                    onDragStart={(e) => onDragStart(e, item)}
                    onDragOver={(e) => {
                      if (item.isDir) {
                        e.preventDefault();
                        e.stopPropagation();
                        onDragOverPath(item.path);
                      }
                    }}
                    onDragLeave={() => onDragOverPath(null)}
                    onDrop={(e) => {
                      if (item.isDir) onDropTo(e, item.path);
                    }}
                    onClick={(e) => onItemClick(e, item, idx)}
                    onDoubleClick={() => onItemDoubleClick(item)}
                    onContextMenu={(e) => onContextMenu(e, item)}
                    className="grid grid-cols-12 gap-2 items-center px-3 rounded-lg text-xs cursor-pointer nav-hover"
                    style={{
                      height: ROW_HEIGHT,
                      background:
                        dragOverPath === item.path
                          ? 'var(--accent-soft)'
                          : isSelected(item)
                          ? 'var(--surface-active)'
                          : undefined,
                      outline: dragOverPath === item.path ? '1px dashed var(--accent)' : 'none',
                      opacity: isCut(item) ? 0.5 : 1,
                    }}
                  >
                    <div className="col-span-8 lg:col-span-5 flex items-center gap-2 min-w-0">
                      {item.isDir ? (
                        <Folder className="w-4 h-4 shrink-0" style={{ color: 'var(--accent)' }} />
                      ) : (
                        <FileText className="w-4 h-4 shrink-0" style={{ color: 'var(--accent-2)' }} />
                      )}
                      {renamingPath === item.path ? (
                        <input
                          autoFocus
                          value={renameDraft}
                          onChange={(e) => onRenameDraftChange(e.target.value)}
                          onBlur={onCommitRename}
                          onClick={(e) => e.stopPropagation()}
                          onKeyDown={(e) => {
                            if (e.key === 'Enter') onCommitRename();
                            else if (e.key === 'Escape') onCancelRename();
                          }}
                          className="flex-1 min-w-0 px-1.5 py-0.5 rounded text-xs outline-none"
                          style={{ background: 'var(--surface)', border: '1px solid var(--accent)' }}
                        />
                      ) : (
                        <span className="truncate font-medium" dir="auto">
                          {item.name}
                        </span>
                      )}
                    </div>
                    <div className="hidden lg:block lg:col-span-3 truncate text-xs" style={{ color: 'var(--text-secondary)' }}>
                      {item.fileType}
                    </div>
                    <div className="col-span-2 truncate whitespace-nowrap font-mono text-[11px]" style={{ color: 'var(--text-muted)' }}>
                      {formatDate(item.modifiedEpoch)}
                    </div>
                    <div className="col-span-2 text-end whitespace-nowrap font-mono text-[11px]" style={{ color: 'var(--text-muted)' }}>
                      {formatBytes(item.sizeBytes)}
                    </div>
                  </div>
                );
              })}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
