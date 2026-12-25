mod convert; // conversion pipeline behind `convert_batch`
mod office; // Word <-> PDF engines
mod pdf; // low-level PDF writing and PDFium rendering
mod platform; // OS integration: clipboard, glass, keys, codecs, tray
mod state; // app state: grants, history, settings
mod summary; // AI summaries with the on-device model (Apple Intelligence)
mod translate; // PDF translation, its models downloaded in the Workshop
mod toast; // notification bubbles beside the circle
mod ui_size; // ring size: the circle and its labels drawn larger

use std::sync::Mutex;

use tauri::Manager;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use platform::{appearance, clipboard, glass, keys, store, tray};
use state::{grants, history, settings};

#[tauri::command]
fn quit_app(app: tauri::AppHandle) {
    app.exit(0);
}

/// Sizes the main window between the bare circle and a panel beside it (the Workshop,
/// the Photo Editor). The window always grows and shrinks from its top-left corner, where
/// the circle sits (main in base.css), so the circle never moves on screen. The page adds
/// the room a larger circle takes (ui_size.rs); the bare circle is `width` square, or its
/// size at launch. No larger than the screen's usable area. Returns the size it got.
#[tauri::command]
fn set_workshop_window(
    window: tauri::WebviewWindow,
    open: bool,
    width: Option<f64>,
    height: Option<f64>,
    min_width: Option<f64>,
    min_height: Option<f64>,
) -> (f64, f64) {
    // Where the window is now: put back after resizing, whichever corner the platform
    // would otherwise keep (AppKit's frames grow from the bottom-left)
    let top_left = window.outer_position().ok();
    let logical = |w: f64, h: f64| tauri::Size::Logical(tauri::LogicalSize::new(w, h));
    let size = if open {
        // What fits on this screen
        let (fit_w, fit_h) = ui_size::work_area(&window).map_or((f64::INFINITY, f64::INFINITY), |(_, _, w, h)| (w, h));
        // The page's minimum takes a smaller circle into account (720 at 100%)
        let min_w = min_width.unwrap_or(720.0).clamp(560.0, 1800.0).min(fit_w);
        let min_h = min_height.unwrap_or(480.0).clamp(480.0, 1200.0).min(fit_h);
        let w = width.unwrap_or(940.0).clamp(min_w, 1800f64.min(fit_w).max(min_w));
        let h = height.unwrap_or(620.0).clamp(min_h, 1200f64.min(fit_h).max(min_h));
        let _ = window.set_resizable(true);
        let _ = window.set_min_size(Some(logical(min_w, min_h)));
        let _ = window.set_max_size(None::<tauri::Size>);
        let _ = window.set_size(logical(w, h));
        (w, h)
    } else {
        let side = width.filter(|w| w.is_finite()).unwrap_or(320.0 * ui_size::scale(window.app_handle())).clamp(200.0, 800.0);
        let orb = logical(side, side);
        let _ = window.set_resizable(true);
        let _ = window.set_min_size(Some(orb));
        let _ = window.set_max_size(Some(orb));
        let _ = window.set_size(orb);
        let _ = window.set_resizable(false);
        (side, side)
    };
    if let Some(position) = top_left {
        let _ = window.set_position(position);
    }
    size
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state == ShortcutState::Pressed {
                        tray::toggle_window(app);
                    }
                })
                .build(),
        )
        .manage(grants::Grants::default())
        .manage(summary::Summaries::default())
        .manage(toast::Toasts::default())
        .manage(translate::models::Models::default())
        .manage(convert::edit::Session::default())
        // Record dropped files before the UI is told about the drop (see grants.rs).
        // Tauri runs these handlers synchronously right after emitting the event, so
        // the grant is always in place before the UI can call convert_batch.
        .on_window_event(|window, event| match event {
            // Files dragged over the window may be measured for the compress ring's
            // estimates before they are dropped (see grants.rs)
            tauri::WindowEvent::DragDrop(tauri::DragDropEvent::Enter { paths, .. }) => {
                window.state::<grants::Grants>().hover(paths.iter().cloned());
            }
            tauri::WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. }) => {
                window.state::<grants::Grants>().replace(paths.iter().cloned());
                convert::warm_up(paths);
            }
            // The system switched between light and dark: swap the app icon to match
            tauri::WindowEvent::ThemeChanged(theme) => appearance::apply(window.app_handle(), *theme),
            // The notification bubble stays by the circle
            tauri::WindowEvent::Moved(_) if window.label() == "main" => toast::follow(window.app_handle()),
            // "Keep on Top": Windows may have refused it while flipfile was not in front
            // (only there: elsewhere it would restack the window on every focus)
            #[cfg(windows)]
            tauri::WindowEvent::Focused(true) => tray::refresh_keep_on_top(window),
            _ => {}
        })
        .setup(|app| {
            let history_file = app.path().app_data_dir().ok().map(|d| d.join("history.json"));
            app.manage(Mutex::new(history::History::load(history_file)));
            let settings_file = app.path().app_data_dir().ok().map(|d| d.join("settings.json"));
            app.manage(Mutex::new(settings::Settings::load(settings_file)));
            // Ring size (Ring Look): the bare circle's window at that size before it shows
            if let Some(main) = app.get_webview_window("main") {
                set_workshop_window(main.clone(), false, None, None, None, None);
                let _ = main.center();
            }

            tray::setup(app.handle())?;
            // "Keep on Top" (tray menu): the circle stays above other windows while shown
            tray::apply_keep_on_top(app.handle());
            // "Show in Dock" (tray menu, macOS): off leaves flipfile in the menu bar only
            #[cfg(target_os = "macos")]
            tray::apply_dock_visibility(app.handle());
            appearance::init(app.handle());
            clipboard::clear_temp(app.handle());
            if let Ok(dir) = app.path().resource_dir() {
                pdf::render::set_library_dir(dir.join("pdfium"));
                platform::upscale::set_model_dir(dir.join("models"));
                translate::server::set_engine_dir(dir.join("llama"));
                #[cfg(not(target_os = "macos"))]
                platform::onnx::set_library_dir(dir.join("onnxruntime"));
            }

            // Another app may already own the shortcut; the tray still works without it.
            if let Err(e) = app.global_shortcut().register(tray::SHORTCUT) {
                eprintln!("Could not register {}: {e}", tray::SHORTCUT);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            convert::convert_batch,
            convert::process::cancel_conversion,
            convert::compress::estimate::compress_estimate,
            convert::edit::editor_open,
            convert::edit::editor_save,
            convert::pages::pages_open,
            convert::pages::pages_save,
            convert::edit::editor_close,
            clipboard::read_clipboard,
            keys::option_key_down,
            tray::settings_summary,
            store::store_install,
            quit_app,
            set_workshop_window,
            glass::set_glass,
            summary::summary_status,
            summary::summary_warm,
            summary::summarize,
            summary::summary_run,
            summary::summary_redo,
            summary::summary_ask,
            summary::summary_show,
            summary::summary_close,
            summary::summary_copy,
            summary::summary_save,
            summary::summary_settings,
            toast::toast_show,
            toast::toast_current,
            toast::toast_fit,
            toast::toast_close,
            ui_size::ui_size_get,
            ui_size::ui_size_set,
            translate::models::translate_models,
            translate::models::translate_download,
            translate::models::translate_stop,
            translate::models::translate_remove,
            translate::models::translate_choose
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|_app, _event| {
            // A summary still being written stops with the app
            if let tauri::RunEvent::Exit = _event {
                // No ffmpeg encode keeps running after flipfile is gone
                convert::process::kill_all();
                summary::shutdown(_app);
                platform::whisper::release();
            }
            // macOS: clicking the Dock icon brings back a window hidden via the tray or shortcut.
            // (Windows/Linux: a hidden window leaves the taskbar; the tray icon restores it.)
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = _event
                && let Some(w) = _app.get_webview_window("main") {
                    let _ = w.show();
                    let _ = w.set_focus();
                }
        });
}
