import React from 'react';
import { X } from 'lucide-react';
import type { UpdateInfo } from '../types';

interface UpdateModalProps {
  updateInfo: UpdateInfo;
  t: Record<string, string>;
  onClose: () => void;
  onDownloadInstall: () => void;
}

export function UpdateModal({ updateInfo, t, onClose, onDownloadInstall }: UpdateModalProps) {
  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/55 backdrop-blur-sm p-4" onClick={onClose}>
      <div className="glass-modal w-full max-w-md p-5 space-y-3" onClick={(e) => e.stopPropagation()}>
        <div className="flex items-center justify-between">
          <h2 className="font-semibold text-sm">
            {updateInfo.updateAvailable ? `${t.updateAvailable}: v${updateInfo.latestVersion}` : t.upToDate}
          </h2>
          <button onClick={onClose} className="p-1 rounded-lg nav-hover" aria-label="Close update dialog">
            <X className="w-4 h-4" />
          </button>
        </div>
        <div className="text-xs opacity-80">Current version: v{updateInfo.currentVersion}</div>
        <pre
          className="p-3 rounded-xl text-xs font-mono max-h-48 overflow-auto whitespace-pre-wrap"
          style={{ background: 'var(--code-bg)', border: '1px solid var(--border)' }}
        >
          {updateInfo.changelog}
        </pre>
        <div className="flex justify-end gap-2">
          <button onClick={onClose} className="px-3 py-1.5 rounded-lg text-xs nav-hover" style={{ background: 'var(--surface)' }}>
            {t.close}
          </button>
          {updateInfo.updateAvailable && updateInfo.setupDownloadUrl && (
            <button
              onClick={onDownloadInstall}
              className="px-3 py-1.5 rounded-lg text-xs font-medium text-white"
              style={{ background: 'var(--accent)' }}
            >
              {t.downloadInstall}
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
