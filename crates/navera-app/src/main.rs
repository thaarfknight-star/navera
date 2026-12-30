#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Safe low-RAM WebView2 flags (never force single-process or tight V8 cap, which can deadlock WebView2)
    if std::env::var_os("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS").is_none() {
        std::env::set_var(
            "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
            "--disable-background-networking --disable-default-apps --disable-extensions --disable-sync --disable-translate",
        );
    }
    navera_app_lib::run();
}
