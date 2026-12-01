#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::time::Duration;
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder, tray::{TrayIconBuilder, TrayIconEvent, MouseButton, MouseButtonState}, menu::{Menu, MenuItem}};

const SPOTIFY_URL: &str = "https://open.spotify.com/";
const EXTENSIONS_DIR: &str = "extensions";

// WebView2 registers extensions asynchronously (CoreWebView2Profile.AddBrowserExtension).
// Give it a moment before navigating so network rules are active for the first page load.
const EXTENSION_SETTLE_MS: u64 = 1500;

fn extensions_dir(app: &tauri::AppHandle) -> PathBuf {
    let bundled = app
        .path()
        .resource_dir()
        .map(|dir| dir.join(EXTENSIONS_DIR))
        .unwrap_or_default();

    if bundled.join("ubol").join("manifest.json").exists() {
        return bundled;
    }

    // `cargo run` / `tauri dev` uses the source tree instead of the installed resources.
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(EXTENSIONS_DIR)
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .setup(|app| {
            let extensions = extensions_dir(app.handle());
            println!("[spotify-adblock] extension path: {}", extensions.display());

            let quit_i = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&quit_i])?;
            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .show_menu_on_left_click(true)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| match event {
                    TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } => {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.unminimize();
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    _ => {}
                })
                .build(app)?;

            let drag_script = r#"
                (function() {
                    const bar = document.createElement('div');
                    bar.style.cssText = 'position:fixed;top:0;left:0;right:0;height:24px;z-index:2147483647;cursor:grab;background:rgba(0,0,0,0.01);';
                    bar.addEventListener('mousedown', (e) => {
                        if (e.button === 0 && window.__TAURI__) {
                            window.__TAURI__.window.WebviewWindow.getCurrent().startDragging();
                        }
                    });
                    document.body.appendChild(bar);
                })();
            "#;

            let window = WebviewWindowBuilder::new(
                app,
                "main",
                WebviewUrl::App("index.html".into()),
            )
            .title("Spotify")
            .inner_size(1280.0, 800.0)
            .min_inner_size(720.0, 520.0)
            .browser_extensions_enabled(true)
            .extensions_path(&extensions)
            .initialization_script(drag_script)
            // Spotify signs in through popups (Google/Facebook/Apple). Let WebView2 open
            // them with the same profile so the session cookie lands in this app.
            .on_new_window(|_url, _features| tauri::webview::NewWindowResponse::Allow)
            .decorations(false)
            .shadow(true)
            .theme(Some(tauri::Theme::Dark))
            .visible(false)
            .build()?;

            let navigate_to = window.clone();
            let _show_fallback = window.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(EXTENSION_SETTLE_MS));
                match SPOTIFY_URL.parse() {
                    Ok(url) => {
                        if let Err(error) = navigate_to.navigate(url) {
                            eprintln!("[spotify-adblock] navigate failed: {error}");
                        }
                    }
                    Err(error) => eprintln!("[spotify-adblock] bad url: {error}"),
                }
            });
            // Safety net: show the window even if the shell JS never signals ready.
            let show_handle = app.handle().clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(4000));
                if let Some(w) = show_handle.get_webview_window("main") {
                    let _ = w.show();
                    let _ = w.set_focus();
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
