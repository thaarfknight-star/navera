export type ThemeName = 'liquid' | 'carbon' | 'light';
export type ViewMode = 'list' | 'grid' | 'dual';
export type SortField = 'name' | 'fileType' | 'sizeBytes' | 'modifiedEpoch';
export type SortDir = 'asc' | 'desc';

export interface SurfacePrefs {
  radius: number;
  frost: number;
  blur: number;
  refraction: number;
  bezel: number;
}

export interface NaveraConfig {
  theme: ThemeName;
  replaceExplorer: boolean;
  ntfsMftIndex: boolean;
  quietMinimized: boolean;
  hotkey?: string;
  liquid: SurfacePrefs;
  carbon: SurfacePrefs;
  light: SurfacePrefs;
}

export interface SpecialFolder {
  id: string;
  label: string;
  path: string;
}

export interface DriveInfo {
  letter: string;
  label: string;
  path: string;
  totalBytes: number;
  freeBytes: number;
  usedPercent: number;
}

export interface FileEntry {
  id: string;
  name: string;
  path: string;
  isDir: boolean;
  ext: string;
  fileType: string;
  sizeBytes: number;
  modifiedEpoch: number;
  isHidden: boolean;
}

export interface DirListing {
  path: string;
  parent: string | null;
  items: FileEntry[];
}

export interface FilePreview {
  path: string;
  previewKind: 'text' | 'image' | 'binary' | 'dir' | string;
  isText: boolean;
  content: string;
  mime: string | null;
  truncated: boolean;
}

export interface SearchMatch {
  name: string;
  path: string;
  parent: string;
  isDir: boolean;
  sizeBytes: number;
}

export interface IndexStats {
  totalIndexed: number;
  source: 'ntfs-mft' | 'walk-fallback' | 'mixed' | 'empty' | string;
  isComplete?: boolean;
  statusNote?: string;
  volumes: string[];
  lastElapsedMs: number;
}

export interface SearchResponse {
  query: string;
  elapsedMs: number;
  totalIndexed: number;
  calcResult: string | null;
  matches: SearchMatch[];
}

export interface UpdateInfo {
  currentVersion: string;
  latestVersion: string;
  updateAvailable: boolean;
  releaseUrl: string;
  setupDownloadUrl: string | null;
  checksumsUrl: string | null;
  signatureUrl: string | null;
  changelog: string;
}

export interface ClipboardItem {
  path: string;
  name: string;
}

export interface ClipboardState {
  mode: 'copy' | 'cut';
  items: ClipboardItem[];
}

export interface WindowsIntegrationStatus {
  contextMenuEnabled: boolean;
  defaultExplorerEnabled: boolean;
  exePath: string;
}

export interface ShellReplacementStatus {
  shellReplaced: boolean;
  wsearchDisabled: boolean;
  autostartEnabled: boolean;
  explorerRunning: boolean;
  backupExists: boolean;
  statusNote: string;
}
