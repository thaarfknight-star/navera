export type ThemeName = 'liquid' | 'carbon' | 'light';
export type ViewMode = 'list' | 'grid' | 'dual';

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
  liquid: SurfacePrefs;
  carbon: SurfacePrefs;
  light: SurfacePrefs;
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
  isText: boolean;
  content: string;
  truncated: boolean;
}

export interface SearchMatch {
  name: string;
  path: string;
  parent: string;
  isDir: boolean;
  sizeBytes: number;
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
  changelog: string;
}
