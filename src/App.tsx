import React, { useEffect, useMemo, useState } from 'react';
import {
  Archive,
  ArrowLeft,
  ArrowRight,
  ArrowUp,
  Columns2,
  Copy,
  FileCode2,
  FileText,
  Folder,
  FolderPlus,
  HardDrive,
  LayoutGrid,
  List,
  PanelRight,
  Plus,
  RefreshCw,
  RotateCcw,
  Search,
  SlidersHorizontal,
  Trash2,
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
  listDir,
  listDrives,
  loadConfig,
  openNative,
  readPreview,
  saveConfig,
  searchIndex,
} from './api';
import { CURRENT_VERSION } from './releaseNotes';
import type {
  DirListing,
  DriveInfo,
  FileEntry,
  FilePreview,
  NaveraConfig,
  SearchResponse,
  SurfacePrefs,
  ThemeName,
  UpdateInfo,
  ViewMode,
} from './types';

interface TabItem {
  id: string;
  path: string;
  history: string[];
  histIdx: number;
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

export default function App() {
  const [config, setConfig] = useState<NaveraConfig>(DEFAULT_CONFIG);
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
  const [showInspector, setShowInspector] = useState(true);
  const [showSettings, setShowSettings] = useState(false);
  const [showSearch, setShowSearch] = useState(false);
  const [filterText, setFilterText] = useState('');
  const [searchQuery, setSearchQuery] = useState('');
  const [searchResp, setSearchResp] = useState<SearchResponse | null>(null);
  const [updateInfo, setUpdateInfo] = useState<UpdateInfo | null>(null);
  const [toast, setToast] = useState<string | null>(null);

  const activeTab = useMemo(
    () => tabs.find((t) => t.id === activeTabId) ?? tabs[0],
    [tabs, activeTabId]
  );

  const notify = (msg: string) => {
    setToast(msg);
    window.setTimeout(() => setToast(null), 2400);
  };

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

    const backdrop =
      p.refraction > 0
        ? `blur(${p.blur}px) url(#lg-filter) blur(0px) saturate(1.5) brightness(1.1)`
        : `blur(${p.blur}px) saturate(1.4) brightness(1.04)`;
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

  useEffect(() => {
    loadConfig().then(setConfig).catch(() => {});
    listDrives().then((d) => {
      setDrives(d);
      if (d.length > 0) {
        const first = d[0].path;
        setTabs([{ id: 't1', path: first, history: [first], histIdx: 0 }]);
        if (d.length > 1) setSecondaryPath(d[1].path);
      }
    });
  }, []);

  useEffect(() => {
    if (!activeTab) return;
    listDir(activeTab.path)
      .then((res) => {
        setListing(res);
        setSelected(res.items[0] ?? null);
      })
      .catch((err) => notify(String(err)));
  }, [activeTab?.path]);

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

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        setShowSearch(true);
      } else if (e.key === 'Escape') {
        setShowSearch(false);
        setShowSettings(false);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);

  useEffect(() => {
    if (!showSearch) return;
    searchIndex(searchQuery).then(setSearchResp).catch(() => {});
  }, [showSearch, searchQuery]);

  const navigateTo = (path: string) => {
    setTabs((prev) =>
      prev.map((t) =>
        t.id === activeTab.id
          ? { ...t, path, history: [...t.history.slice(0, t.histIdx + 1), path], histIdx: t.histIdx + 1 }
          : t
      )
    );
  };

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

  const visibleItems = useMemo(() => {
    const items = listing?.items ?? [];
    if (!filterText.trim()) return items;
    const q = filterText.toLowerCase();
    return items.filter((i) => i.name.toLowerCase().includes(q));
  }, [listing, filterText]);

  const activePrefs = config[config.theme];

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
            >
              <Zap className="w-3.5 h-3.5" style={{ color: 'var(--accent)' }} />
              <span>NTFS Search</span>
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
            >
              <ArrowRight className="w-4 h-4" />
            </button>
            <button
              disabled={!listing?.parent}
              onClick={() => listing?.parent && navigateTo(listing.parent)}
              className="p-1.5 rounded-lg hover:bg-white/10 disabled:opacity-30"
            >
              <ArrowUp className="w-4 h-4" />
            </button>
            <div className="flex-1 min-w-0 px-3 py-1 rounded-lg text-xs font-mono truncate" style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}>
              {activeTab.path}
            </div>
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
            <button
              onClick={async () => {
                const name = `New Folder ${Date.now().toString().slice(-3)}`;
                await createFolder(activeTab.path, name);
                listDir(activeTab.path).then(setListing);
                notify(`Created ${name}`);
              }}
              className="flex items-center gap-1 px-2.5 py-1 rounded-lg text-xs font-medium text-white"
              style={{ background: 'var(--accent)' }}
            >
              <FolderPlus className="w-3.5 h-3.5" />
              <span>New</span>
            </button>
            <div className="flex items-center p-0.5 rounded-lg" style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}>
              <button onClick={() => setViewMode('list')} className="p-1 rounded" style={{ color: viewMode === 'list' ? 'var(--accent)' : undefined }}><List className="w-3.5 h-3.5" /></button>
              <button onClick={() => setViewMode('grid')} className="p-1 rounded" style={{ color: viewMode === 'grid' ? 'var(--accent)' : undefined }}><LayoutGrid className="w-3.5 h-3.5" /></button>
              <button onClick={() => setViewMode('dual')} className="p-1 rounded" style={{ color: viewMode === 'dual' ? 'var(--accent)' : undefined }}><Columns2 className="w-3.5 h-3.5" /></button>
            </div>
            <button
              onClick={() => setShowInspector((v) => !v)}
              className="p-1.5 rounded-lg"
              style={{ background: 'var(--surface)', border: '1px solid var(--border)', color: showInspector ? 'var(--accent)' : undefined }}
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
              <div>
                <div className="text-[10px] font-semibold uppercase tracking-wider px-2 pb-1.5" style={{ color: 'var(--text-muted)' }}>Drives · NTFS</div>
                <div className="space-y-1.5">
                  {drives.map((d) => (
                    <button
                      key={d.path}
                      onClick={() => navigateTo(d.path)}
                      className="w-full p-2 rounded-lg text-left text-xs space-y-1 hover:bg-white/10"
                    >
                      <div className="flex items-center justify-between">
                        <span className="flex items-center gap-1.5 font-medium"><HardDrive className="w-3.5 h-3.5" style={{ color: 'var(--accent)' }} />{d.label}</span>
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
            <div className="flex-1 overflow-y-auto p-2.5">
              {viewMode === 'grid' ? (
                <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-4 gap-2">
                  {visibleItems.map((item) => (
                    <div
                      key={item.id}
                      onClick={() => setSelected(item)}
                      onDoubleClick={() => (item.isDir ? navigateTo(item.path) : openNative(item.path))}
                      className="p-3 rounded-xl cursor-pointer flex flex-col items-center text-center gap-2 hover:bg-white/10"
                      style={{ background: selected?.id === item.id ? 'var(--surface-active)' : 'transparent' }}
                    >
                      {item.isDir ? <Folder className="w-7 h-7" style={{ color: 'var(--accent)' }} /> : <FileCode2 className="w-7 h-7" style={{ color: 'var(--accent-2)' }} />}
                      <div className="text-xs font-medium truncate w-full">{item.name}</div>
                    </div>
                  ))}
                </div>
              ) : (
                <div className="space-y-0.5">
                  {visibleItems.map((item) => (
                    <div
                      key={item.id}
                      onClick={() => setSelected(item)}
                      onDoubleClick={() => (item.isDir ? navigateTo(item.path) : openNative(item.path))}
                      className="grid grid-cols-12 gap-2 items-center px-3 py-1.5 rounded-lg text-xs cursor-pointer hover:bg-white/10"
                      style={{ background: selected?.id === item.id ? 'var(--surface-active)' : 'transparent' }}
                    >
                      <div className="col-span-7 flex items-center gap-2 min-w-0">
                        {item.isDir ? <Folder className="w-4 h-4 shrink-0" style={{ color: 'var(--accent)' }} /> : <FileText className="w-4 h-4 shrink-0" style={{ color: 'var(--accent-2)' }} />}
                        <span className="truncate font-medium">{item.name}</span>
                      </div>
                      <div className="col-span-3 truncate text-[11px]" style={{ color: 'var(--text-secondary)' }}>{item.fileType}</div>
                      <div className="col-span-2 text-right font-mono text-[11px]" style={{ color: 'var(--text-muted)' }}>{formatBytes(item.sizeBytes)}</div>
                    </div>
                  ))}
                </div>
              )}
            </div>

            {/* Dual-Pane Secondary Pane */}
            {viewMode === 'dual' && (
              <div className="flex-1 flex flex-col min-w-0 overflow-hidden" style={{ borderLeft: '1px solid var(--border)' }}>
                <div className="flex items-center justify-between px-3 py-1.5 text-xs font-mono" style={{ borderBottom: '1px solid var(--border)' }}>
                  <span className="truncate">{secondaryPath}</span>
                  <button
                    onClick={async () => {
                      if (!selected) return;
                      await copyItem(selected.path, secondaryPath);
                      listDir(secondaryPath).then(setSecondaryListing);
                      notify(`Copied ${selected.name}`);
                    }}
                    className="px-2 py-0.5 rounded text-[11px] font-sans"
                    style={{ background: 'var(--accent-soft)', color: 'var(--accent)' }}
                  >
                    Copy →
                  </button>
                </div>
                <div className="flex-1 overflow-y-auto p-2 space-y-0.5">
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
                  <pre className="flex-1 p-2.5 rounded-xl text-[10.5px] font-mono overflow-auto whitespace-pre-wrap" style={{ background: 'var(--code-bg)', border: '1px solid var(--border)', color: 'var(--text-secondary)' }}>
                    {preview?.content ?? 'Loading preview...'}
                  </pre>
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
                        await compressZip(selected.path, `${selected.path}.zip`);
                        notify('ZIP created');
                      }}
                      className="flex items-center justify-center gap-1 py-1.5 rounded-lg text-[11px]"
                      style={{ background: 'var(--accent-soft)', color: 'var(--accent)' }}
                    >
                      <Archive className="w-3 h-3" /> ZIP
                    </button>
                    <button
                      onClick={async () => {
                        await deleteToTrash(selected.path);
                        listDir(activeTab.path).then(setListing);
                        notify('Moved to Recycle Bin');
                      }}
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
                <a href={updateInfo.setupDownloadUrl} target="_blank" rel="noreferrer" className="px-3 py-1.5 rounded-lg text-xs font-medium text-white" style={{ background: 'var(--accent)' }}>
                  Download &amp; Install
                </a>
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
