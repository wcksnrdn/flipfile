// Interface size ("Size" in the Ring Workshop's Ring Look): the circle, its labels and
// everything else in flipfile's windows drawn 80 to 200% as large. Each page is zoomed,
// so it keeps laying out in the same CSS pixels at every size. What is scaled here is
// what the OS sees: the windows' sizes and the spots measured from the circle (the
// glass disc, the notification bubble, the summary panel).

use std::sync::Mutex;

use tauri::{AppHandle, Manager, WebviewWindow};

use crate::state::settings::Settings;

/// Percent, in steps of STEP (the slider in Ring Look)
pub const MIN: u16 = 80;
pub const MAX: u16 = 200;
pub const STEP: u16 = 5;
pub const DEFAULT: u16 = 100;

pub fn valid(size: u16) -> bool {
    (MIN..=MAX).contains(&size) && size.is_multiple_of(STEP)
}

/// Page pixels to logical (window) pixels
pub fn scale(app: &AppHandle) -> f64 {
    app.try_state::<Mutex<Settings>>().map_or(1.0, |s| f64::from(s.lock().unwrap().ui_size()) / 100.0)
}

/// Zooms a window's page to the chosen size
pub fn zoom(window: &WebviewWindow) {
    let _ = window.set_zoom(scale(window.app_handle()));
}

/// The usable part of the window's screen (menu bar, Dock and taskbar left out) as
/// (left, top, width, height) in logical pixels
pub fn work_area(window: &WebviewWindow) -> Option<(f64, f64, f64, f64)> {
    let scale = window.scale_factor().ok()?;
    let monitor = window.current_monitor().ok().flatten()?;
    let area = monitor.work_area();
    let origin = area.position.to_logical::<f64>(scale);
    let extent = area.size.to_logical::<f64>(scale);
    Some((origin.x, origin.y, extent.width, extent.height))
}

#[tauri::command]
pub fn ui_size_get(app: AppHandle) -> u16 {
    app.state::<Mutex<Settings>>().lock().unwrap().ui_size()
}

/// Keeps the size and zooms every window to it. The circle's page then sizes its own
/// window, since it knows whether a panel is open beside the circle.
#[tauri::command]
pub fn ui_size_set(app: AppHandle, size: u16) -> u16 {
    app.state::<Mutex<Settings>>().lock().unwrap().set_ui_size(size);
    for window in app.webview_windows().values() {
        zoom(window);
    }
    crate::summary::window::rescale(&app);
    ui_size_get(app)
}
