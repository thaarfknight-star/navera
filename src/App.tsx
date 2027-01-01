import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  ArrowLeft,
  ArrowRight,
  ArrowUp,
  Clipboard,
  Columns2,
  Download,
  FileText,
  Film,
  Folder,
  FolderPlus,
  HardDrive,
  Image as ImageIcon,
  Languages,
  LayoutGrid,
  List,
  Maximize2,
  Minus,
  Monitor,
  Music,
  PanelLeft,
  PanelRight,
  Plus,
  RefreshCw,
  Search,
  SlidersHorizontal,
  Terminal,
  Undo2,
  X,
  Zap,
} from 'lucide-react';
import {
  checkUpdates,
  compressZip,
  copyItem,
  createFolder,
  DEFAULT_CONFIG,
  deleteToTrash,
  downloadAndRunUpdate,
  getHotkeyStatus,
  getIndexStats,
  getInitialPath,
  getShellStatus,
  getSpecialFolders,
  getWindowsIntegration,
  indexAllDrives,
  isBarOpen,
  listDir,
  listDrives,
  loadConfig,
  moveItem,
  onDirChanged,
  onIndexReady,
  onNavigate,
  openNative,
  openTerminal,
  readPreview,
  renameItem,
  restoreWindowsShell,
  saveConfig,
  searchIndex,
  setContextMenuEnabled,
  setDefaultExplorerEnabled,
  showProperties,
  toggleBar,
  undoLast,
  watchDir,
  winClose,
  winMinimize,
  winStartDragging,
  winStartResize,
  winToggleMaximize,
} from './api';
import { ContextMenu, type ContextMenuState } from './components/ContextMenu';
import { DualPaneView } from './components/DualPaneView';
import { InspectorPanel } from './components/InspectorPanel';
import { SearchOverlay } from './components/SearchOverlay';
import { SettingsDrawer } from './components/SettingsDrawer';
import { UpdateModal } from './components/UpdateModal';
import { VirtualizedFileList } from './components/VirtualizedFileList';
import { CURRENT_VERSION } from './releaseNotes';
import type {
  ClipboardState,
  DirListing,
  DriveInfo,
  FileEntry,
  FilePreview,
  IndexStats,
  NaveraConfig,
  SearchResponse,
  ShellReplacementStatus,
  SortDir,
  SortField,
  SpecialFolder,
  SurfacePrefs,
  ThemeName,
  UpdateInfo,
  ViewMode,
  WindowsIntegrationStatus,
} from './types';
import { type Lang, UI_STRINGS } from './utils/i18n';

interface TabItem {
  id: string;
  path: string;
  history: string[];
  histIdx: number;
}

function specialFolderIcon(id: string) {
  switch (id) {
    case 'desktop':
      return <Monitor className="w-3.5 h-3.5 shrink-0" style={{ color: 'var(--accent)' }} />;
    case 'downloads':
      return <Download className="w-3.5 h-3.5 shrink-0" style={{ color: 'var(--accent)' }} />;
    case 'documents':
      return <FileText className="w-3.5 h-3.5 shrink-0" style={{ color: 'var(--accent)' }} />;
    case 'pictures':
      return <ImageIcon className="w-3.5 h-3.5 shrink-0" style={{ color: 'var(--accent)' }} />;
    case 'music':
      return <Music className="w-3.5 h-3.5 shrink-0" style={{ color: 'var(--accent)' }} />;
    case 'videos':
      return <Film className="w-3.5 h-3.5 shrink-0" style={{ color: 'var(--accent)' }} />;
    default:
      return <Folder className="w-3.5 h-3.5 shrink-0" style={{ color: 'var(--accent)' }} />;
  }
}

export default function App() {
  const [lang, setLang] = useState<Lang>(() => {
    try {
      return window.localStorage.getItem('navera-lang') === 'fa' ? 'fa' : 'en';
    } catch {
      return 'en';
    }
  });
  const t = UI_STRINGS[lang];

  const [config, setConfig] = useState<NaveraConfig>(DEFAULT_CONFIG);
  const [specialFolders, setSpecialFolders] = useState<SpecialFolder[]>([]);
  const [drives, setDrives] = useState<DriveInfo[]>([]);
  const [tabs, setTabs] = useState<TabItem[]>([
    { id: 't1', path: 'C:\\', history: ['C:\\'], histIdx: 0 },
  ]);
  const [activeTabId, setActiveTabId] = useState('t1');
  const [listing, setListing] = useState<DirListing | null>(null);
  const [secondaryPath, setSecondaryPath] = useState('D:\\');
  const [secondaryListing, setSecondaryListing] = useState<DirListing | null>(null);
  const [secondarySelected, setSecondarySelected] = useState<FileEntry | null>(null);
  const [editingSecondaryPath, setEditingSecondaryPath] = useState(false);
  const [secondaryPathDraft, setSecondaryPathDraft] = useState('');

  const [selected, setSelected] = useState<FileEntry | null>(null);
  const [selectedIds, setSelectedIds] = useState<Set<string>>(() => new Set());
  const [preview, setPreview] = useState<FilePreview | null>(null);
  const [viewMode, setViewMode] = useState<ViewMode>('list');
  const [sortField, setSortField] = useState<SortField>('name');
  const [sortDir, setSortDir] = useState<SortDir>('asc');
  const [showSidebar, setShowSidebar] = useState(true);
  const [showInspector, setShowInspector] = useState(true);
  const [showSettings, setShowSettings] = useState(false);
  const [showSearch, setShowSearch] = useState(false);
  const [filterText, setFilterText] = useState('');
  const [searchQuery, setSearchQuery] = useState('');
  const [searchResp, setSearchResp] = useState<SearchResponse | null>(null);
  const [indexStats, setIndexStats] = useState<IndexStats | null>(null);
  const [hotkeyLabel, setHotkeyLabel] = useState('Alt+Space');
  const [reindexing, setReindexing] = useState(false);
  const [updateInfo, setUpdateInfo] = useState<UpdateInfo | null>(null);
  const [toast, setToast] = useState<string | null>(null);
  const [busyOp, setBusyOp] = useState<string | null>(null);

  const [clipboard, setClipboard] = useState<ClipboardState | null>(null);
  const [renamingPath, setRenamingPath] = useState<string | null>(null);
  const [renameDraft, setRenameDraft] = useState('');
  const [editingPath, setEditingPath] = useState(false);
  const [pathDraft, setPathDraft] = useState('');
  const [contextMenu, setContextMenu] = useState<ContextMenuState | null>(null);
  const [winIntegration, setWinIntegration] = useState<WindowsIntegrationStatus>({
    contextMenuEnabled: false,
    defaultExplorerEnabled: false,
    exePath: 'navera.exe',
  });
  const [dragOverPath, setDragOverPath] = useState<string | null>(null);
  const [barVisible, setBarVisible] = useState(false);
  const [shellStatus, setShellStatus] = useState<ShellReplacementStatus>({
    shellReplaced: false,
    wsearchDisabled: false,
    autostartEnabled: false,
    explorerRunning: true,
    backupExists: false,
    statusNote: 'Standard Windows Explorer shell is active.',
  });

  const toastTimer = useRef<number | null>(null);
  const refreshTimer = useRef<number | null>(null);
  const saveConfigTimer = useRef<number | null>(null);
  const listReqIdRef = useRef(0);
  const searchReqIdRef = useRef(0);
  const lastClickedIdxRef = useRef<number | null>(null);
  const typeAheadRef = useRef<{ buf: string; timer: number | null }>({ buf: '', timer: null });

  const activeTab = useMemo(
    () => tabs.find((tab) => tab.id === activeTabId) ?? tabs[0],
    [tabs, activeTabId]
  );

  useEffect(() => {
    document.documentElement.dir = lang === 'fa' ? 'rtl' : 'ltr';
    document.documentElement.lang = lang;
    try {
      window.localStorage.setItem('navera-lang', lang);
    } catch {
      // ignore storage errors
    }
  }, [lang]);

  const notify = useCallback((msg: string) => {
    setToast(msg);
    if (toastTimer.current) window.clearTimeout(toastTimer.current);
    toastTimer.current = window.setTimeout(() => setToast(null), 2600);
  }, []);

  const refreshActiveDir = useCallback(async (targetPath?: string): Promise<DirListing | null> => {
    const p = targetPath ?? activeTab?.path;
    if (!p) return null;
    const reqId = ++listReqIdRef.current;
    try {
      const res = await listDir(p);
      if (reqId !== listReqIdRef.current) return null;
      setListing(res);
      const validIds = new Set(res.items.map((i) => i.id));
      setSelectedIds((prev) => {
        const next = new Set<string>();
        prev.forEach((id) => {
          if (validIds.has(id)) next.add(id);
        });
        return next;
      });
      setSelected((prev) => (prev ? res.items.find((i) => i.path === prev.path) ?? null : null));
      return res;
    } catch (err) {
      if (reqId !== listReqIdRef.current) return null;
      notify(String(err));
      return null;
    }
  }, [activeTab?.path, notify]);

  // Apply live CSS variables for all 3 themes with guaranteed readable contrast
  useEffect(() => {
    const theme: ThemeName = config.theme === 'light' ? 'light' : 'carbon';
    const p: SurfacePrefs = config[theme] ?? DEFAULT_CONFIG[theme];
    const root = document.documentElement;
    root.setAttribute('data-theme', theme);

    const frostFrac = p.frost / 100;
    const bezelFrac = p.bezel / 100;
    let frostBg: string;
    let panelBg: string;

    if (theme === 'carbon') {
      frostBg = `rgba(15, 18, 25, ${+Math.max(0.96, frostFrac).toFixed(3)})`;
      panelBg = `rgba(11, 14, 20, ${+Math.max(0.92, frostFrac * 0.92).toFixed(3)})`;
    } else {
      frostBg = `rgba(255, 255, 255, ${+Math.max(0.96, frostFrac).toFixed(3)})`;
      panelBg = `rgba(244, 247, 251, ${+Math.max(0.94, frostFrac * 0.94).toFixed(3)})`;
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
    const outline = theme === 'light' ? 'rgba(15, 23, 42, 0.14)' : 'rgba(255, 255, 255, 0.15)';
    const spec = `rgba(255, 255, 255, ${theme === 'light' ? Math.min(0.95, rimAlpha) : rimAlpha})`;

    const shadow = [
      `inset 0 0 0 1px ${outline}`,
      `inset ${rimPx}px ${rimPx}px 0 ${spec}`,
      `inset 0 0 ${innerGlow}px rgba(255, 255, 255, ${innerAlpha})`,
      `0 8px 32px rgba(0, 0, 0, ${theme === 'light' ? 0.14 : 0.25})`,
    ].join(', ');

    root.style.setProperty('--lg-radius', `${p.radius}px`);
    root.style.setProperty('--lg-frost-bg', frostBg);
    root.style.setProperty('--lg-panel-bg', panelBg);
    root.style.setProperty('--lg-backdrop', backdrop);
    root.style.setProperty('--lg-webkit-backdrop', webkitBackdrop);
    root.style.setProperty('--lg-shadow', shadow);
  }, [config]);

  useEffect(() => {
    loadConfig().then(setConfig).catch(() => {});
    getSpecialFolders().then(setSpecialFolders).catch(() => {});
    getIndexStats().then(setIndexStats).catch(() => {});
    getWindowsIntegration().then(setWinIntegration).catch(() => {});
    getShellStatus().then(setShellStatus).catch(() => {});
    isBarOpen().then(setBarVisible).catch(() => {});
    getHotkeyStatus().then(setHotkeyLabel).catch(() => {});
    Promise.all([listDrives(), getInitialPath()]).then(([d, cliPath]) => {
      setDrives(d);
      const start = cliPath || d[0]?.path || 'C:\\';
      setTabs([{ id: 't1', path: start, history: [start], histIdx: 0 }]);
      if (d.length > 1) setSecondaryPath(d[1].path);
    });
  }, []);

  useEffect(() => {
    if (!showSettings) return;
    isBarOpen().then(setBarVisible).catch(() => {});
  }, [showSettings]);

  useEffect(() => {
    if (!activeTab) return;
    setRenamingPath(null);
    setEditingPath(false);
    refreshActiveDir(activeTab.path);
    watchDir(activeTab.path).catch(() => {});
  }, [activeTab?.path, refreshActiveDir]);

  useEffect(() => {
    let unlisten: (() => void) | null = null;
    onDirChanged((changedPath) => {
      if (changedPath !== activeTab?.path) return;
      if (refreshTimer.current) window.clearTimeout(refreshTimer.current);
      refreshTimer.current = window.setTimeout(() => {
        refreshActiveDir(changedPath);
      }, 250);
    }).then((fn) => {
      unlisten = fn;
    });
    return () => {
      if (unlisten) unlisten();
      if (refreshTimer.current) window.clearTimeout(refreshTimer.current);
    };
  }, [activeTab?.path, refreshActiveDir]);

  useEffect(() => {
    if (viewMode !== 'dual') return;
    setSecondarySelected(null);
    listDir(secondaryPath).then(setSecondaryListing).catch((err) => notify(String(err)));
  }, [viewMode, secondaryPath, notify]);

  useEffect(() => {
    if (!selected) {
      setPreview(null);
      return;
    }
    readPreview(selected.path).then(setPreview).catch(() => setPreview(null));
  }, [selected?.path]);

  useEffect(() => {
    if (!contextMenu) return;
    const close = () => setContextMenu(null);
    window.addEventListener('click', close);
    return () => window.removeEventListener('click', close);
  }, [contextMenu]);

  const navigateTo = useCallback(async (path: string) => {
    const trimmed = path.trim();
    if (!trimmed) return;
    const reqId = ++listReqIdRef.current;
    try {
      const res = await listDir(trimmed);
      if (reqId !== listReqIdRef.current) return;
      setListing(res);
      setSelected(null);
      setSelectedIds(new Set());
      lastClickedIdxRef.current = null;
      setTabs((prev) =>
        prev.map((tab) =>
          tab.id === activeTab.id
            ? { ...tab, path: res.path || trimmed, history: [...tab.history.slice(0, tab.histIdx + 1), res.path || trimmed], histIdx: tab.histIdx + 1 }
            : tab
        )
      );
    } catch (err) {
      if (reqId !== listReqIdRef.current) return;
      notify(String(err));
    }
  }, [activeTab?.id, notify]);

  useEffect(() => {
    let unNav: (() => void) | null = null;
    let unIdx: (() => void) | null = null;
    onNavigate((targetPath) => navigateTo(targetPath)).then((fn) => {
      unNav = fn;
    });
    onIndexReady((s) => setIndexStats(s)).then((fn) => {
      unIdx = fn;
    });
    return () => {
      if (unNav) unNav();
      if (unIdx) unIdx();
    };
  }, [navigateTo]);

  const visibleItems = useMemo(() => {
    const items = listing?.items ?? [];
    const filtered = !filterText.trim()
      ? items
      : items.filter((i) => i.name.toLowerCase().includes(filterText.toLowerCase()));

    return [...filtered].sort((a, b) => {
      if (a.isDir !== b.isDir) return a.isDir ? -1 : 1;
      let cmp = 0;
      if (sortField === 'name') cmp = a.name.localeCompare(b.name, undefined, { sensitivity: 'base' });
      else if (sortField === 'fileType') cmp = a.fileType.localeCompare(b.fileType);
      else if (sortField === 'sizeBytes') cmp = a.sizeBytes - b.sizeBytes;
      else cmp = a.modifiedEpoch - b.modifiedEpoch;
      return sortDir === 'asc' ? cmp : -cmp;
    });
  }, [listing, filterText, sortField, sortDir]);

  const selectedEntries = useMemo(() => {
    if (selectedIds.size > 0) {
      const matched = visibleItems.filter((i) => selectedIds.has(i.id));
      if (matched.length > 0) return matched;
    }
    return selected ? [selected] : [];
  }, [visibleItems, selectedIds, selected]);

  const selectSingle = useCallback((item: FileEntry, idx?: number) => {
    setSelected(item);
    setSelectedIds(new Set([item.id]));
    if (typeof idx === 'number') lastClickedIdxRef.current = idx;
  }, []);

  const handleItemClick = useCallback((e: React.MouseEvent, item: FileEntry, idx: number) => {
    if (e.shiftKey && lastClickedIdxRef.current !== null) {
      const start = Math.min(lastClickedIdxRef.current, idx);
      const end = Math.max(lastClickedIdxRef.current, idx);
      const next = new Set<string>();
      for (let i = start; i <= end; i++) {
        if (visibleItems[i]) next.add(visibleItems[i].id);
      }
      setSelectedIds(next);
      setSelected(item);
    } else if (e.ctrlKey || e.metaKey) {
      setSelectedIds((prev) => {
        const next = new Set(prev);
        if (next.has(item.id)) next.delete(item.id);
        else next.add(item.id);
        return next;
      });
      setSelected(item);
      lastClickedIdxRef.current = idx;
    } else {
      selectSingle(item, idx);
    }
  }, [visibleItems, selectSingle]);

  const startRename = useCallback((item: FileEntry) => {
    setRenamingPath(item.path);
    setRenameDraft(item.name);
  }, []);

  const commitRename = useCallback(async () => {
    if (!renamingPath) return;
    const nextName = renameDraft.trim();
    const oldPath = renamingPath;
    setRenamingPath(null);
    if (!nextName) return;
    try {
      await renameItem(oldPath, nextName);
      await refreshActiveDir();
      notify(`Renamed to ${nextName}`);
    } catch (err) {
      notify(String(err));
    }
  }, [renamingPath, renameDraft, refreshActiveDir, notify]);

  const handleNewFolder = useCallback(async () => {
    const existing = new Set((listing?.items ?? []).map((i) => i.name.toLowerCase()));
    let candidate = 'New Folder';
    let n = 2;
    while (existing.has(candidate.toLowerCase()) && n < 1000) {
      candidate = `New Folder (${n})`;
      n++;
    }
    try {
      const createdPath = await createFolder(activeTab.path, candidate);
      const updated = await refreshActiveDir();
      const createdItem = updated?.items.find((i) => i.path === createdPath || i.name === candidate);
      if (createdItem) {
        selectSingle(createdItem);
        startRename(createdItem);
      } else {
        notify(`Created ${candidate}`);
      }
    } catch (err) {
      notify(String(err));
    }
  }, [listing?.items, activeTab?.path, refreshActiveDir, selectSingle, startRename, notify]);

  const handlePaste = useCallback(async (destDir?: string) => {
    if (!clipboard || clipboard.items.length === 0) return;
    const target = destDir ?? activeTab.path;
    const count = clipboard.items.length;
    setBusyOp(`${clipboard.mode === 'copy' ? 'Copying' : 'Moving'} ${count} item${count > 1 ? 's' : ''}...`);
    try {
      for (const it of clipboard.items) {
        if (clipboard.mode === 'copy') await copyItem(it.path, target);
        else await moveItem(it.path, target);
      }
      if (clipboard.mode === 'cut') setClipboard(null);
      notify(
        clipboard.mode === 'copy'
          ? `Copied ${count === 1 ? clipboard.items[0].name : `${count} items`}`
          : `Moved ${count === 1 ? clipboard.items[0].name : `${count} items`}`
      );
      await refreshActiveDir();
      if (viewMode === 'dual') listDir(secondaryPath).then(setSecondaryListing).catch(() => {});
    } catch (err) {
      notify(String(err));
    } finally {
      setBusyOp(null);
    }
  }, [clipboard, activeTab?.path, refreshActiveDir, viewMode, secondaryPath, notify]);

  const handleUndo = useCallback(async () => {
    try {
      const msg = await undoLast(false);
      await refreshActiveDir();
      if (viewMode === 'dual') listDir(secondaryPath).then(setSecondaryListing).catch(() => {});
      notify(msg);
    } catch (err) {
      const text = String(err);
      if (text.includes('CONFIRM_UNDO:')) {
        const promptMsg = text.split('CONFIRM_UNDO:')[1] || 'Item was modified. Move to Recycle Bin anyway?';
        if (window.confirm(promptMsg)) {
          try {
            const msg = await undoLast(true);
            await refreshActiveDir();
            if (viewMode === 'dual') listDir(secondaryPath).then(setSecondaryListing).catch(() => {});
            notify(msg);
          } catch (err2) {
            notify(String(err2));
          }
        }
        return;
      }
      notify(text);
    }
  }, [refreshActiveDir, viewMode, secondaryPath, notify]);

  const handleDeleteItems = useCallback(async (items: FileEntry[]) => {
    if (items.length === 0) return;
    setBusyOp(`Moving ${items.length} item${items.length > 1 ? 's' : ''} to Recycle Bin...`);
    try {
      for (const it of items) await deleteToTrash(it.path);
      setSelected(null);
      setSelectedIds(new Set());
      await refreshActiveDir();
      notify(items.length === 1 ? `Moved ${items[0].name} to Recycle Bin` : `Moved ${items.length} items to Recycle Bin`);
    } catch (err) {
      notify(String(err));
    } finally {
      setBusyOp(null);
    }
  }, [refreshActiveDir, notify]);

  const handleCompressZip = useCallback(async (item: FileEntry) => {
    setBusyOp(`Compressing ${item.name}...`);
    try {
      await compressZip(item.path, `${item.path}.zip`);
      await refreshActiveDir();
      notify('ZIP created');
    } catch (err) {
      notify(String(err));
    } finally {
      setBusyOp(null);
    }
  }, [refreshActiveDir, notify]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const tag = (e.target as HTMLElement | null)?.tagName;
      const inInput = tag === 'INPUT' || tag === 'TEXTAREA';

      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        setShowSearch(true);
        return;
      }
      if (e.key === 'Escape') {
        setShowSearch(false);
        setShowSettings(false);
        setUpdateInfo(null);
        setContextMenu(null);
        setRenamingPath(null);
        setEditingPath(false);
        setEditingSecondaryPath(false);
        return;
      }

      const modalOpen =
        showSettings ||
        showSearch ||
        Boolean(updateInfo) ||
        Boolean(contextMenu) ||
        Boolean(renamingPath) ||
        editingPath ||
        editingSecondaryPath;

      if (inInput || modalOpen) return;

      const keyLower = e.key.toLowerCase();

      if ((e.ctrlKey || e.metaKey) && keyLower === 'a') {
        e.preventDefault();
        setSelectedIds(new Set(visibleItems.map((i) => i.id)));
        if (visibleItems.length > 0 && !selected) setSelected(visibleItems[0]);
        return;
      }
      if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
        if (visibleItems.length === 0) return;
        e.preventDefault();
        const curIdx = selected ? visibleItems.findIndex((i) => i.id === selected.id) : -1;
        const nextIdx =
          e.key === 'ArrowDown'
            ? curIdx < 0 ? 0 : Math.min(visibleItems.length - 1, curIdx + 1)
            : curIdx < 0 ? visibleItems.length - 1 : Math.max(0, curIdx - 1);
        const nextItem = visibleItems[nextIdx];
        if (!nextItem) return;
        if (e.shiftKey) {
          const anchor = lastClickedIdxRef.current ?? Math.max(0, curIdx);
          lastClickedIdxRef.current = anchor;
          const start = Math.min(anchor, nextIdx);
          const end = Math.max(anchor, nextIdx);
          const range = new Set<string>();
          for (let i = start; i <= end; i++) {
            if (visibleItems[i]) range.add(visibleItems[i].id);
          }
          setSelectedIds(range);
          setSelected(nextItem);
        } else {
          selectSingle(nextItem, nextIdx);
        }
        return;
      }
      if (e.key === 'Enter' && selected) {
        e.preventDefault();
        if (selected.isDir) navigateTo(selected.path);
        else openNative(selected.path);
        return;
      }
      if (e.key === 'Backspace' && listing?.parent) {
        e.preventDefault();
        navigateTo(listing.parent);
        return;
      }
      if (e.key === 'F2' && selected) {
        e.preventDefault();
        startRename(selected);
      } else if (e.key === 'F5') {
        e.preventDefault();
        refreshActiveDir();
        notify('Refreshed');
      } else if (e.key === 'Delete' && selectedEntries.length > 0) {
        e.preventDefault();
        handleDeleteItems(selectedEntries);
      } else if ((e.ctrlKey || e.metaKey) && keyLower === 'c' && selectedEntries.length > 0) {
        if (window.getSelection()?.toString()) return;
        e.preventDefault();
        setClipboard({ mode: 'copy', items: selectedEntries.map((i) => ({ path: i.path, name: i.name })) });
        notify(selectedEntries.length === 1 ? `Copied ${selectedEntries[0].name}` : `Copied ${selectedEntries.length} items`);
      } else if ((e.ctrlKey || e.metaKey) && keyLower === 'x' && selectedEntries.length > 0) {
        e.preventDefault();
        setClipboard({ mode: 'cut', items: selectedEntries.map((i) => ({ path: i.path, name: i.name })) });
        notify(selectedEntries.length === 1 ? `Cut ${selectedEntries[0].name}` : `Cut ${selectedEntries.length} items`);
      } else if ((e.ctrlKey || e.metaKey) && keyLower === 'v' && clipboard) {
        e.preventDefault();
        handlePaste();
      } else if ((e.ctrlKey || e.metaKey) && keyLower === 'z') {
        e.preventDefault();
        handleUndo();
      } else if (!e.ctrlKey && !e.metaKey && !e.altKey && e.key.length === 1 && !/\s/.test(e.key)) {
        const ta = typeAheadRef.current;
        if (ta.timer) window.clearTimeout(ta.timer);
        ta.buf = (ta.buf + e.key).toLowerCase();
        ta.timer = window.setTimeout(() => {
          ta.buf = '';
        }, 700);
        const idx = visibleItems.findIndex((i) => i.name.toLowerCase().startsWith(ta.buf));
        if (idx >= 0) selectSingle(visibleItems[idx], idx);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [
    showSettings,
    showSearch,
    updateInfo,
    contextMenu,
    renamingPath,
    editingPath,
    editingSecondaryPath,
    visibleItems,
    selected,
    selectedEntries,
    listing?.parent,
    clipboard,
    selectSingle,
    navigateTo,
    startRename,
    refreshActiveDir,
    handleDeleteItems,
    handlePaste,
    handleUndo,
    notify,
  ]);

  useEffect(() => {
    if (!showSearch) return;
    const reqId = ++searchReqIdRef.current;
    const timer = window.setTimeout(() => {
      searchIndex(searchQuery)
        .then((res) => {
          if (reqId === searchReqIdRef.current) setSearchResp(res);
        })
        .catch(() => {});
    }, 120);
    return () => window.clearTimeout(timer);
  }, [showSearch, searchQuery, indexStats?.totalIndexed]);

  const scheduleSaveConfig = useCallback((next: NaveraConfig) => {
    if (saveConfigTimer.current) window.clearTimeout(saveConfigTimer.current);
    saveConfigTimer.current = window.setTimeout(() => {
      saveConfig(next).catch(() => {});
    }, 250);
  }, []);

  const updateSurface = (key: keyof SurfacePrefs, val: number) => {
    setConfig((prev) => {
      const next: NaveraConfig = { ...prev, [prev.theme]: { ...prev[prev.theme], [key]: val } };
      scheduleSaveConfig(next);
      return next;
    });
  };

  const setTheme = (theme: ThemeName) => {
    setConfig((prev) => {
      const next = { ...prev, theme };
      saveConfig(next).catch(() => {});
      return next;
    });
  };

  const resetCurrentTheme = () => {
    setConfig((prev) => {
      const next: NaveraConfig = { ...prev, [prev.theme]: { ...DEFAULT_CONFIG[prev.theme] } };
      saveConfig(next).catch(() => {});
      return next;
    });
  };

  const toggleSort = (field: SortField) => {
    if (sortField === field) setSortDir((d) => (d === 'asc' ? 'desc' : 'asc'));
    else {
      setSortField(field);
      setSortDir('asc');
    }
  };

  const handleDragStart = (e: React.DragEvent, item: FileEntry) => {
    e.dataTransfer.setData('application/x-navera-path', item.path);
    e.dataTransfer.setData('application/x-navera-name', item.name);
    e.dataTransfer.effectAllowed = 'copyMove';
  };

  const handleDropTo = async (e: React.DragEvent, destDir: string) => {
    e.preventDefault();
    e.stopPropagation();
    setDragOverPath(null);
    const srcPath = e.dataTransfer.getData('application/x-navera-path');
    const srcName = e.dataTransfer.getData('application/x-navera-name') || srcPath;
    if (!srcPath || srcPath === destDir) return;
    setBusyOp(`${e.ctrlKey || e.metaKey ? 'Copying' : 'Moving'} ${srcName}...`);
    try {
      if (e.ctrlKey || e.metaKey) {
        await copyItem(srcPath, destDir);
        notify(`Copied ${srcName}`);
      } else {
        await moveItem(srcPath, destDir);
        notify(`Moved ${srcName}`);
      }
      await refreshActiveDir();
      if (viewMode === 'dual') listDir(secondaryPath).then(setSecondaryListing).catch(() => {});
    } catch (err) {
      notify(String(err));
    } finally {
      setBusyOp(null);
    }
  };

  const openContextMenu = (e: React.MouseEvent, item: FileEntry | null) => {
    e.preventDefault();
    e.stopPropagation();
    if (item && !selectedIds.has(item.id)) selectSingle(item);
    const x = Math.min(e.clientX, window.innerWidth - 220);
    const y = Math.min(e.clientY, window.innerHeight - 310);
    setContextMenu({ x: Math.max(8, x), y: Math.max(8, y), item });
  };

  const transferPrimaryToSecondary = async (mode: 'copy' | 'move') => {
    if (selectedEntries.length === 0) return;
    setBusyOp(`${mode === 'copy' ? 'Copying' : 'Moving'} ${selectedEntries.length} item(s)...`);
    try {
      for (const it of selectedEntries) {
        if (mode === 'copy') await copyItem(it.path, secondaryPath);
        else await moveItem(it.path, secondaryPath);
      }
      if (mode === 'move') await refreshActiveDir();
      listDir(secondaryPath).then(setSecondaryListing).catch(() => {});
      notify(`${mode === 'copy' ? 'Copied' : 'Moved'} ${selectedEntries.length === 1 ? selectedEntries[0].name : `${selectedEntries.length} items`}`);
    } catch (err) {
      notify(String(err));
    } finally {
      setBusyOp(null);
    }
  };

  const transferSecondaryToPrimary = async (mode: 'copy' | 'move') => {
    if (!secondarySelected) return;
    setBusyOp(`${mode === 'copy' ? 'Copying' : 'Moving'} ${secondarySelected.name}...`);
    try {
      if (mode === 'copy') await copyItem(secondarySelected.path, activeTab.path);
      else await moveItem(secondarySelected.path, activeTab.path);
      await refreshActiveDir();
      if (mode === 'move') {
        setSecondarySelected(null);
        listDir(secondaryPath).then(setSecondaryListing).catch(() => {});
      }
      notify(`${mode === 'copy' ? 'Copied' : 'Moved'} ${secondarySelected.name}`);
    } catch (err) {
      notify(String(err));
    } finally {
      setBusyOp(null);
    }
  };

  const activePrefs = config[config.theme === 'light' ? 'light' : 'carbon'] ?? DEFAULT_CONFIG.carbon;
  const isCut = (item: FileEntry) =>
    clipboard?.mode === 'cut' && clipboard.items.some((c) => c.path === item.path);

  const handleHeaderMouseDown = (e: React.MouseEvent<HTMLElement>) => {
    if (e.button !== 0) return;
    if ((e.target as HTMLElement).closest('button, input, [data-no-drag]')) return;
    winStartDragging().catch(() => {});
  };

  const handleHeaderDoubleClick = (e: React.MouseEvent<HTMLElement>) => {
    if ((e.target as HTMLElement).closest('button, input, [data-no-drag]')) return;
    winToggleMaximize().catch(() => {});
  };

  return (
    <div className="h-screen w-screen p-0 flex flex-col relative select-none">
      {/* Native frameless window edge & corner resize handles */}
      <div className="fixed top-0 left-3 right-3 h-1.5 z-50 cursor-ns-resize" onMouseDown={() => winStartResize('n')} />
      <div className="fixed bottom-0 left-3 right-3 h-1.5 z-50 cursor-ns-resize" onMouseDown={() => winStartResize('s')} />
      <div className="fixed top-3 bottom-3 left-0 w-1.5 z-50 cursor-ew-resize" onMouseDown={() => winStartResize('w')} />
      <div className="fixed top-3 bottom-3 right-0 w-1.5 z-50 cursor-ew-resize" onMouseDown={() => winStartResize('e')} />
      <div className="fixed top-0 left-0 w-3 h-3 z-50 cursor-nwse-resize" onMouseDown={() => winStartResize('nw')} />
      <div className="fixed top-0 right-0 w-3 h-3 z-50 cursor-nesw-resize" onMouseDown={() => winStartResize('ne')} />
      <div className="fixed bottom-0 left-0 w-3 h-3 z-50 cursor-nesw-resize" onMouseDown={() => winStartResize('sw')} />
      <div className="fixed bottom-0 right-0 w-3 h-3 z-50 cursor-nwse-resize" onMouseDown={() => winStartResize('se')} />

      <main className="win-shell flex-1 min-h-0 flex flex-col overflow-hidden">
        {/* Titlebar & Tabs */}
        <header
          className="flex items-center justify-between gap-2 px-3 py-2"
          style={{ borderBottom: '1px solid var(--border)' }}
          data-tauri-drag-region
          onMouseDown={handleHeaderMouseDown}
          onDoubleClick={handleHeaderDoubleClick}
        >
          <div className="flex items-center gap-2 min-w-0 flex-1">
            <span className="font-semibold text-sm tracking-tight px-1 shrink-0" style={{ color: 'var(--accent)' }}>Navera</span>
            <div className="flex items-center gap-1 overflow-x-auto min-w-0">
              {tabs.map((tab) => {
                const label = tab.path.split(/[\\/]/).filter(Boolean).pop() || tab.path;
                const active = tab.id === activeTab.id;
                return (
                  <div
                    key={tab.id}
                    data-no-drag
                    onClick={() => setActiveTabId(tab.id)}
                    className="flex items-center gap-1.5 px-2.5 py-1 rounded-lg text-xs cursor-pointer shrink-0 nav-hover"
                    style={{
                      background: active ? 'var(--surface-active)' : undefined,
                      color: active ? 'var(--text-primary)' : 'var(--text-secondary)',
                    }}
                  >
                    <Folder className="w-3.5 h-3.5" style={{ color: 'var(--accent)' }} />
                    <span dir="auto">{label}</span>
                    {tabs.length > 1 && (
                      <button
                        onClick={(e) => {
                          e.stopPropagation();
                          const next = tabs.filter((tb) => tb.id !== tab.id);
                          setTabs(next);
                          if (activeTabId === tab.id) setActiveTabId(next[0].id);
                        }}
                        className="hover:opacity-80"
                        aria-label={`Close tab ${label}`}
                      >
                        <X className="w-3 h-3" />
                      </button>
                    )}
                  </div>
                );
              })}
            </div>
            <button
              onClick={() => {
                const id = `t${Date.now()}`;
                const p = drives[0]?.path ?? 'C:\\';
                setTabs((prev) => [...prev, { id, path: p, history: [p], histIdx: 0 }]);
                setActiveTabId(id);
              }}
              className="p-1 rounded-lg nav-hover shrink-0"
              title="New Tab"
              aria-label="New Tab"
            >
              <Plus className="w-4 h-4" />
            </button>
          </div>

          <div className="flex items-center gap-1.5 shrink-0">
            <button
              onClick={() => setShowSearch(true)}
              className="flex items-center gap-1.5 px-2.5 py-1 rounded-lg text-xs nav-hover"
              style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}
              title="NTFS Instant Search (Ctrl+K)"
            >
              <Zap className="w-3.5 h-3.5" style={{ color: 'var(--accent)' }} />
              <span className="hidden sm:inline">{t.ntfsSearch}</span>
            </button>
            <button
              onClick={() => setLang((l) => (l === 'en' ? 'fa' : 'en'))}
              className="flex items-center gap-1 px-2 py-1 rounded-lg text-xs nav-hover"
              style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}
              title="Switch Language (EN / فارسی)"
              aria-label="Switch language"
            >
              <Languages className="w-3.5 h-3.5" />
              <span>{lang === 'en' ? 'فا' : 'EN'}</span>
            </button>
            <button onClick={handleUndo} className="p-1.5 rounded-lg nav-hover" title="Undo Last Operation (Ctrl+Z)" aria-label="Undo last operation">
              <Undo2 className="w-3.5 h-3.5" />
            </button>
            <button
              onClick={async () => {
                try {
                  setUpdateInfo(await checkUpdates());
                } catch (err) {
                  notify(String(err));
                }
              }}
              className="p-1.5 rounded-lg nav-hover"
              title="Check for Updates"
              aria-label="Check for updates"
            >
              <RefreshCw className="w-3.5 h-3.5" />
            </button>
            <button
              onClick={() => setShowSettings((v) => !v)}
              className="p-1.5 rounded-lg nav-hover"
              style={{ color: showSettings ? 'var(--accent)' : 'var(--text-secondary)' }}
              title="Settings & Surface Customizer"
              aria-label="Open settings"
            >
              <SlidersHorizontal className="w-4 h-4" />
            </button>
            <div className="flex items-center gap-0.5 ps-1.5 ms-1" style={{ borderInlineStart: '1px solid var(--border)' }}>
              <button onClick={() => winMinimize()} className="p-1.5 rounded-lg nav-hover" title="Minimize" aria-label="Minimize window"><Minus className="w-3.5 h-3.5" /></button>
              <button onClick={() => winToggleMaximize()} className="p-1.5 rounded-lg nav-hover" title="Maximize / Restore" aria-label="Maximize or restore window"><Maximize2 className="w-3.5 h-3.5" /></button>
              <button onClick={() => winClose()} className="p-1.5 rounded-lg hover:bg-red-500/80 hover:text-white" title="Close" aria-label="Close window"><X className="w-3.5 h-3.5" /></button>
            </div>
          </div>
        </header>

        {/* Toolbar */}
        <div className="flex flex-wrap items-center justify-between gap-2 px-3 py-2" style={{ borderBottom: '1px solid var(--border)' }}>
          <div className="flex items-center gap-1 flex-1 min-w-[220px]">
            <button onClick={() => setShowSidebar((v) => !v)} className="p-1.5 rounded-lg nav-hover" style={{ color: showSidebar ? 'var(--accent)' : undefined }} title="Toggle Sidebar" aria-label="Toggle Sidebar">
              <PanelLeft className="w-4 h-4" />
            </button>
            <button
              disabled={activeTab.histIdx <= 0}
              onClick={() =>
                setTabs((prev) =>
                  prev.map((tab) =>
                    tab.id === activeTab.id && tab.histIdx > 0
                      ? { ...tab, histIdx: tab.histIdx - 1, path: tab.history[tab.histIdx - 1] }
                      : tab
                  )
                )
              }
              className="p-1.5 rounded-lg nav-hover disabled:opacity-30"
              title="Back"
              aria-label="Back"
            >
              <ArrowLeft className="w-4 h-4" />
            </button>
            <button
              disabled={activeTab.histIdx >= activeTab.history.length - 1}
              onClick={() =>
                setTabs((prev) =>
                  prev.map((tab) =>
                    tab.id === activeTab.id && tab.histIdx < tab.history.length - 1
                      ? { ...tab, histIdx: tab.histIdx + 1, path: tab.history[tab.histIdx + 1] }
                      : tab
                  )
                )
              }
              className="p-1.5 rounded-lg nav-hover disabled:opacity-30"
              title="Forward"
              aria-label="Forward"
            >
              <ArrowRight className="w-4 h-4" />
            </button>
            <button disabled={!listing?.parent} onClick={() => listing?.parent && navigateTo(listing.parent)} className="p-1.5 rounded-lg nav-hover disabled:opacity-30" title="Up One Level (Backspace)" aria-label="Up one level">
              <ArrowUp className="w-4 h-4" />
            </button>
            {editingPath ? (
              <input
                autoFocus
                dir="ltr"
                value={pathDraft}
                onChange={(e) => setPathDraft(e.target.value)}
                onBlur={() => setEditingPath(false)}
                onKeyDown={(e) => {
                  if (e.key === 'Enter') {
                    navigateTo(pathDraft);
                    setEditingPath(false);
                  } else if (e.key === 'Escape') {
                    setEditingPath(false);
                  }
                }}
                className="flex-1 min-w-0 px-3 py-1 rounded-lg text-xs font-mono outline-none"
                style={{ background: 'var(--surface-active)', border: '1px solid var(--accent)' }}
                aria-label="Path address input"
              />
            ) : (
              <div
                onClick={() => {
                  setPathDraft(activeTab.path);
                  setEditingPath(true);
                }}
                dir="ltr"
                className="flex-1 min-w-0 px-3 py-1 rounded-lg text-xs font-mono truncate cursor-text"
                style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}
                title="Click to edit path"
              >
                {activeTab.path}
              </div>
            )}
          </div>

          <div className="flex items-center gap-1.5 shrink-0">
            {selectedIds.size > 1 && (
              <span className="px-2 py-0.5 rounded-lg text-xs font-medium" style={{ background: 'var(--accent-soft)', color: 'var(--accent)' }}>
                {selectedIds.size} {t.selectedCount}
              </span>
            )}
            <div className="relative">
              <Search className="w-3.5 h-3.5 absolute start-2.5 top-1/2 -translate-y-1/2 opacity-60 pointer-events-none" />
              <input
                value={filterText}
                onChange={(e) => setFilterText(e.target.value)}
                placeholder={t.filterPlaceholder}
                className="ps-8 pe-2.5 py-1 rounded-lg text-xs w-28 sm:w-36 outline-none"
                style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}
                aria-label="Filter current directory"
              />
            </div>
            {clipboard && clipboard.items.length > 0 && (
              <button onClick={() => handlePaste()} className="flex items-center gap-1 px-2 py-1 rounded-lg text-xs" style={{ background: 'var(--accent-soft)', color: 'var(--accent)' }} title={`Paste (${clipboard.items.length}) (Ctrl+V)`}>
                <Clipboard className="w-3.5 h-3.5" />
                <span>{t.paste}</span>
              </button>
            )}
            <button onClick={() => openTerminal(activeTab.path).catch((e) => notify(String(e)))} className="p-1.5 rounded-lg nav-hover" style={{ background: 'var(--surface)', border: '1px solid var(--border)' }} title={t.openInTerminal} aria-label={t.openInTerminal}>
              <Terminal className="w-3.5 h-3.5" />
            </button>
            <button onClick={handleNewFolder} className="flex items-center gap-1 px-2.5 py-1 rounded-lg text-xs font-medium text-white" style={{ background: 'var(--accent)' }}>
              <FolderPlus className="w-3.5 h-3.5" />
              <span>{t.newFolder}</span>
            </button>
            <div className="flex items-center p-0.5 rounded-lg" style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}>
              <button onClick={() => setViewMode('list')} className="p-1 rounded nav-hover" style={{ color: viewMode === 'list' ? 'var(--accent)' : undefined }} title="List View" aria-label="List View"><List className="w-3.5 h-3.5" /></button>
              <button onClick={() => setViewMode('grid')} className="p-1 rounded nav-hover" style={{ color: viewMode === 'grid' ? 'var(--accent)' : undefined }} title="Grid View" aria-label="Grid View"><LayoutGrid className="w-3.5 h-3.5" /></button>
              <button onClick={() => setViewMode('dual')} className="p-1 rounded nav-hover" style={{ color: viewMode === 'dual' ? 'var(--accent)' : undefined }} title="Dual-Pane View" aria-label="Dual-Pane View"><Columns2 className="w-3.5 h-3.5" /></button>
            </div>
            <button onClick={() => setShowInspector((v) => !v)} className="p-1.5 rounded-lg nav-hover" style={{ background: 'var(--surface)', border: '1px solid var(--border)', color: showInspector ? 'var(--accent)' : undefined }} title="Toggle Inspector" aria-label="Toggle Inspector">
              <PanelRight className="w-4 h-4" />
            </button>
          </div>
        </div>

        {/* Workspace */}
        <div className="flex-1 flex min-h-0 overflow-hidden">
          {showSidebar && (
            <aside className="sidebar-panel w-48 lg:w-52 shrink-0 p-2.5 flex flex-col justify-between overflow-y-auto">
              <div className="space-y-4">
                {specialFolders.length > 0 && (
                  <div>
                    <div className="text-[11px] font-semibold uppercase tracking-wider px-2 pb-1.5" style={{ color: 'var(--text-muted)' }}>{t.quickAccess}</div>
                    <div className="space-y-0.5">
                      {specialFolders.map((sf) => (
                        <button
                          key={sf.id}
                          onClick={() => navigateTo(sf.path)}
                          onDragOver={(e) => { e.preventDefault(); setDragOverPath(sf.path); }}
                          onDragLeave={() => setDragOverPath(null)}
                          onDrop={(e) => handleDropTo(e, sf.path)}
                          className="w-full px-2 py-1.5 rounded-lg text-start text-xs flex items-center gap-2 nav-hover"
                          style={{
                            background: dragOverPath === sf.path ? 'var(--accent-soft)' : activeTab.path === sf.path ? 'var(--surface-active)' : undefined,
                            outline: dragOverPath === sf.path ? '1px dashed var(--accent)' : 'none',
                          }}
                        >
                          {specialFolderIcon(sf.id)}
                          <span className="truncate font-medium" dir="auto">{sf.label}</span>
                        </button>
                      ))}
                    </div>
                  </div>
                )}

                <div>
                  <div className="text-[11px] font-semibold uppercase tracking-wider px-2 pb-1.5" style={{ color: 'var(--text-muted)' }}>{t.drives}</div>
                  <div className="space-y-1.5">
                    {drives.map((d) => (
                      <button
                        key={d.path}
                        onClick={() => navigateTo(d.path)}
                        onDragOver={(e) => { e.preventDefault(); setDragOverPath(d.path); }}
                        onDragLeave={() => setDragOverPath(null)}
                        onDrop={(e) => handleDropTo(e, d.path)}
                        className="w-full p-2 rounded-lg text-start text-xs space-y-1 nav-hover"
                        style={{
                          background: dragOverPath === d.path ? 'var(--accent-soft)' : activeTab.path === d.path ? 'var(--surface-active)' : undefined,
                          outline: dragOverPath === d.path ? '1px dashed var(--accent)' : 'none',
                        }}
                      >
                        <div className="flex items-center justify-between gap-1">
                          <span className="flex items-center gap-1.5 font-medium truncate">
                            <HardDrive className="w-3.5 h-3.5 shrink-0" style={{ color: 'var(--accent)' }} />
                            <span className="truncate" dir="auto">{d.label}</span>
                          </span>
                          <span className="text-[11px] font-mono opacity-75 shrink-0">{d.usedPercent}%</span>
                        </div>
                        <div className="w-full h-1.5 rounded-full overflow-hidden" style={{ background: 'var(--surface)' }}>
                          <div className="h-full rounded-full" style={{ width: `${d.usedPercent}%`, background: 'var(--accent)' }} />
                        </div>
                      </button>
                    ))}
                  </div>
                </div>
              </div>
              <div className="p-2 rounded-xl text-[11px] font-mono" style={{ background: 'var(--surface)', border: '1px solid var(--border)', color: 'var(--text-secondary)' }}>
                Navera v{CURRENT_VERSION} · Rust Win32
              </div>
            </aside>
          )}

          <section className="flex-1 flex min-w-0 overflow-hidden">
            <VirtualizedFileList
              items={visibleItems}
              viewMode={viewMode}
              sortField={sortField}
              sortDir={sortDir}
              activePath={activeTab.path}
              selected={selected}
              selectedIds={selectedIds}
              dragOverPath={dragOverPath}
              renamingPath={renamingPath}
              renameDraft={renameDraft}
              isCut={isCut}
              t={t}
              onToggleSort={toggleSort}
              onItemClick={handleItemClick}
              onItemDoubleClick={(item) => (item.isDir ? navigateTo(item.path) : openNative(item.path))}
              onContextMenu={openContextMenu}
              onDragStart={handleDragStart}
              onDragOverPath={setDragOverPath}
              onDropTo={handleDropTo}
              onRenameDraftChange={setRenameDraft}
              onCommitRename={commitRename}
              onCancelRename={() => setRenamingPath(null)}
            />

            {viewMode === 'dual' && (
              <DualPaneView
                secondaryPath={secondaryPath}
                secondaryListing={secondaryListing}
                secondarySelected={secondarySelected}
                editingSecondaryPath={editingSecondaryPath}
                secondaryPathDraft={secondaryPathDraft}
                primarySelectedCount={selectedEntries.length}
                dragOverPath={dragOverPath}
                onSetSecondaryPath={setSecondaryPath}
                onSelectSecondary={setSecondarySelected}
                onOpenNative={openNative}
                onStartEditPath={() => {
                  setSecondaryPathDraft(secondaryPath);
                  setEditingSecondaryPath(true);
                }}
                onChangePathDraft={setSecondaryPathDraft}
                onFinishEditPath={(commit) => {
                  if (commit && secondaryPathDraft.trim()) setSecondaryPath(secondaryPathDraft.trim());
                  setEditingSecondaryPath(false);
                }}
                onTransferToSecondary={transferPrimaryToSecondary}
                onTransferToPrimary={transferSecondaryToPrimary}
                onDragStart={handleDragStart}
                onDragOverPath={setDragOverPath}
                onDropTo={handleDropTo}
              />
            )}
          </section>

          {showInspector && (
            <InspectorPanel
              selected={selected}
              preview={preview}
              emptyLabel={t.selectToInspect}
              onCopyPath={(p) => {
                navigator.clipboard?.writeText(p);
                notify('Path copied');
              }}
              onCompressZip={handleCompressZip}
              onDelete={() => handleDeleteItems(selectedEntries)}
            />
          )}
        </div>
      </main>

      {contextMenu && (
        <ContextMenu
          menu={contextMenu}
          clipboard={clipboard}
          activePath={activeTab.path}
          selectedEntries={selectedEntries}
          t={t}
          onClose={() => setContextMenu(null)}
          onOpen={(it) => (it.isDir ? navigateTo(it.path) : openNative(it.path))}
          onRename={startRename}
          onCut={(targets) => {
            setClipboard({ mode: 'cut', items: targets.map((i) => ({ path: i.path, name: i.name })) });
            notify(targets.length === 1 ? `Cut ${targets[0].name}` : `Cut ${targets.length} items`);
          }}
          onCopy={(targets) => {
            setClipboard({ mode: 'copy', items: targets.map((i) => ({ path: i.path, name: i.name })) });
            notify(targets.length === 1 ? `Copied ${targets[0].name}` : `Copied ${targets.length} items`);
          }}
          onPaste={handlePaste}
          onOpenTerminal={(dir) => openTerminal(dir).catch((err) => notify(String(err)))}
          onCompressZip={handleCompressZip}
          onProperties={(it) => showProperties(it.path).catch((err) => notify(String(err)))}
          onDelete={handleDeleteItems}
        />
      )}

      {showSettings && (
        <SettingsDrawer
          config={config}
          activePrefs={activePrefs}
          winIntegration={winIntegration}
          barVisible={barVisible}
          shellStatus={shellStatus}
          t={t}
          onClose={() => setShowSettings(false)}
          onReset={resetCurrentTheme}
          onSetTheme={setTheme}
          onUpdateSurface={updateSurface}
          onToggleContextMenu={async (enabled) => {
            try {
              const next = await setContextMenuEnabled(enabled);
              setWinIntegration(next);
              notify(next.contextMenuEnabled ? 'Added "Open in Navera" to context menu' : 'Removed from context menu');
            } catch (err) {
              notify(String(err));
            }
          }}
          onToggleDefaultExplorer={async (enabled) => {
            try {
              const next = await setDefaultExplorerEnabled(enabled);
              setWinIntegration(next);
              notify(next.defaultExplorerEnabled ? 'Navera set as default Explorer (reversible)' : 'Restored default Windows Explorer');
            } catch (err) {
              notify(String(err));
            }
          }}
          onToggleBar={async () => {
            const visible = await toggleBar();
            setBarVisible(visible);
            notify(visible ? 'Navera Bar enabled' : 'Navera Bar hidden');
          }}
          onRestoreWindowsShell={async () => {
            try {
              setShellStatus(await restoreWindowsShell());
              notify('Restored default Windows Shell & Explorer');
            } catch (err) {
              notify(String(err));
            }
          }}
        />
      )}

      {showSearch && (
        <SearchOverlay
          query={searchQuery}
          resp={searchResp}
          indexStats={indexStats}
          hotkeyLabel={hotkeyLabel}
          reindexing={reindexing}
          t={t}
          onChangeQuery={setSearchQuery}
          onClose={() => setShowSearch(false)}
          onSelectMatch={(m) => {
            setShowSearch(false);
            navigateTo(m.isDir ? m.path : m.parent);
          }}
          onReindex={async () => {
            setReindexing(true);
            try {
              const s = await indexAllDrives();
              setIndexStats(s);
              notify(`Indexed ${s.totalIndexed.toLocaleString()} items (${s.source})`);
            } finally {
              setReindexing(false);
            }
          }}
        />
      )}

      {updateInfo && (
        <UpdateModal
          updateInfo={updateInfo}
          t={t}
          onClose={() => setUpdateInfo(null)}
          onDownloadInstall={async () => {
            try {
              notify('Downloading Navera Setup...');
              await downloadAndRunUpdate(updateInfo.setupDownloadUrl!, updateInfo.checksumsUrl, updateInfo.signatureUrl);
            } catch (err) {
              notify(String(err));
            }
          }}
        />
      )}

      {busyOp && (
        <div className="fixed bottom-4 start-4 z-50 px-3.5 py-2 rounded-xl text-xs font-medium glass-modal flex items-center gap-2">
          <RefreshCw className="w-3.5 h-3.5 animate-spin" style={{ color: 'var(--accent)' }} />
          <span>{busyOp}</span>
        </div>
      )}

      {toast && (
        <div className="fixed bottom-4 end-4 z-50 px-3.5 py-2 rounded-xl text-xs font-medium glass-modal">
          {toast}
        </div>
      )}
    </div>
  );
}
