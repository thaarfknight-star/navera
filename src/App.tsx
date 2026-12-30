import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  Archive,
  ArrowDown,
  ArrowLeft,
  ArrowRight,
  ArrowUp,
  Clipboard,
  Columns2,
  Copy,
  Download,
  ExternalLink,
  FileCode2,
  FileText,
  Film,
  Folder,
  FolderPlus,
  HardDrive,
  Image as ImageIcon,
  Info,
  LayoutGrid,
  List,
  Maximize2,
  Minus,
  Monitor,
  Music,
  PanelRight,
  Pencil,
  Plus,
  RefreshCw,
  RotateCcw,
  Scissors,
  Search,
  SlidersHorizontal,
  Terminal,
  Trash2,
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
  enableShellReplacement,
  getShellStatus,
  getIndexStats,
  getInitialPath,
  getSpecialFolders,
  getWindowsIntegration,
  indexAllDrives,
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
  trimMemory,
  undoLast,
  watchDir,
  winClose,
  winMinimize,
  winToggleMaximize,
} from './api';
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
  SortDir,
  SortField,
  SpecialFolder,
  SurfacePrefs,
  ThemeName,
  UpdateInfo,
  ViewMode,
  ShellReplacementStatus,
  WindowsIntegrationStatus,
} from './types';

interface TabItem {
  id: string;
  path: string;
  history: string[];
  histIdx: number;
}

interface ContextMenuState {
  x: number;
  y: number;
  item: FileEntry | null;
}

function formatBytes(bytes: number): string {
  if (bytes <= 0) return '—';
  const units = ['B', 'KB', 'MB', 'GB', 'TB'];
  let val = bytes;
  let i = 0;
  while (val >= 1024 && i < units.length - 1) {
    val /= 1024;
    i++;
  }
  return `${val.toFixed(i === 0 ? 0 : 1)} ${units[i]}`;
}

function formatDate(epochSec: number): string {
  if (!epochSec) return '—';
  const d = new Date(epochSec * 1000);
  if (Number.isNaN(d.getTime())) return '—';
  return d.toLocaleDateString(undefined, { month: 'short', day: '2-digit', year: 'numeric' });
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
  const [selected, setSelected] = useState<FileEntry | null>(null);
  const [preview, setPreview] = useState<FilePreview | null>(null);
  const [viewMode, setViewMode] = useState<ViewMode>('list');
  const [sortField, setSortField] = useState<SortField>('name');
  const [sortDir, setSortDir] = useState<SortDir>('asc');
  const [showInspector, setShowInspector] = useState(true);
  const [showSettings, setShowSettings] = useState(false);
  const [showSearch, setShowSearch] = useState(false);
  const [filterText, setFilterText] = useState('');
  const [searchQuery, setSearchQuery] = useState('');
  const [searchResp, setSearchResp] = useState<SearchResponse | null>(null);
  const [indexStats, setIndexStats] = useState<IndexStats | null>(null);
  const [reindexing, setReindexing] = useState(false);
  const [updateInfo, setUpdateInfo] = useState<UpdateInfo | null>(null);
  const [toast, setToast] = useState<string | null>(null);

  // Phase 1 interactive states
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

  const activeTab = useMemo(
    () => tabs.find((t) => t.id === activeTabId) ?? tabs[0],
    [tabs, activeTabId]
  );

  const notify = useCallback((msg: string) => {
    setToast(msg);
    if (toastTimer.current) window.clearTimeout(toastTimer.current);
    toastTimer.current = window.setTimeout(() => setToast(null), 2600);
  }, []);

  const refreshActiveDir = useCallback(async (targetPath?: string) => {
    const p = targetPath ?? activeTab?.path;
    if (!p) return;
    try {
      const res = await listDir(p);
      setListing(res);
      setSelected((prev) =>
        prev ? res.items.find((i) => i.path === prev.path) ?? res.items[0] ?? null : res.items[0] ?? null
      );
    } catch (err) {
      notify(String(err));
    }
  }, [activeTab?.path, notify]);

  // Apply live CSS variables for all 3 themes
  useEffect(() => {
    const t = config.theme;
    const p: SurfacePrefs = config[t];
    const root = document.documentElement;
    root.setAttribute('data-theme', t);

    const frostFrac = p.frost / 100;
    const bezelFrac = p.bezel / 100;
    let frostBg: string;
    let panelBg: string;

    if (t === 'liquid') {
      frostBg = `rgba(255, 255, 255, ${+(frostFrac * 0.28).toFixed(3)})`;
      panelBg = `rgba(255, 255, 255, ${+(frostFrac * 0.1).toFixed(3)})`;
    } else if (t === 'carbon') {
      frostBg = `rgba(15, 18, 25, ${+frostFrac.toFixed(3)})`;
      panelBg = `rgba(11, 14, 20, ${+(frostFrac * 0.82).toFixed(3)})`;
    } else {
      frostBg = `rgba(255, 255, 255, ${+frostFrac.toFixed(3)})`;
      panelBg = `rgba(244, 247, 251, ${+(frostFrac * 0.86).toFixed(3)})`;
    }

    const disp = document.getElementById('lgDisplacement');
    if (disp) disp.setAttribute('scale', String(p.refraction));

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

    root.style.setProperty('--lg-radius', `${p.radius}px`);
    root.style.setProperty('--lg-frost-bg', frostBg);
    root.style.setProperty('--lg-panel-bg', panelBg);
    root.style.setProperty('--lg-backdrop', backdrop);
    root.style.setProperty('--lg-webkit-backdrop', webkitBackdrop);
    root.style.setProperty('--lg-shadow', shadow);
  }, [config]);

  // Initial load: config, special folders, drives
  useEffect(() => {
    loadConfig().then(setConfig).catch(() => {});
    getSpecialFolders().then(setSpecialFolders).catch(() => {});
    getIndexStats().then(setIndexStats).catch(() => {});
    getWindowsIntegration().then(setWinIntegration).catch(() => {});
    getShellStatus().then(setShellStatus).catch(() => {});
    Promise.all([listDrives(), getInitialPath()]).then(([d, cliPath]) => {
      setDrives(d);
      const start = cliPath || d[0]?.path || 'C:\\';
      setTabs([{ id: 't1', path: start, history: [start], histIdx: 0 }]);
      if (d.length > 1) setSecondaryPath(d[1].path);
    });
  }, []);

  // Load directory & start live OS watcher whenever activeTab.path changes
  useEffect(() => {
    if (!activeTab) return;
    setRenamingPath(null);
    setEditingPath(false);
    refreshActiveDir(activeTab.path);
    watchDir(activeTab.path).catch(() => {});
  }, [activeTab?.path, refreshActiveDir]);

  // Subscribe to Tauri live directory watcher events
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
    listDir(secondaryPath).then(setSecondaryListing).catch(() => {});
  }, [viewMode, secondaryPath]);

  useEffect(() => {
    if (!selected) {
      setPreview(null);
      return;
    }
    readPreview(selected.path).then(setPreview).catch(() => setPreview(null));
  }, [selected?.path]);

  // Close context menu on any outside click
  useEffect(() => {
    if (!contextMenu) return;
    const close = () => setContextMenu(null);
    window.addEventListener('click', close);
    return () => window.removeEventListener('click', close);
  }, [contextMenu]);

  const navigateTo = useCallback((path: string) => {
    const trimmed = path.trim();
    if (!trimmed) return;
    setTabs((prev) =>
      prev.map((t) =>
        t.id === activeTab.id
          ? { ...t, path: trimmed, history: [...t.history.slice(0, t.histIdx + 1), trimmed], histIdx: t.histIdx + 1 }
          : t
      )
    );
  }, [activeTab?.id]);

  useEffect(() => {
    let unNav: (() => void) | null = null;
    let unIdx: (() => void) | null = null;
    onNavigate((targetPath) => {
      navigateTo(targetPath);
    }).then((fn) => {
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

  const handlePaste = useCallback(async (destDir?: string) => {
    if (!clipboard) return;
    const target = destDir ?? activeTab.path;
    try {
      if (clipboard.mode === 'copy') {
        await copyItem(clipboard.path, target);
        notify(`Copied ${clipboard.name}`);
      } else {
        await moveItem(clipboard.path, target);
        setClipboard(null);
        notify(`Moved ${clipboard.name}`);
      }
      await refreshActiveDir();
      if (viewMode === 'dual') listDir(secondaryPath).then(setSecondaryListing).catch(() => {});
    } catch (err) {
      notify(String(err));
    }
  }, [clipboard, activeTab?.path, refreshActiveDir, viewMode, secondaryPath, notify]);

  const handleUndo = useCallback(async () => {
    try {
      const msg = await undoLast();
      await refreshActiveDir();
      if (viewMode === 'dual') listDir(secondaryPath).then(setSecondaryListing).catch(() => {});
      notify(msg);
    } catch (err) {
      notify(String(err));
    }
  }, [refreshActiveDir, viewMode, secondaryPath, notify]);

  const handleDelete = useCallback(async (item: FileEntry) => {
    try {
      await deleteToTrash(item.path);
      await refreshActiveDir();
      notify(`Moved ${item.name} to Recycle Bin`);
    } catch (err) {
      notify(String(err));
    }
  }, [refreshActiveDir, notify]);

  // Global keyboard shortcuts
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
        setContextMenu(null);
        setRenamingPath(null);
        setEditingPath(false);
        return;
      }
      if (inInput) return;

      if (e.key === 'F2' && selected) {
        e.preventDefault();
        startRename(selected);
      } else if (e.key === 'F5') {
        e.preventDefault();
        refreshActiveDir();
        notify('Refreshed');
      } else if (e.key === 'Delete' && selected) {
        e.preventDefault();
        handleDelete(selected);
      } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'c' && selected) {
        e.preventDefault();
        setClipboard({ mode: 'copy', path: selected.path, name: selected.name });
        notify(`Copied ${selected.name}`);
      } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'x' && selected) {
        e.preventDefault();
        setClipboard({ mode: 'cut', path: selected.path, name: selected.name });
        notify(`Cut ${selected.name}`);
      } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'v' && clipboard) {
        e.preventDefault();
        handlePaste();
      } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'z') {
        e.preventDefault();
        handleUndo();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [selected, clipboard, startRename, refreshActiveDir, handleDelete, handlePaste, handleUndo, notify]);

  useEffect(() => {
    if (!showSearch) return;
    searchIndex(searchQuery).then(setSearchResp).catch(() => {});
  }, [showSearch, searchQuery]);

  const updateSurface = (key: keyof SurfacePrefs, val: number) => {
    setConfig((prev) => {
      const next: NaveraConfig = {
        ...prev,
        [prev.theme]: { ...prev[prev.theme], [key]: val },
      };
      saveConfig(next).catch(() => {});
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

  const toggleSort = (field: SortField) => {
    if (sortField === field) {
      setSortDir((d) => (d === 'asc' ? 'desc' : 'asc'));
    } else {
      setSortField(field);
      setSortDir('asc');
    }
  };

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
    }
  };

  const openContextMenu = (e: React.MouseEvent, item: FileEntry | null) => {
    e.preventDefault();
    e.stopPropagation();
    if (item) setSelected(item);
    const x = Math.min(e.clientX, window.innerWidth - 220);
    const y = Math.min(e.clientY, window.innerHeight - 310);
    setContextMenu({ x: Math.max(8, x), y: Math.max(8, y), item });
  };

  const activePrefs = config[config.theme];
  const sortArrow = (field: SortField) =>
    sortField === field ? (
      sortDir === 'asc' ? <ArrowUp className="w-3 h-3 inline ml-1" /> : <ArrowDown className="w-3 h-3 inline ml-1" />
    ) : null;

  return (
    <div className="h-screen w-screen p-2 flex flex-col relative select-none" style={{ background: 'var(--bg-desktop)' }}>
      {/* Liquid Glass SVG Refraction Filter */}
      <svg width="0" height="0" style={{ position: 'absolute', pointerEvents: 'none' }} aria-hidden="true">
        <defs>
          <filter id="lg-filter" x="-10%" y="-10%" width="120%" height="120%" colorInterpolationFilters="sRGB">
            <feTurbulence type="fractalNoise" baseFrequency="0.008 0.008" numOctaves={2} seed={7} result="noise" />
            <feGaussianBlur in="noise" stdDeviation="2.5" result="smoothNoise" />
            <feDisplacementMap id="lgDisplacement" in="SourceGraphic" in2="smoothNoise" scale={activePrefs.refraction} xChannelSelector="R" yChannelSelector="G" />
          </filter>
        </defs>
      </svg>

      {/* Main Navera Window */}
      <main className="win-shell flex-1 min-h-0 flex flex-col overflow-hidden">
        {/* Titlebar & Tabs */}
        <header className="flex items-center justify-between gap-2 px-3 py-2" style={{ borderBottom: '1px solid var(--border)' }} data-tauri-drag-region>
          <div className="flex items-center gap-2 min-w-0 flex-1">
            <span className="font-semibold text-sm tracking-tight px-1" style={{ color: 'var(--accent)' }}>Navera</span>
            <div className="flex items-center gap-1 overflow-x-auto min-w-0">
              {tabs.map((tab) => {
                const label = tab.path.split(/[\\/]/).filter(Boolean).pop() || tab.path;
                const active = tab.id === activeTab.id;
                return (
                  <div
                    key={tab.id}
                    onClick={() => setActiveTabId(tab.id)}
                    className="flex items-center gap-1.5 px-2.5 py-1 rounded-lg text-xs cursor-pointer shrink-0"
                    style={{
                      background: active ? 'var(--surface-active)' : 'transparent',
                      color: active ? 'var(--text-primary)' : 'var(--text-secondary)',
                    }}
                  >
                    <Folder className="w-3.5 h-3.5" style={{ color: 'var(--accent)' }} />
                    <span>{label}</span>
                    {tabs.length > 1 && (
                      <button
                        onClick={(e) => {
                          e.stopPropagation();
                          const next = tabs.filter((t) => t.id !== tab.id);
                          setTabs(next);
                          if (activeTabId === tab.id) setActiveTabId(next[0].id);
                        }}
                        className="hover:opacity-80"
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
              className="p-1 rounded-lg hover:bg-white/10"
              title="New Tab"
            >
              <Plus className="w-4 h-4" />
            </button>
          </div>

          <div className="flex items-center gap-1.5 shrink-0">
            <button
              onClick={() => setShowSearch(true)}
              className="flex items-center gap-1.5 px-2.5 py-1 rounded-lg text-xs"
              style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}
              title="NTFS Instant Search (Ctrl+K)"
            >
              <Zap className="w-3.5 h-3.5" style={{ color: 'var(--accent)' }} />
              <span>NTFS Search</span>
            </button>
            <button
              onClick={handleUndo}
              className="p-1.5 rounded-lg hover:bg-white/10"
              title="Undo Last Operation (Ctrl+Z)"
            >
              <Undo2 className="w-3.5 h-3.5" />
            </button>
            <button
              onClick={async () => {
                const info = await checkUpdates();
                setUpdateInfo(info);
              }}
              className="p-1.5 rounded-lg hover:bg-white/10"
              title="Check for Updates"
            >
              <RefreshCw className="w-3.5 h-3.5" />
            </button>
            <button
              onClick={() => setShowSettings((v) => !v)}
              className="p-1.5 rounded-lg hover:bg-white/10"
              style={{ color: showSettings ? 'var(--accent)' : 'var(--text-secondary)' }}
              title="Settings & Surface Customizer"
            >
              <SlidersHorizontal className="w-4 h-4" />
            </button>
            {/* Frameless Window Controls */}
            <div className="flex items-center gap-0.5 pl-1.5 ml-1" style={{ borderLeft: '1px solid var(--border)' }}>
              <button onClick={() => winMinimize()} className="p-1.5 rounded-lg hover:bg-white/10" title="Minimize">
                <Minus className="w-3.5 h-3.5" />
              </button>
              <button onClick={() => winToggleMaximize()} className="p-1.5 rounded-lg hover:bg-white/10" title="Maximize / Restore">
                <Maximize2 className="w-3 h-3" />
              </button>
              <button onClick={() => winClose()} className="p-1.5 rounded-lg hover:bg-red-500/80 hover:text-white" title="Close">
                <X className="w-3.5 h-3.5" />
              </button>
            </div>
          </div>
        </header>

        {/* Toolbar */}
        <div className="flex items-center justify-between gap-2 px-3 py-2" style={{ borderBottom: '1px solid var(--border)' }}>
          <div className="flex items-center gap-1 flex-1 min-w-0">
            <button
              disabled={activeTab.histIdx <= 0}
              onClick={() =>
                setTabs((prev) =>
                  prev.map((t) =>
                    t.id === activeTab.id && t.histIdx > 0
                      ? { ...t, histIdx: t.histIdx - 1, path: t.history[t.histIdx - 1] }
                      : t
                  )
                )
              }
              className="p-1.5 rounded-lg hover:bg-white/10 disabled:opacity-30"
              title="Back"
            >
              <ArrowLeft className="w-4 h-4" />
            </button>
            <button
              disabled={activeTab.histIdx >= activeTab.history.length - 1}
              onClick={() =>
                setTabs((prev) =>
                  prev.map((t) =>
                    t.id === activeTab.id && t.histIdx < t.history.length - 1
                      ? { ...t, histIdx: t.histIdx + 1, path: t.history[t.histIdx + 1] }
                      : t
                  )
                )
              }
              className="p-1.5 rounded-lg hover:bg-white/10 disabled:opacity-30"
              title="Forward"
            >
              <ArrowRight className="w-4 h-4" />
            </button>
            <button
              disabled={!listing?.parent}
              onClick={() => listing?.parent && navigateTo(listing.parent)}
              className="p-1.5 rounded-lg hover:bg-white/10 disabled:opacity-30"
              title="Up One Level"
            >
              <ArrowUp className="w-4 h-4" />
            </button>
            {editingPath ? (
              <input
                autoFocus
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
              />
            ) : (
              <div
                onClick={() => {
                  setPathDraft(activeTab.path);
                  setEditingPath(true);
                }}
                className="flex-1 min-w-0 px-3 py-1 rounded-lg text-xs font-mono truncate cursor-text"
                style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}
                title="Click to edit path"
              >
                {activeTab.path}
              </div>
            )}
          </div>

          <div className="flex items-center gap-1.5 shrink-0">
            <div className="relative">
              <Search className="w-3.5 h-3.5 absolute left-2.5 top-1/2 -translate-y-1/2 opacity-60" />
              <input
                value={filterText}
                onChange={(e) => setFilterText(e.target.value)}
                placeholder="Filter..."
                className="pl-8 pr-2.5 py-1 rounded-lg text-xs w-36 outline-none"
                style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}
              />
            </div>
            {clipboard && (
              <button
                onClick={() => handlePaste()}
                className="flex items-center gap-1 px-2 py-1 rounded-lg text-xs"
                style={{ background: 'var(--accent-soft)', color: 'var(--accent)' }}
                title={`Paste ${clipboard.name} (Ctrl+V)`}
              >
                <Clipboard className="w-3.5 h-3.5" />
                <span>Paste</span>
              </button>
            )}
            <button
              onClick={() => openTerminal(activeTab.path).catch((e) => notify(String(e)))}
              className="p-1.5 rounded-lg hover:bg-white/10"
              style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}
              title="Open in Terminal"
            >
              <Terminal className="w-3.5 h-3.5" />
            </button>
            <button
              onClick={async () => {
                const name = `New Folder ${Date.now().toString().slice(-3)}`;
                try {
                  await createFolder(activeTab.path, name);
                  await refreshActiveDir();
                  notify(`Created ${name}`);
                } catch (err) {
                  notify(String(err));
                }
              }}
              className="flex items-center gap-1 px-2.5 py-1 rounded-lg text-xs font-medium text-white"
              style={{ background: 'var(--accent)' }}
            >
              <FolderPlus className="w-3.5 h-3.5" />
              <span>New</span>
            </button>
            <div className="flex items-center p-0.5 rounded-lg" style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}>
              <button onClick={() => setViewMode('list')} className="p-1 rounded" style={{ color: viewMode === 'list' ? 'var(--accent)' : undefined }} title="List View"><List className="w-3.5 h-3.5" /></button>
              <button onClick={() => setViewMode('grid')} className="p-1 rounded" style={{ color: viewMode === 'grid' ? 'var(--accent)' : undefined }} title="Grid View"><LayoutGrid className="w-3.5 h-3.5" /></button>
              <button onClick={() => setViewMode('dual')} className="p-1 rounded" style={{ color: viewMode === 'dual' ? 'var(--accent)' : undefined }} title="Dual-Pane View"><Columns2 className="w-3.5 h-3.5" /></button>
            </div>
            <button
              onClick={() => setShowInspector((v) => !v)}
              className="p-1.5 rounded-lg"
              style={{ background: 'var(--surface)', border: '1px solid var(--border)', color: showInspector ? 'var(--accent)' : undefined }}
              title="Toggle Inspector"
            >
              <PanelRight className="w-4 h-4" />
            </button>
          </div>
        </div>

        {/* Workspace */}
        <div className="flex-1 flex min-h-0 overflow-hidden">
          {/* Sidebar */}
          <aside className="sidebar-panel w-52 shrink-0 p-2.5 flex flex-col justify-between overflow-y-auto">
            <div className="space-y-4">
              {specialFolders.length > 0 && (
                <div>
                  <div className="text-[10px] font-semibold uppercase tracking-wider px-2 pb-1.5" style={{ color: 'var(--text-muted)' }}>Quick Access</div>
                  <div className="space-y-0.5">
                    {specialFolders.map((sf) => (
                      <button
                        key={sf.id}
                        onClick={() => navigateTo(sf.path)}
                        onDragOver={(e) => { e.preventDefault(); setDragOverPath(sf.path); }}
                        onDragLeave={() => setDragOverPath(null)}
                        onDrop={(e) => handleDropTo(e, sf.path)}
                        className="w-full px-2 py-1.5 rounded-lg text-left text-xs flex items-center gap-2 hover:bg-white/10"
                        style={{
                          background: dragOverPath === sf.path ? 'var(--accent-soft)' : activeTab.path === sf.path ? 'var(--surface-active)' : 'transparent',
                          outline: dragOverPath === sf.path ? '1px dashed var(--accent)' : 'none',
                        }}
                      >
                        {specialFolderIcon(sf.id)}
                        <span className="truncate font-medium">{sf.label}</span>
                      </button>
                    ))}
                  </div>
                </div>
              )}

              <div>
                <div className="text-[10px] font-semibold uppercase tracking-wider px-2 pb-1.5" style={{ color: 'var(--text-muted)' }}>Drives · NTFS</div>
                <div className="space-y-1.5">
                  {drives.map((d) => (
                    <button
                      key={d.path}
                      onClick={() => navigateTo(d.path)}
                      onDragOver={(e) => { e.preventDefault(); setDragOverPath(d.path); }}
                      onDragLeave={() => setDragOverPath(null)}
                      onDrop={(e) => handleDropTo(e, d.path)}
                      className="w-full p-2 rounded-lg text-left text-xs space-y-1 hover:bg-white/10"
                      style={{
                        background: dragOverPath === d.path ? 'var(--accent-soft)' : activeTab.path === d.path ? 'var(--surface-active)' : 'transparent',
                        outline: dragOverPath === d.path ? '1px dashed var(--accent)' : 'none',
                      }}
                    >
                      <div className="flex items-center justify-between">
                        <span className="flex items-center gap-1.5 font-medium truncate"><HardDrive className="w-3.5 h-3.5 shrink-0" style={{ color: 'var(--accent)' }} /><span className="truncate">{d.label}</span></span>
                        <span className="text-[10px] font-mono opacity-70">{d.usedPercent}%</span>
                      </div>
                      <div className="w-full h-1.5 rounded-full overflow-hidden" style={{ background: 'var(--surface)' }}>
                        <div className="h-full rounded-full" style={{ width: `${d.usedPercent}%`, background: 'var(--accent)' }} />
                      </div>
                    </button>
                  ))}
                </div>
              </div>
            </div>
            <div className="p-2 rounded-xl text-[10px] font-mono" style={{ background: 'var(--surface)', border: '1px solid var(--border)', color: 'var(--text-secondary)' }}>
              Navera v{CURRENT_VERSION} · Rust Win32
            </div>
          </aside>

          {/* Primary File List / Grid */}
          <section className="flex-1 flex min-w-0 overflow-hidden">
            <div
              className="flex-1 overflow-y-auto p-2.5"
              onContextMenu={(e) => openContextMenu(e, null)}
            >
              {viewMode === 'grid' ? (
                <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-4 gap-2">
                  {visibleItems.map((item) => (
                    <div
                      key={item.id}
                      draggable
                      onDragStart={(e) => handleDragStart(e, item)}
                      onDragOver={(e) => { if (item.isDir) { e.preventDefault(); setDragOverPath(item.path); } }}
                      onDragLeave={() => setDragOverPath(null)}
                      onDrop={(e) => { if (item.isDir) handleDropTo(e, item.path); }}
                      onClick={() => setSelected(item)}
                      onDoubleClick={() => (item.isDir ? navigateTo(item.path) : openNative(item.path))}
                      onContextMenu={(e) => openContextMenu(e, item)}
                      className="p-3 rounded-xl cursor-pointer flex flex-col items-center text-center gap-2 hover:bg-white/10"
                      style={{
                        background: dragOverPath === item.path ? 'var(--accent-soft)' : selected?.id === item.id ? 'var(--surface-active)' : 'transparent',
                        outline: dragOverPath === item.path ? '1px dashed var(--accent)' : 'none',
                        opacity: clipboard?.mode === 'cut' && clipboard.path === item.path ? 0.5 : 1,
                      }}
                    >
                      {item.isDir ? <Folder className="w-7 h-7" style={{ color: 'var(--accent)' }} /> : <FileCode2 className="w-7 h-7" style={{ color: 'var(--accent-2)' }} />}
                      {renamingPath === item.path ? (
                        <input
                          autoFocus
                          value={renameDraft}
                          onChange={(e) => setRenameDraft(e.target.value)}
                          onBlur={commitRename}
                          onClick={(e) => e.stopPropagation()}
                          onKeyDown={(e) => {
                            if (e.key === 'Enter') commitRename();
                            else if (e.key === 'Escape') setRenamingPath(null);
                          }}
                          className="w-full px-1.5 py-0.5 rounded text-xs text-center outline-none"
                          style={{ background: 'var(--surface)', border: '1px solid var(--accent)' }}
                        />
                      ) : (
                        <div className="text-xs font-medium truncate w-full">{item.name}</div>
                      )}
                    </div>
                  ))}
                </div>
              ) : (
                <div className="space-y-0.5">
                  {/* Sortable Header */}
                  <div className="grid grid-cols-12 gap-2 px-3 py-1 text-[10px] font-semibold uppercase tracking-wider" style={{ color: 'var(--text-muted)', borderBottom: '1px solid var(--border)' }}>
                    <button onClick={() => toggleSort('name')} className="col-span-5 text-left hover:opacity-100">Name{sortArrow('name')}</button>
                    <button onClick={() => toggleSort('fileType')} className="col-span-3 text-left hover:opacity-100">Type{sortArrow('fileType')}</button>
                    <button onClick={() => toggleSort('modifiedEpoch')} className="col-span-2 text-left hover:opacity-100">Modified{sortArrow('modifiedEpoch')}</button>
                    <button onClick={() => toggleSort('sizeBytes')} className="col-span-2 text-right hover:opacity-100">Size{sortArrow('sizeBytes')}</button>
                  </div>
                  {visibleItems.map((item) => (
                    <div
                      key={item.id}
                      draggable
                      onDragStart={(e) => handleDragStart(e, item)}
                      onDragOver={(e) => { if (item.isDir) { e.preventDefault(); setDragOverPath(item.path); } }}
                      onDragLeave={() => setDragOverPath(null)}
                      onDrop={(e) => { if (item.isDir) handleDropTo(e, item.path); }}
                      onClick={() => setSelected(item)}
                      onDoubleClick={() => (item.isDir ? navigateTo(item.path) : openNative(item.path))}
                      onContextMenu={(e) => openContextMenu(e, item)}
                      className="grid grid-cols-12 gap-2 items-center px-3 py-1.5 rounded-lg text-xs cursor-pointer hover:bg-white/10"
                      style={{
                        background: dragOverPath === item.path ? 'var(--accent-soft)' : selected?.id === item.id ? 'var(--surface-active)' : 'transparent',
                        outline: dragOverPath === item.path ? '1px dashed var(--accent)' : 'none',
                        opacity: clipboard?.mode === 'cut' && clipboard.path === item.path ? 0.5 : 1,
                      }}
                    >
                      <div className="col-span-5 flex items-center gap-2 min-w-0">
                        {item.isDir ? <Folder className="w-4 h-4 shrink-0" style={{ color: 'var(--accent)' }} /> : <FileText className="w-4 h-4 shrink-0" style={{ color: 'var(--accent-2)' }} />}
                        {renamingPath === item.path ? (
                          <input
                            autoFocus
                            value={renameDraft}
                            onChange={(e) => setRenameDraft(e.target.value)}
                            onBlur={commitRename}
                            onClick={(e) => e.stopPropagation()}
                            onKeyDown={(e) => {
                              if (e.key === 'Enter') commitRename();
                              else if (e.key === 'Escape') setRenamingPath(null);
                            }}
                            className="flex-1 min-w-0 px-1.5 py-0.5 rounded text-xs outline-none"
                            style={{ background: 'var(--surface)', border: '1px solid var(--accent)' }}
                          />
                        ) : (
                          <span className="truncate font-medium">{item.name}</span>
                        )}
                      </div>
                      <div className="col-span-3 truncate text-[11px]" style={{ color: 'var(--text-secondary)' }}>{item.fileType}</div>
                      <div className="col-span-2 truncate font-mono text-[10.5px]" style={{ color: 'var(--text-muted)' }}>{formatDate(item.modifiedEpoch)}</div>
                      <div className="col-span-2 text-right font-mono text-[11px]" style={{ color: 'var(--text-muted)' }}>{formatBytes(item.sizeBytes)}</div>
                    </div>
                  ))}
                </div>
              )}
            </div>

            {/* Dual-Pane Secondary Pane */}
            {viewMode === 'dual' && (
              <div className="flex-1 flex flex-col min-w-0 overflow-hidden" style={{ borderLeft: '1px solid var(--border)' }}>
                <div className="flex items-center justify-between gap-1 px-3 py-1.5 text-xs font-mono" style={{ borderBottom: '1px solid var(--border)' }}>
                  <span className="truncate">{secondaryPath}</span>
                  <div className="flex items-center gap-1 shrink-0">
                    <button
                      onClick={async () => {
                        if (!selected) return;
                        try {
                          await copyItem(selected.path, secondaryPath);
                          listDir(secondaryPath).then(setSecondaryListing);
                          notify(`Copied ${selected.name}`);
                        } catch (err) {
                          notify(String(err));
                        }
                      }}
                      className="px-2 py-0.5 rounded text-[11px] font-sans"
                      style={{ background: 'var(--accent-soft)', color: 'var(--accent)' }}
                    >
                      Copy →
                    </button>
                    <button
                      onClick={async () => {
                        if (!selected) return;
                        try {
                          await moveItem(selected.path, secondaryPath);
                          await refreshActiveDir();
                          listDir(secondaryPath).then(setSecondaryListing);
                          notify(`Moved ${selected.name}`);
                        } catch (err) {
                          notify(String(err));
                        }
                      }}
                      className="px-2 py-0.5 rounded text-[11px] font-sans"
                      style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}
                    >
                      Move →
                    </button>
                  </div>
                </div>
                <div
                  className="flex-1 overflow-y-auto p-2 space-y-0.5"
                  onDragOver={(e) => { e.preventDefault(); setDragOverPath(secondaryPath); }}
                  onDragLeave={() => setDragOverPath(null)}
                  onDrop={(e) => handleDropTo(e, secondaryPath)}
                  style={{ outline: dragOverPath === secondaryPath ? '1px dashed var(--accent)' : 'none' }}
                >
                  {(secondaryListing?.items ?? []).map((item) => (
                    <div
                      key={item.id}
                      onDoubleClick={() => item.isDir && setSecondaryPath(item.path)}
                      className="flex items-center justify-between px-2.5 py-1.5 rounded-lg text-xs cursor-pointer hover:bg-white/10"
                    >
                      <span className="truncate">{item.name}</span>
                      <span className="font-mono text-[10px] opacity-65">{formatBytes(item.sizeBytes)}</span>
                    </div>
                  ))}
                </div>
              </div>
            )}
          </section>

          {/* Inspector */}
          {showInspector && (
            <aside className="inspector-panel w-72 shrink-0 p-3 flex flex-col overflow-hidden">
              {selected ? (
                <>
                  <div className="pb-3 mb-3" style={{ borderBottom: '1px solid var(--border)' }}>
                    <div className="text-xs font-semibold truncate">{selected.name}</div>
                    <div className="text-[11px]" style={{ color: 'var(--text-muted)' }}>{selected.fileType} · {formatBytes(selected.sizeBytes)}</div>
                  </div>
                  {preview?.previewKind === 'image' && preview.mime ? (
                    <div className="flex-1 rounded-xl overflow-hidden flex items-center justify-center p-2" style={{ background: 'var(--code-bg)', border: '1px solid var(--border)' }}>
                      <img
                        src={`data:${preview.mime};base64,${preview.content}`}
                        alt={selected.name}
                        className="max-w-full max-h-full object-contain rounded-lg"
                      />
                    </div>
                  ) : (
                    <pre className="flex-1 p-2.5 rounded-xl text-[10.5px] font-mono overflow-auto whitespace-pre-wrap" style={{ background: 'var(--code-bg)', border: '1px solid var(--border)', color: 'var(--text-secondary)' }}>
                      {preview?.content ?? 'Loading preview...'}
                    </pre>
                  )}
                  <div className="grid grid-cols-3 gap-1.5 pt-2.5">
                    <button
                      onClick={() => { navigator.clipboard?.writeText(selected.path); notify('Path copied'); }}
                      className="flex items-center justify-center gap-1 py-1.5 rounded-lg text-[11px]"
                      style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}
                    >
                      <Copy className="w-3 h-3" /> Path
                    </button>
                    <button
                      onClick={async () => {
                        try {
                          await compressZip(selected.path, `${selected.path}.zip`);
                          await refreshActiveDir();
                          notify('ZIP created');
                        } catch (err) {
                          notify(String(err));
                        }
                      }}
                      className="flex items-center justify-center gap-1 py-1.5 rounded-lg text-[11px]"
                      style={{ background: 'var(--accent-soft)', color: 'var(--accent)' }}
                    >
                      <Archive className="w-3 h-3" /> ZIP
                    </button>
                    <button
                      onClick={() => handleDelete(selected)}
                      className="flex items-center justify-center gap-1 py-1.5 rounded-lg text-[11px] bg-red-500/15 text-red-400"
                    >
                      <Trash2 className="w-3 h-3" /> Trash
                    </button>
                  </div>
                </>
              ) : (
                <div className="m-auto text-xs opacity-60">Select a file to inspect</div>
              )}
            </aside>
          )}
        </div>
      </main>

      {/* Right-Click Context Menu */}
      {contextMenu && (
        <div
          className="fixed z-50 w-52 glass-modal p-1.5 text-xs space-y-0.5"
          style={{ left: contextMenu.x, top: contextMenu.y }}
          onClick={(e) => e.stopPropagation()}
        >
          {contextMenu.item && (
            <>
              <button
                onClick={() => {
                  const it = contextMenu.item!;
                  setContextMenu(null);
                  if (it.isDir) navigateTo(it.path);
                  else openNative(it.path);
                }}
                className="w-full flex items-center gap-2 px-2.5 py-1.5 rounded-lg hover:bg-white/10"
              >
                <ExternalLink className="w-3.5 h-3.5" style={{ color: 'var(--accent)' }} />
                <span>Open</span>
              </button>
              <button
                onClick={() => {
                  const it = contextMenu.item!;
                  setContextMenu(null);
                  startRename(it);
                }}
                className="w-full flex items-center justify-between px-2.5 py-1.5 rounded-lg hover:bg-white/10"
              >
                <span className="flex items-center gap-2"><Pencil className="w-3.5 h-3.5" /> Rename</span>
                <span className="text-[10px] opacity-55">F2</span>
              </button>
              <button
                onClick={() => {
                  const it = contextMenu.item!;
                  setContextMenu(null);
                  setClipboard({ mode: 'cut', path: it.path, name: it.name });
                  notify(`Cut ${it.name}`);
                }}
                className="w-full flex items-center justify-between px-2.5 py-1.5 rounded-lg hover:bg-white/10"
              >
                <span className="flex items-center gap-2"><Scissors className="w-3.5 h-3.5" /> Cut</span>
                <span className="text-[10px] opacity-55">Ctrl+X</span>
              </button>
              <button
                onClick={() => {
                  const it = contextMenu.item!;
                  setContextMenu(null);
                  setClipboard({ mode: 'copy', path: it.path, name: it.name });
                  notify(`Copied ${it.name}`);
                }}
                className="w-full flex items-center justify-between px-2.5 py-1.5 rounded-lg hover:bg-white/10"
              >
                <span className="flex items-center gap-2"><Copy className="w-3.5 h-3.5" /> Copy</span>
                <span className="text-[10px] opacity-55">Ctrl+C</span>
              </button>
            </>
          )}
          {clipboard && (
            <button
              onClick={() => {
                const target = contextMenu.item?.isDir ? contextMenu.item.path : activeTab.path;
                setContextMenu(null);
                handlePaste(target);
              }}
              className="w-full flex items-center justify-between px-2.5 py-1.5 rounded-lg hover:bg-white/10"
            >
              <span className="flex items-center gap-2"><Clipboard className="w-3.5 h-3.5" /> Paste</span>
              <span className="text-[10px] opacity-55">Ctrl+V</span>
            </button>
          )}
          <button
            onClick={() => {
              const dir = contextMenu.item?.isDir ? contextMenu.item.path : activeTab.path;
              setContextMenu(null);
              openTerminal(dir).catch((err) => notify(String(err)));
            }}
            className="w-full flex items-center gap-2 px-2.5 py-1.5 rounded-lg hover:bg-white/10"
          >
            <Terminal className="w-3.5 h-3.5" />
            <span>Open in Terminal</span>
          </button>
          {contextMenu.item && (
            <>
              <button
                onClick={async () => {
                  const it = contextMenu.item!;
                  setContextMenu(null);
                  try {
                    await compressZip(it.path, `${it.path}.zip`);
                    await refreshActiveDir();
                    notify('ZIP created');
                  } catch (err) {
                    notify(String(err));
                  }
                }}
                className="w-full flex items-center gap-2 px-2.5 py-1.5 rounded-lg hover:bg-white/10"
              >
                <Archive className="w-3.5 h-3.5" />
                <span>Compress to ZIP</span>
              </button>
              <button
                onClick={() => {
                  const it = contextMenu.item!;
                  setContextMenu(null);
                  showProperties(it.path).catch((err) => notify(String(err)));
                }}
                className="w-full flex items-center gap-2 px-2.5 py-1.5 rounded-lg hover:bg-white/10"
              >
                <Info className="w-3.5 h-3.5" />
                <span>Properties</span>
              </button>
              <button
                onClick={() => {
                  const it = contextMenu.item!;
                  setContextMenu(null);
                  handleDelete(it);
                }}
                className="w-full flex items-center justify-between px-2.5 py-1.5 rounded-lg text-red-400 hover:bg-red-500/15"
              >
                <span className="flex items-center gap-2"><Trash2 className="w-3.5 h-3.5" /> Move to Recycle Bin</span>
                <span className="text-[10px] opacity-65">Del</span>
              </button>
            </>
          )}
        </div>
      )}

      {/* Settings & Live Surface Customizer Drawer */}
      {showSettings && (
        <div className="fixed top-14 right-4 bottom-6 z-40 w-80 glass-modal overflow-hidden flex flex-col">
          <div className="flex items-center justify-between px-4 py-3" style={{ borderBottom: '1px solid var(--border)' }}>
            <div className="flex items-center gap-2">
              <span className="font-semibold text-sm">Settings</span>
              <button
                onClick={() => setConfig((prev) => ({ ...prev, [prev.theme]: { ...DEFAULT_CONFIG[prev.theme] } }))}
                className="flex items-center gap-1 px-2 py-0.5 rounded-lg text-[11px]"
                style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}
              >
                <RotateCcw className="w-3 h-3" /> Reset
              </button>
            </div>
            <button onClick={() => setShowSettings(false)}><X className="w-4 h-4" /></button>
          </div>
          <div className="p-4 space-y-4 text-xs overflow-y-auto">
            <div className="grid grid-cols-3 gap-1.5">
              {(['carbon', 'liquid', 'light'] as ThemeName[]).map((t) => (
                <button
                  key={t}
                  onClick={() => setTheme(t)}
                  className="p-2 rounded-xl text-center font-medium capitalize"
                  style={{
                    background: 'var(--surface)',
                    border: `1px solid ${config.theme === t ? 'var(--accent)' : 'var(--border)'}`,
                  }}
                >
                  {t === 'liquid' ? 'Liquid Glass' : t === 'carbon' ? 'Carbon Rust' : 'Arctic Light'}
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
                  <span className="font-semibold" style={{ color: 'var(--accent)' }}>{label}</span>
                  <span className="font-mono text-[11px]">{activePrefs[key]}{unit}</span>
                </div>
                <input
                  type="range"
                  min={min}
                  max={max}
                  value={activePrefs[key]}
                  onChange={(e) => updateSurface(key, Number(e.target.value))}
                  className="nav-slider"
                />
              </div>
            ))}

            <div className="pt-3 space-y-2.5" style={{ borderTop: '1px solid var(--border)' }}>
              <div className="text-[10px] font-semibold uppercase tracking-wider" style={{ color: 'var(--text-muted)' }}>
                Windows Integration (Reversible HKCU)
              </div>
              <label className="flex items-center justify-between gap-2 p-2.5 rounded-xl cursor-pointer" style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}>
                <div>
                  <div className="font-medium">Context Menu</div>
                  <div className="text-[10.5px] opacity-65">Add "Open in Navera" to folders &amp; drives</div>
                </div>
                <input
                  type="checkbox"
                  checked={winIntegration.contextMenuEnabled}
                  onChange={async (e) => {
                    try {
                      const next = await setContextMenuEnabled(e.target.checked);
                      setWinIntegration(next);
                      notify(next.contextMenuEnabled ? 'Added "Open in Navera" to context menu' : 'Removed from context menu');
                    } catch (err) {
                      notify(String(err));
                    }
                  }}
                />
              </label>
              <label className="flex items-center justify-between gap-2 p-2.5 rounded-xl cursor-pointer" style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}>
                <div>
                  <div className="font-medium">Default Explorer (Win+E)</div>
                  <div className="text-[10.5px] opacity-65">Safe per-user override with instant restore</div>
                </div>
                <input
                  type="checkbox"
                  checked={winIntegration.defaultExplorerEnabled}
                  onChange={async (e) => {
                    try {
                      const next = await setDefaultExplorerEnabled(e.target.checked);
                      setWinIntegration(next);
                      notify(next.defaultExplorerEnabled ? 'Navera set as default Explorer (reversible)' : 'Restored default Windows Explorer');
                    } catch (err) {
                      notify(String(err));
                    }
                  }}
                />
              </label>
                          <label className="flex items-center justify-between gap-2 p-2.5 rounded-xl cursor-pointer" style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}>
                <div>
                  <div className="font-medium">Floating Navera Bar</div>
                  <div className="text-[10.5px] opacity-65">Modular Liquid Glass top dock</div>
                </div>
                <input
                  type="checkbox"
                  checked={barVisible}
                  onChange={async () => {
                    const visible = await toggleBar();
                    setBarVisible(visible);
                    notify(visible ? 'Navera Bar enabled' : 'Navera Bar hidden');
                  }}
                />
              </label>
              <div className="p-2.5 rounded-xl space-y-2" style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}>
                <div className="flex items-center justify-between gap-2">
                  <div>
                    <div className="font-medium">Full Shell &amp; Services</div>
                    <div className="text-[10.5px] opacity-65">Winlogon Shell + WSearch optimization</div>
                  </div>
                  <input
                    type="checkbox"
                    checked={shellStatus.shellReplaced}
                    onChange={async (e) => {
                      try {
                        const next = e.target.checked
                          ? await enableShellReplacement(true, false)
                          : await restoreWindowsShell();
                        setShellStatus(next);
                        notify(next.statusNote);
                      } catch (err) {
                        notify(String(err));
                      }
                    }}
                  />
                </div>
                <div className="text-[10px] opacity-65 leading-snug">{shellStatus.statusNote}</div>
                <div className="flex gap-1.5 pt-1">
                  <button
                    onClick={async () => {
                      try {
                        const next = await restoreWindowsShell();
                        setShellStatus(next);
                        notify('Restored default Windows Shell & Explorer');
                      } catch (err) {
                        notify(String(err));
                      }
                    }}
                    className="flex-1 px-2 py-1 rounded-lg text-[10.5px] font-medium hover:bg-white/10"
                    style={{ border: '1px solid var(--border)' }}
                  >
                    Restore Shell
                  </button>
                  <button
                    onClick={async () => {
                      await trimMemory();
                      notify('Working set RAM trimmed');
                    }}
                    className="flex-1 px-2 py-1 rounded-lg text-[10.5px] font-medium hover:bg-white/10"
                    style={{ border: '1px solid var(--border)' }}
                  >
                    Trim RAM
                  </button>
                </div>
              </div>
            </div>
          </div>
        </div>
      )}

      {/* Ctrl+K Search Overlay */}
      {showSearch && (
        <div className="fixed inset-0 z-50 flex items-start justify-center pt-20 bg-black/50 backdrop-blur-sm" onClick={() => setShowSearch(false)}>
          <div className="glass-modal w-full max-w-xl overflow-hidden" onClick={(e) => e.stopPropagation()}>
            <div className="flex items-center gap-2.5 px-4 py-3" style={{ borderBottom: '1px solid var(--border)' }}>
              <Zap className="w-4 h-4" style={{ color: 'var(--accent)' }} />
              <input
                autoFocus
                value={searchQuery}
                onChange={(e) => setSearchQuery(e.target.value)}
                placeholder="Search NTFS files or calculate (e.g. 256 * 4)..."
                className="flex-1 bg-transparent outline-none text-sm"
              />
              {searchResp && <span className="font-mono text-[10px] opacity-70">{searchResp.elapsedMs.toFixed(1)} ms</span>}
            </div>
            <div className="max-h-72 overflow-y-auto p-2 space-y-1">
              {searchResp?.calcResult && (
                <div className="px-3 py-2 rounded-xl text-xs font-mono" style={{ background: 'var(--accent-soft)', color: 'var(--accent)' }}>
                  = {searchResp.calcResult}
                </div>
              )}
              {(searchResp?.matches ?? []).map((m) => (
                <div
                  key={m.path}
                  onClick={() => {
                    setShowSearch(false);
                    navigateTo(m.isDir ? m.path : m.parent);
                  }}
                  className="flex items-center justify-between px-3 py-2 rounded-xl text-xs cursor-pointer hover:bg-white/10"
                >
                  <span className="truncate font-medium">{m.name}</span>
                  <span className="font-mono text-[10px] opacity-60 truncate max-w-[220px]">{m.parent}</span>
                </div>
              ))}
            </div>
            <div className="flex items-center justify-between px-4 py-2 text-[10.5px]" style={{ borderTop: '1px solid var(--border)', color: 'var(--text-muted)' }}>
              <div className="flex items-center gap-2">
                <span className="px-1.5 py-0.5 rounded font-mono uppercase text-[9.5px]" style={{ background: 'var(--accent-soft)', color: 'var(--accent)' }}>
                  {indexStats?.source === 'ntfs-mft' ? 'NTFS MFT' : indexStats?.source ?? 'INDEX'}
                </span>
                <span className="font-mono">{(indexStats?.totalIndexed ?? searchResp?.totalIndexed ?? 0).toLocaleString()} items</span>
                <button
                  disabled={reindexing}
                  onClick={async () => {
                    setReindexing(true);
                    try {
                      const s = await indexAllDrives();
                      setIndexStats(s);
                      notify(`Indexed ${s.totalIndexed.toLocaleString()} items (${s.source})`);
                    } finally {
                      setReindexing(false);
                    }
                  }}
                  className="flex items-center gap-1 px-1.5 py-0.5 rounded hover:bg-white/10 disabled:opacity-40"
                >
                  <RefreshCw className={`w-3 h-3 ${reindexing ? 'animate-spin' : ''}`} />
                  <span>Re-index</span>
                </button>
              </div>
              <span className="font-mono text-[10px]">Global: Alt+Space · ext:rs</span>
            </div>
          </div>
        </div>
      )}

      {/* Pre-Update What's New Modal */}
      {updateInfo && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/55 backdrop-blur-sm p-4" onClick={() => setUpdateInfo(null)}>
          <div className="glass-modal w-full max-w-md p-5 space-y-3" onClick={(e) => e.stopPropagation()}>
            <div className="flex items-center justify-between">
              <h2 className="font-semibold text-sm">
                {updateInfo.updateAvailable ? `Update Available: v${updateInfo.latestVersion}` : 'Navera is Up to Date'}
              </h2>
              <button onClick={() => setUpdateInfo(null)}><X className="w-4 h-4" /></button>
            </div>
            <div className="text-xs opacity-75">Current version: v{updateInfo.currentVersion}</div>
            <pre className="p-3 rounded-xl text-[11px] font-mono max-h-48 overflow-auto whitespace-pre-wrap" style={{ background: 'var(--code-bg)', border: '1px solid var(--border)' }}>
              {updateInfo.changelog}
            </pre>
            <div className="flex justify-end gap-2">
              <button onClick={() => setUpdateInfo(null)} className="px-3 py-1.5 rounded-lg text-xs" style={{ background: 'var(--surface)' }}>Close</button>
              {updateInfo.updateAvailable && updateInfo.setupDownloadUrl && (
                <button
                  onClick={async () => {
                    try {
                      notify('Downloading Navera Setup...');
                      await downloadAndRunUpdate(updateInfo.setupDownloadUrl!);
                    } catch (err) {
                      notify(String(err));
                    }
                  }}
                  className="px-3 py-1.5 rounded-lg text-xs font-medium text-white"
                  style={{ background: 'var(--accent)' }}
                >
                  Download &amp; Install
                </button>
              )}
            </div>
          </div>
        </div>
      )}

      {toast && (
        <div className="fixed bottom-4 right-4 z-50 px-3.5 py-2 rounded-xl text-xs font-medium glass-modal">
          {toast}
        </div>
      )}
    </div>
  );
}
