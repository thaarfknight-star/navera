#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Enforce minimal WebView2 RAM footprint: single renderer process, capped V8 heap, no Chromium background services
    if std::env::var_os("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS").is_none() {
        std::env::set_var(
            "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
            "--renderer-process-limit=1 --disable-background-networking --disable-default-apps --disable-extensions --disable-sync --disable-translate --disable-features=msSmartScreenProtection,Translate,OptimizationHints --js-flags=--max-old-space-size=64",
        );
    }
    navera_app_lib::run();
}
