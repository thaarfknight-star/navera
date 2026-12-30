const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const win = window.__TAURI__.window.getCurrentWindow();

const I18N = {
  en: {
    brandSub: "Fast. Native. Liquid Glass Shell.",
    badgeInstall: "FRESH INSTALL",
    badgeInstalled: "ALREADY INSTALLED",
    badgeUpdate: "UPDATE AVAILABLE",
    badgeUninstall: "UNINSTALL",
    badgeWorking: "IN PROGRESS",
    badgeDone: "COMPLETED",
    titleInstall: "Install Navera",
    descInstall: "Ultra-low-RAM Rust File Explorer & modular Windows shell with NTFS MFT search. Fully reversible.",
    titleInstalled: "Navera is already installed",
    descInstalled: (v) => `Version v${v} is already installed on this account. You can repair files, change shell mode, or uninstall Navera.`,
    titleUpdate: (from, to) => `Update Navera v${from} → v${to}`,
    descUpdate: "Verified sealed update package. Running Navera windows will be closed safely and relaunched when finished.",
    titleUninstall: "Uninstall Navera",
    descUninstall: "Remove Navera binaries, shortcuts, and automatically restore Windows Explorer & services from backup.",
    titleDone: "All Set!",
    descDoneInstall: "Navera has been installed and verified.",
    descDoneUninstall: "Navera has been cleanly removed and Windows Shell restored.",
    dir: "Install Folder",
    browse: "Browse",
    needed: (mb) => `Space needed: ${mb} MB`,
    free: (gb) => `Available: ${gb} GB`,
    modeTitle: "How should Navera integrate with Windows?",
    modeStandalone: "Standalone App",
    modeStandaloneDesc: "Install as a separate app alongside Windows File Explorer.",
    modeExplorer: "Replace File Explorer (Win+E)",
    modeExplorerDesc: "Open folders & Win+E in Navera via safe per-user HKCU override.",
    modeShell: "Full Shell Replacement + Services",
    modeShellDesc: "WinRust-style Winlogon Shell replacement & WSearch optimization with automatic backup & restore.",
    disableWSearch: "Pause Windows Search (WSearch) service to save RAM (restored on uninstall)",
    startMenu: "Start Menu shortcut",
    desktop: "Desktop shortcut",
    autostart: "Start with Windows",
    launch: "Open Navera when done",
    removeData: "Also remove my saved themes and local app data",
    restoreNote: "Windows Shell, File Explorer, and WSearch service will be restored automatically from backup.",
    btnInstall: "Install Now",
    btnUpdate: "Update Now",
    btnRepair: "Repair / Reconfigure",
    btnUninstall: "Uninstall",
    btnClose: "Close",
    btnCancel: "Cancel",
  },
  fa: {
    brandSub: "سریع، بومی، پوسته شیشه‌ای ویندوز",
    badgeInstall: "نصب جدید",
    badgeInstalled: "از قبل نصب است",
    badgeUpdate: "به‌روزرسانی آماده",
    badgeUninstall: "حذف برنامه",
    badgeWorking: "در حال اجرا",
    badgeDone: "انجام شد",
    titleInstall: "نصب Navera",
    descInstall: "فایل اکسپلورر و پوسته ماژولار ویندوز با Rust، مصرف رم بهینه و جستجوی مستقیم NTFS. کاملاً بازگشت‌پذیر.",
    titleInstalled: "Navera از قبل نصب است",
    descInstalled: (v) => `نسخه v${v} روی سیستم شما نصب است. می‌توانید فایل‌ها را تعمیر، حالت پوسته را تغییر یا برنامه را حذف کنید.`,
    titleUpdate: (from, to) => `به‌روزرسانی Navera از v${from} به v${to}`,
    descUpdate: "بسته آپدیت تأییدشده است. پنجره‌های باز Navera به‌شکل ایمن بسته، جایگزین و مجدداً اجرا می‌شوند.",
    titleUninstall: "حذف Navera",
    descUninstall: "حذف فایل‌های برنامه، میانبرها و بازگردانی خودکار فایل اکسپلورر و سرویس‌های ویندوز از بکاپ.",
    titleDone: "عملیات با موفقیت انجام شد!",
    descDoneInstall: "برنامه Navera با موفقیت نصب و صحت‌سنجی شد.",
    descDoneUninstall: "برنامه Navera حذف و پوسته پیش‌فرض ویندوز بازگردانی شد.",
    dir: "مسیر نصب",
    browse: "انتخاب پوشه",
    needed: (mb) => `فضای مورد نیاز: ${mb} مگابایت`,
    free: (gb) => `فضای خالی: ${gb} گیگابایت`,
    modeTitle: "نحوه نصب و ادغام Navera با ویندوز",
    modeStandalone: "برنامه مجزا (Standalone)",
    modeStandaloneDesc: "نصب به‌عنوان یک برنامه جداگانه در کنار فایل اکسپلورر ویندوز.",
    modeExplorer: "جایگزینی فایل اکسپلورر (Win+E)",
    modeExplorerDesc: "باز شدن پوشه‌ها و کلید Win+E در Navera با روش ایمن و بازگشت‌پذیر HKCU.",
    modeShell: "جایگزینی کامل Shell و سرویس‌ها (سبک WinRust)",
    modeShellDesc: "تنظیم به‌عنوان Shell کاربر در Winlogon و بهینه‌سازی سرویس WSearch با بکاپ و بازگردانی خودکار.",
    disableWSearch: "توقف سرویس Windows Search (WSearch) برای کاهش مصرف رم (هنگام حذف برمی‌گردد)",
    startMenu: "میانبر منوی استارت",
    desktop: "میانبر دسکتاپ",
    autostart: "اجرا همراه با ویندوز",
    launch: "اجرای Navera پس از اتمام",
    removeData: "حذف تم‌ها و تنظیمات ذخیره‌شده من",
    restoreNote: "پوسته ویندوز، فایل اکسپلورر پیش‌فرض و سرویس WSearch به‌صورت خودکار از بکاپ بازگردانی می‌شوند.",
    btnInstall: "شروع نصب",
    btnUpdate: "شروع به‌روزرسانی",
    btnRepair: "تعمیر / پیکربندی مجدد",
    btnUninstall: "حذف برنامه",
    btnClose: "بستن",
    btnCancel: "انصراف",
  },
};

let lang = (navigator.language || "").toLowerCase().startsWith("fa") ? "fa" : "en";
let ctx = null;
let phase = "ready";
let installMode = "standalone";

const $ = (id) => document.getElementById(id);

function setLang(l) {
  lang = l === "fa" ? "fa" : "en";
  document.documentElement.lang = lang;
  document.documentElement.dir = lang === "fa" ? "rtl" : "ltr";
  $("btnLang").textContent = lang === "fa" ? "English" : "فارسی";
  if (ctx) render();
}

function syncModeCards() {
  $("modeStandaloneCard").classList.toggle("active", installMode === "standalone");
  $("modeExplorerCard").classList.toggle("active", installMode === "replace_explorer");
  $("modeShellCard").classList.toggle("active", installMode === "full_shell");
  $("wsearchRow").classList.toggle("hidden", installMode !== "full_shell");
}

function setProgress(pct, step) {
  $("progFill").style.width = `${pct}%`;
  $("progPct").textContent = `${pct}%`;
  $("progStep").textContent = step;
  const offset = 565 - (565 * Math.min(100, Math.max(0, pct))) / 100;
  $("ringProgress").style.strokeDashoffset = String(offset);
}

function render() {
  const s = I18N[lang];
  $("brandSub").textContent = s.brandSub;
  $("footerVer").textContent = `v${ctx.bundled_version}`;
  $("footerArch").textContent = `${ctx.arch} • Per-User`;
  $("lblDir").textContent = s.dir;
  $("btnBrowse").textContent = s.browse;
  $("lblModeTitle").textContent = s.modeTitle;
  $("lblModeStandalone").textContent = s.modeStandalone;
  $("lblModeStandaloneDesc").textContent = s.modeStandaloneDesc;
  $("lblModeExplorer").textContent = s.modeExplorer;
  $("lblModeExplorerDesc").textContent = s.modeExplorerDesc;
  $("lblModeShell").textContent = s.modeShell;
  $("lblModeShellDesc").textContent = s.modeShellDesc;
  $("lblDisableWSearch").textContent = s.disableWSearch;
  $("lblStartMenu").textContent = s.startMenu;
  $("lblDesktop").textContent = s.desktop;
  $("lblAutostart").textContent = s.autostart;
  $("lblLaunch").textContent = s.launch;
  $("lblRemoveData").textContent = s.removeData;
  $("lblRestoreNote").textContent = s.restoreNote;
  $("lblNeeded").textContent = s.needed((ctx.required_bytes / (1024 * 1024)).toFixed(1));
  $("lblFree").textContent = s.free((ctx.free_bytes / (1024 * 1024 * 1024)).toFixed(1));

  $("installForm").classList.add("hidden");
  $("uninstallForm").classList.add("hidden");
  $("progressArea").classList.add("hidden");
  $("logoStage").classList.remove("done");

  const actions = $("actionsBar");
  actions.innerHTML = "";

  if (phase === "working") {
    $("logoStage").classList.remove("idle");
    $("statusBadge").textContent = s.badgeWorking;
    $("progressArea").classList.remove("hidden");
    return;
  }

  if (phase === "done") {
    $("logoStage").classList.remove("idle");
    $("logoStage").classList.add("done");
    $("statusBadge").textContent = s.badgeDone;
    $("mainTitle").textContent = s.titleDone;
    $("mainDesc").textContent = ctx.mode === "Uninstall" ? s.descDoneUninstall : s.descDoneInstall;
    actions.innerHTML = `<button class="btn btn-primary" id="actClose">${s.btnClose}</button>`;
    $("actClose").onclick = () => win.close();
    return;
  }

  if (ctx.mode === "Install") {
    $("statusBadge").textContent = s.badgeInstall;
    $("mainTitle").textContent = s.titleInstall;
    $("mainDesc").textContent = s.descInstall;
    $("installForm").classList.remove("hidden");
    actions.innerHTML = `
      <button class="btn btn-secondary" id="actCancel">${s.btnCancel}</button>
      <button class="btn btn-primary" id="actInstall">${s.btnInstall}</button>`;
    $("actCancel").onclick = () => win.close();
    $("actInstall").onclick = () => startInstall(false);
  } else if (ctx.mode === "Update") {
    $("statusBadge").textContent = s.badgeUpdate;
    $("mainTitle").textContent = s.titleUpdate(ctx.installed_version || "0.1.0", ctx.bundled_version);
    $("mainDesc").textContent = s.descUpdate;
    actions.innerHTML = `
      <button class="btn btn-secondary" id="actCancel">${s.btnCancel}</button>
      <button class="btn btn-primary" id="actUpdate">${s.btnUpdate}</button>`;
    $("actCancel").onclick = () => win.close();
    $("actUpdate").onclick = () => startInstall(true);
  } else if (ctx.mode === "Installed") {
    $("statusBadge").textContent = s.badgeInstalled;
    $("mainTitle").textContent = s.titleInstalled;
    $("mainDesc").textContent = s.descInstalled(ctx.installed_version || ctx.bundled_version);
    $("installForm").classList.remove("hidden");
    actions.innerHTML = `
      <button class="btn btn-danger" id="actGoUninstall">${s.btnUninstall}</button>
      <button class="btn btn-primary" id="actRepair">${s.btnRepair}</button>`;
    $("actGoUninstall").onclick = () => { ctx.mode = "Uninstall"; render(); };
    $("actRepair").onclick = () => startInstall(false);
  } else if (ctx.mode === "Uninstall") {
    $("statusBadge").textContent = s.badgeUninstall;
    $("mainTitle").textContent = s.titleUninstall;
    $("mainDesc").textContent = s.descUninstall;
    $("uninstallForm").classList.remove("hidden");
    actions.innerHTML = `
      <button class="btn btn-secondary" id="actCancel">${s.btnCancel}</button>
      <button class="btn btn-danger" id="actUninstall">${s.btnUninstall}</button>`;
    $("actCancel").onclick = () => win.close();
    $("actUninstall").onclick = startUninstall;
  }
  syncModeCards();
}

async function startInstall(isUpdate) {
  $("errorBox").classList.add("hidden");
  phase = "working";
  render();
  try {
    await invoke("start_install", {
      installDir: $("inputDir").value || ctx.install_dir,
      startMenuShortcut: $("chkStartMenu").checked,
      desktopShortcut: $("chkDesktop").checked,
      autostart: $("chkAutostart").checked,
      installMode,
      disableWsearch: installMode === "full_shell" && $("chkDisableWSearch").checked,
      launchAfter: isUpdate ? true : $("chkLaunch").checked,
    });
    phase = "done";
    render();
    if (isUpdate) setTimeout(() => win.close(), 1200);
  } catch (err) {
    phase = "ready";
    render();
    $("errorBox").textContent = String(err);
    $("errorBox").classList.remove("hidden");
  }
}

async function startUninstall() {
  $("errorBox").classList.add("hidden");
  phase = "working";
  render();
  try {
    await invoke("start_uninstall", {
      installDir: ctx.install_dir,
      removeUserData: $("chkRemoveData").checked,
    });
    phase = "done";
    render();
  } catch (err) {
    phase = "ready";
    render();
    $("errorBox").textContent = String(err);
    $("errorBox").classList.remove("hidden");
  }
}

async function boot() {
  $("btnMin").onclick = () => win.minimize();
  $("btnClose").onclick = () => win.close();
  $("btnLang").onclick = () => setLang(lang === "fa" ? "en" : "fa");

  document.querySelectorAll('input[name="installMode"]').forEach((radio) => {
    radio.addEventListener("change", (e) => {
      installMode = e.target.value;
      syncModeCards();
    });
  });

  $("btnBrowse").onclick = async () => {
    const picked = await invoke("pick_install_dir", { current: $("inputDir").value });
    if (picked) {
      $("inputDir").value = picked;
      ctx.install_dir = picked;
      ctx.free_bytes = await invoke("check_disk_space", { path: picked });
      render();
    }
  };

  await listen("setup://progress", (e) => {
    setProgress(e.payload.percent, e.payload.step);
  });

  ctx = await invoke("get_setup_context");
  $("inputDir").value = ctx.install_dir;
  $("chkDesktop").checked = ctx.default_desktop;
  $("chkAutostart").checked = ctx.default_autostart;
  setLang(lang);
}

boot();
