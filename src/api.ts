import type {
  DirListing,
  DriveInfo,
  FilePreview,
  IndexStats,
  NaveraConfig,
  SearchResponse,
  SpecialFolder,
  UpdateInfo,
  ShellReplacementStatus,
  WindowsIntegrationStatus,
} from './types';
import { CURRENT_VERSION } from './releaseNotes';

type UnlistenFn = () => void;

declare global {
  interface Window {
    __TAURI__?: {
      core?: {
        invoke: <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>;
      };
      event?: {
        listen: <T>(
          event: string,
          handler: (event: { payload: T }) => void
        ) => Promise<UnlistenFn>;
      };
    };
  }
}

export const DEFAULT_CONFIG: NaveraConfig = {
  theme: 'carbon',
  replaceExplorer: false,
  ntfsMftIndex: true,
  quietMinimized: true,
  carbon: { radius: 12, frost: 100, blur: 0, refraction: 0, bezel: 18 },
  light: { radius: 12, frost: 100, blur: 0, refraction: 0, bezel: 16 },
};

const isTauri = () => Boolean(window.__TAURI__?.core?.invoke);

async function tauriInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  return window.__TAURI__!.core!.invoke<T>(cmd, args);
}

const DEMO_SPECIAL_FOLDERS: SpecialFolder[] = [
  { id: 'desktop', label: 'Desktop', path: 'C:\\Users\\Demo\\Desktop' },
  { id: 'downloads', label: 'Downloads', path: 'C:\\Users\\Demo\\Downloads' },
  { id: 'documents', label: 'Documents', path: 'C:\\Users\\Demo\\Documents' },
  { id: 'pictures', label: 'Pictures', path: 'C:\\Users\\Demo\\Pictures' },
  { id: 'music', label: 'Music', path: 'C:\\Users\\Demo\\Music' },
  { id: 'videos', label: 'Videos', path: 'C:\\Users\\Demo\\Videos' },
];

const DEMO_DRIVES: DriveInfo[] = [
  { letter: 'C:', label: 'Local Disk (C:)', path: 'C:\\', totalBytes: 1_000_000_000_000, freeBytes: 312_000_000_000, usedPercent: 68 },
  { letter: 'D:', label: 'Projects (D:)', path: 'D:\\', totalBytes: 1_000_000_000_000, freeBytes: 580_000_000_000, usedPercent: 42 },
];

const DEMO_DIRS: Record<string, DirListing> = {
  'C:\\': {
    path: 'C:\\',
    parent: null,
    items: [
      { id: '1', name: 'crates', path: 'C:\\crates', isDir: true, ext: '', fileType: 'Folder', sizeBytes: 0, modifiedEpoch: 1767000000, isHidden: false },
      { id: '2', name: 'Cargo.toml', path: 'C:\\Cargo.toml', isDir: false, ext: 'toml', fileType: 'TOML Config', sizeBytes: 1420, modifiedEpoch: 1767001200, isHidden: false },
      { id: '3', name: 'main.rs', path: 'C:\\main.rs', isDir: false, ext: 'rs', fileType: 'Rust Source', sizeBytes: 9840, modifiedEpoch: 1767002400, isHidden: false },
      { id: '4', name: 'README.md', path: 'C:\\README.md', isDir: false, ext: 'md', fileType: 'Markdown', sizeBytes: 4320, modifiedEpoch: 1767003600, isHidden: false },
    ],
  },
  'D:\\': {
    path: 'D:\\',
    parent: null,
    items: [
      { id: 'd1', name: 'Navera', path: 'D:\\Navera', isDir: true, ext: '', fileType: 'Folder', sizeBytes: 0, modifiedEpoch: 1767000000, isHidden: false },
      { id: 'd2', name: 'Nodera', path: 'D:\\Nodera', isDir: true, ext: '', fileType: 'Folder', sizeBytes: 0, modifiedEpoch: 1767000000, isHidden: false },
    ],
  },
};

export async function getSpecialFolders(): Promise<SpecialFolder[]> {
  if (isTauri()) return tauriInvoke<SpecialFolder[]>('cmd_get_special_folders');
  return DEMO_SPECIAL_FOLDERS;
}

export async function listDrives(): Promise<DriveInfo[]> {
  if (isTauri()) return tauriInvoke<DriveInfo[]>('cmd_list_drives');
  return DEMO_DRIVES;
}

export async function listDir(path: string): Promise<DirListing> {
  if (isTauri()) return tauriInvoke<DirListing>('cmd_list_dir', { path });
  return DEMO_DIRS[path] ?? { ...DEMO_DIRS['C:\\'], path };
}

export async function readPreview(path: string): Promise<FilePreview> {
  if (isTauri()) return tauriInvoke<FilePreview>('cmd_read_preview', { path });
  return {
    path,
    previewKind: 'text',
    isText: true,
    content: `// Preview of ${path}\n// Run inside Tauri desktop shell for live NTFS file reads.`,
    mime: 'text/plain',
    truncated: false,
  };
}

export async function createFolder(parent: string, name: string): Promise<string> {
  if (isTauri()) return tauriInvoke<string>('cmd_create_folder', { parent, name });
  return `${parent}\\${name}`;
}

export async function renameItem(path: string, newName: string): Promise<string> {
  if (isTauri()) return tauriInvoke<string>('cmd_rename_item', { path, newName });
  return newName;
}

export async function copyItem(src: string, dstDir: string): Promise<string> {
  if (isTauri()) return tauriInvoke<string>('cmd_copy_item', { src, dstDir });
  return `${dstDir}\\copied`;
}

export async function moveItem(src: string, dstDir: string): Promise<string> {
  if (isTauri()) return tauriInvoke<string>('cmd_move_item', { src, dstDir });
  return `${dstDir}\\moved`;
}

export async function undoLast(force = false): Promise<string> {
  if (isTauri()) return tauriInvoke<string>('cmd_undo_last', { force });
  return 'Nothing to undo in browser demo mode';
}

export async function deleteToTrash(path: string): Promise<void> {
  if (isTauri()) return tauriInvoke<void>('cmd_delete_to_trash', { path });
}

export async function compressZip(src: string, destZip: string): Promise<string> {
  if (isTauri()) return tauriInvoke<string>('cmd_compress_zip', { src, destZip });
  return destZip;
}

export async function openNative(path: string): Promise<void> {
  if (isTauri()) return tauriInvoke<void>('cmd_open_native', { path });
}

export async function openTerminal(dirPath: string): Promise<void> {
  if (isTauri()) return tauriInvoke<void>('cmd_open_terminal', { dirPath });
}

export async function showProperties(path: string): Promise<void> {
  if (isTauri()) return tauriInvoke<void>('cmd_show_properties', { path });
}

export async function watchDir(path: string): Promise<void> {
  if (isTauri()) return tauriInvoke<void>('cmd_watch_dir', { path });
}

export async function onDirChanged(cb: (changedPath: string) => void): Promise<UnlistenFn> {
  if (window.__TAURI__?.event?.listen) {
    return window.__TAURI__.event.listen<string>('navera-dir-changed', (ev) => {
      cb(ev.payload);
    });
  }
  return () => {};
}

export async function onNavigate(cb: (path: string) => void): Promise<UnlistenFn> {
  if (window.__TAURI__?.event?.listen) {
    return window.__TAURI__.event.listen<string>('navera-navigate', (ev) => {
      cb(ev.payload);
    });
  }
  return () => {};
}

export async function onIndexReady(cb: (stats: IndexStats) => void): Promise<UnlistenFn> {
  if (window.__TAURI__?.event?.listen) {
    return window.__TAURI__.event.listen<IndexStats>('navera-index-ready', (ev) => {
      cb(ev.payload);
    });
  }
  return () => {};
}

export async function onLauncherShown(cb: () => void): Promise<UnlistenFn> {
  if (window.__TAURI__?.event?.listen) {
    return window.__TAURI__.event.listen<unknown>('navera-launcher-shown', () => {
      cb();
    });
  }
  return () => {};
}

export async function onThemeChanged(cb: (cfg: NaveraConfig) => void): Promise<UnlistenFn> {
  if (window.__TAURI__?.event?.listen) {
    return window.__TAURI__.event.listen<NaveraConfig>('navera-theme-changed', (ev) => {
      cb(ev.payload);
    });
  }
  return () => {};
}

export async function indexAllDrives(): Promise<IndexStats> {
  if (isTauri()) return tauriInvoke<IndexStats>('cmd_index_all_drives');
  return { totalIndexed: 4, source: 'walk-fallback', isComplete: true, statusNote: 'Demo index', volumes: ['C:', 'D:'], lastElapsedMs: 1.2 };
}

export async function getIndexStats(): Promise<IndexStats> {
  if (isTauri()) return tauriInvoke<IndexStats>('cmd_index_stats');
  return { totalIndexed: 4, source: 'walk-fallback', isComplete: true, statusNote: 'Demo index', volumes: ['C:', 'D:'], lastElapsedMs: 1.2 };
}

export async function toggleLauncher(): Promise<void> {
  if (isTauri()) return tauriInvoke<void>('cmd_toggle_launcher');
}

export async function hideLauncher(): Promise<void> {
  if (isTauri()) return tauriInvoke<void>('cmd_hide_launcher');
}

export async function openInExplorer(path: string): Promise<void> {
  if (isTauri()) return tauriInvoke<void>('cmd_open_in_explorer', { path });
}

export async function searchIndex(query: string): Promise<SearchResponse> {
  if (isTauri()) return tauriInvoke<SearchResponse>('cmd_search', { query });
  const all = DEMO_DIRS['C:\\'].items;
  const q = query.trim().toLowerCase();
  const matches = all
    .filter((i) => !q || i.name.toLowerCase().includes(q))
    .map((i) => ({ name: i.name, path: i.path, parent: 'C:\\', isDir: i.isDir, sizeBytes: i.sizeBytes }));
  return { query, elapsedMs: 0.4, totalIndexed: all.length, calcResult: null, matches };
}

export async function loadConfig(): Promise<NaveraConfig> {
  if (isTauri()) {
    const cfg = await tauriInvoke<NaveraConfig>('cmd_load_config');
    return {
      ...DEFAULT_CONFIG,
      ...cfg,
      theme: cfg.theme === 'light' ? 'light' : 'carbon',
      carbon: cfg.carbon ?? DEFAULT_CONFIG.carbon,
      light: cfg.light ?? DEFAULT_CONFIG.light,
    };
  }
  return DEFAULT_CONFIG;
}

export async function saveConfig(cfg: NaveraConfig): Promise<void> {
  if (isTauri()) return tauriInvoke<void>('cmd_save_config', { cfg });
}

export async function checkUpdates(): Promise<UpdateInfo> {
  if (isTauri()) return tauriInvoke<UpdateInfo>('cmd_check_updates');
  return {
    currentVersion: CURRENT_VERSION,
    latestVersion: CURRENT_VERSION,
    updateAvailable: false,
    releaseUrl: 'https://github.com/thaarfknight-star/navera/releases',
    setupDownloadUrl: null,
    checksumsUrl: null,
    signatureUrl: null,
    changelog: 'You are running the latest version of Navera.',
  };
}

export async function winMinimize(): Promise<void> {
  if (isTauri()) return tauriInvoke<void>('cmd_win_minimize');
}

export async function winToggleMaximize(): Promise<void> {
  if (isTauri()) return tauriInvoke<void>('cmd_win_toggle_maximize');
}

export async function winClose(): Promise<void> {
  if (isTauri()) return tauriInvoke<void>('cmd_win_close');
}

export async function winStartDragging(): Promise<void> {
  if (isTauri()) return tauriInvoke<void>('cmd_win_start_dragging');
}

export type ResizeDir = 'n' | 's' | 'e' | 'w' | 'ne' | 'nw' | 'se' | 'sw';

export async function winStartResize(direction: ResizeDir): Promise<void> {
  if (isTauri()) return tauriInvoke<void>('cmd_win_start_resize', { direction });
}

export async function getInitialPath(): Promise<string | null> {
  if (isTauri()) return tauriInvoke<string | null>('cmd_get_initial_path');
  return null;
}

export async function getWindowsIntegration(): Promise<WindowsIntegrationStatus> {
  if (isTauri()) return tauriInvoke<WindowsIntegrationStatus>('cmd_get_windows_integration');
  return { contextMenuEnabled: false, defaultExplorerEnabled: false, exePath: 'navera.exe' };
}

export async function setContextMenuEnabled(enabled: boolean): Promise<WindowsIntegrationStatus> {
  if (isTauri()) return tauriInvoke<WindowsIntegrationStatus>('cmd_set_context_menu', { enabled });
  return { contextMenuEnabled: enabled, defaultExplorerEnabled: false, exePath: 'navera.exe' };
}

export async function setDefaultExplorerEnabled(enabled: boolean): Promise<WindowsIntegrationStatus> {
  if (isTauri()) return tauriInvoke<WindowsIntegrationStatus>('cmd_set_default_explorer', { enabled });
  return { contextMenuEnabled: false, defaultExplorerEnabled: enabled, exePath: 'navera.exe' };
}

export async function toggleBar(): Promise<boolean> {
  if (isTauri()) return tauriInvoke<boolean>('cmd_toggle_bar');
  return false;
}

export async function hideBar(): Promise<void> {
  if (isTauri()) return tauriInvoke<void>('cmd_hide_bar');
}

export async function isBarOpen(): Promise<boolean> {
  if (isTauri()) return tauriInvoke<boolean>('cmd_is_bar_open');
  return false;
}

export async function focusMain(): Promise<void> {
  if (isTauri()) return tauriInvoke<void>('cmd_focus_main');
}

export async function getShellStatus(): Promise<ShellReplacementStatus> {
  if (isTauri()) return tauriInvoke<ShellReplacementStatus>('cmd_get_shell_status');
  return {
    shellReplaced: false,
    wsearchDisabled: false,
    autostartEnabled: false,
    explorerRunning: true,
    backupExists: false,
    statusNote: 'Standard Windows Explorer shell is active.',
  };
}

export async function restoreWindowsShell(): Promise<ShellReplacementStatus> {
  if (isTauri()) return tauriInvoke<ShellReplacementStatus>('cmd_restore_windows_shell');
  return {
    shellReplaced: false,
    wsearchDisabled: false,
    autostartEnabled: false,
    explorerRunning: true,
    backupExists: false,
    statusNote: 'Restored standard Windows Explorer shell.',
  };
}

export async function downloadAndRunUpdate(
  url: string,
  checksumsUrl: string | null = null,
  signatureUrl: string | null = null
): Promise<void> {
  if (isTauri()) {
    return tauriInvoke<void>('cmd_download_and_run_update', {
      url,
      checksumsUrl,
      signatureUrl,
    });
  }
  window.open(url, '_blank');
}

export async function getHotkeyStatus(): Promise<string> {
  if (isTauri()) return tauriInvoke<string>('cmd_get_hotkey_status');
  return 'Alt+Space';
}
