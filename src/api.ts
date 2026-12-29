import type {
  DirListing,
  DriveInfo,
  FilePreview,
  NaveraConfig,
  SearchResponse,
  UpdateInfo,
} from './types';
import { CURRENT_VERSION } from './releaseNotes';

declare global {
  interface Window {
    __TAURI__?: {
      core?: {
        invoke: <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>;
      };
    };
  }
}

export const DEFAULT_CONFIG: NaveraConfig = {
  theme: 'liquid',
  replaceExplorer: false,
  ntfsMftIndex: true,
  quietMinimized: true,
  liquid: { radius: 28, frost: 0, blur: 0, refraction: 14, bezel: 50 },
  carbon: { radius: 18, frost: 86, blur: 20, refraction: 0, bezel: 25 },
  light: { radius: 18, frost: 88, blur: 20, refraction: 0, bezel: 22 },
};

const isTauri = () => Boolean(window.__TAURI__?.core?.invoke);

async function tauriInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  return window.__TAURI__!.core!.invoke<T>(cmd, args);
}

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
      { id: '2', name: 'Cargo.toml', path: 'C:\\Cargo.toml', isDir: false, ext: 'toml', fileType: 'TOML Config', sizeBytes: 1420, modifiedEpoch: 1767000000, isHidden: false },
      { id: '3', name: 'main.rs', path: 'C:\\main.rs', isDir: false, ext: 'rs', fileType: 'Rust Source', sizeBytes: 9840, modifiedEpoch: 1767000000, isHidden: false },
      { id: '4', name: 'README.md', path: 'C:\\README.md', isDir: false, ext: 'md', fileType: 'Markdown', sizeBytes: 4320, modifiedEpoch: 1767000000, isHidden: false },
    ],
  },
  'D:\\': {
    path: 'D:\\',
    parent: null,
    items: [
      { id: 'd1', name: 'Navera', path: 'C:\\', isDir: true, ext: '', fileType: 'Folder', sizeBytes: 0, modifiedEpoch: 1767000000, isHidden: false },
      { id: 'd2', name: 'Nodera', path: 'C:\\', isDir: true, ext: '', fileType: 'Folder', sizeBytes: 0, modifiedEpoch: 1767000000, isHidden: false },
    ],
  },
};

export async function listDrives(): Promise<DriveInfo[]> {
  if (isTauri()) return tauriInvoke<DriveInfo[]>('cmd_list_drives');
  return DEMO_DRIVES;
}

export async function listDir(path: string): Promise<DirListing> {
  if (isTauri()) return tauriInvoke<DirListing>('cmd_list_dir', { path });
  return DEMO_DIRS[path] ?? DEMO_DIRS['C:\\'];
}

export async function readPreview(path: string): Promise<FilePreview> {
  if (isTauri()) return tauriInvoke<FilePreview>('cmd_read_preview', { path });
  return {
    path,
    isText: true,
    content: `// Preview of ${path}\n// Run inside Tauri desktop shell for live NTFS file reads.`,
    truncated: false,
  };
}

export async function createFolder(parent: string, name: string): Promise<string> {
  if (isTauri()) return tauriInvoke<string>('cmd_create_folder', { parent, name });
  return `${parent}\\${name}`;
}

export async function copyItem(src: string, dstDir: string): Promise<string> {
  if (isTauri()) return tauriInvoke<string>('cmd_copy_item', { src, dstDir });
  return `${dstDir}\\copied`;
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
  if (isTauri()) return tauriInvoke<NaveraConfig>('cmd_load_config');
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
    changelog: 'You are running the latest version of Navera.',
  };
}
