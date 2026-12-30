export type Lang = 'en' | 'fa';

export const UI_STRINGS: Record<Lang, Record<string, string>> = {
  en: {
    ntfsSearch: 'NTFS Search',
    filterPlaceholder: 'Filter...',
    paste: 'Paste',
    newFolder: 'New',
    quickAccess: 'Quick Access',
    drives: 'Drives · NTFS',
    name: 'Name',
    type: 'Type',
    modified: 'Modified',
    size: 'Size',
    selectToInspect: 'Select a file to inspect',
    selectedCount: 'selected',
    open: 'Open',
    rename: 'Rename',
    cut: 'Cut',
    copy: 'Copy',
    openInTerminal: 'Open in Terminal',
    compressZip: 'Compress to ZIP',
    properties: 'Properties',
    moveToTrash: 'Move to Recycle Bin',
    settings: 'Settings',
    reset: 'Reset',
    windowsIntegration: 'Windows Integration (Reversible HKCU)',
    contextMenu: 'Context Menu',
    contextMenuDesc: 'Add "Open in Navera" to folders & drives',
    defaultExplorer: 'Default Explorer (Win+E)',
    defaultExplorerDesc: 'Safe per-user override with instant restore',
    floatingBar: 'Floating Navera Bar',
    floatingBarDesc: 'Modular Liquid Glass top dock',
    reindex: 'Re-index',
    close: 'Close',
    downloadInstall: 'Download & Install',
    searchPlaceholder: 'Search NTFS files or calculate (e.g. 256 * 4)...',
    upToDate: 'Navera is Up to Date',
    updateAvailable: 'Update Available',
  },
  fa: {
    ntfsSearch: 'جستجوی NTFS',
    filterPlaceholder: 'فیلتر...',
    paste: 'جای‌گذاری',
    newFolder: 'پوشه جدید',
    quickAccess: 'دسترسی سریع',
    drives: 'درایوها · NTFS',
    name: 'نام',
    type: 'نوع',
    modified: 'تاریخ تغییر',
    size: 'اندازه',
    selectToInspect: 'فایلی را برای پیش‌نمایش انتخاب کنید',
    selectedCount: 'انتخاب‌شده',
    open: 'باز کردن',
    rename: 'تغییر نام',
    cut: 'برش',
    copy: 'کپی',
    openInTerminal: 'باز کردن در ترمینال',
    compressZip: 'فشرده‌سازی ZIP',
    properties: 'ویژگی‌ها',
    moveToTrash: 'انتقال به سطل بازیافت',
    settings: 'تنظیمات',
    reset: 'بازنشانی',
    windowsIntegration: 'یکپارچه‌سازی ویندوز (قابل بازگشت HKCU)',
    contextMenu: 'منوی راست‌کلیک',
    contextMenuDesc: 'افزودن «Open in Navera» به پوشه‌ها و درایوها',
    defaultExplorer: 'مرورگر فایل پیش‌فرض (Win+E)',
    defaultExplorerDesc: 'جایگزینی ایمن سطح کاربر با بازگشت فوری',
    floatingBar: 'نوار شناور Navera',
    floatingBarDesc: 'نوار ابزار شیشه‌ای بالای صفحه',
    reindex: 'ایندکس مجدد',
    close: 'بستن',
    downloadInstall: 'دانلود و نصب',
    searchPlaceholder: 'جستجوی فایل‌های NTFS یا محاسبه (مثلاً 256 * 4)...',
    upToDate: 'Navera به‌روز است',
    updateAvailable: 'نسخه جدید موجود است',
  },
};

export function formatBytes(bytes: number): string {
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

export function formatDate(epochSec: number): string {
  if (!epochSec) return '—';
  const d = new Date(epochSec * 1000);
  if (Number.isNaN(d.getTime())) return '—';
  return d.toLocaleDateString(undefined, { month: 'short', day: '2-digit', year: 'numeric' });
}
