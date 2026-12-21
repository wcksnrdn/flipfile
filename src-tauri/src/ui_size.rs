// Ring size ("Size" in the Ring Workshop's Ring Look): the circle and its labels drawn 80
// to 200% as large. The page scales the circle itself (CSS) and asks for the window it
// needs; kept here are the size, the bare circle's window at launch, and the circle's
// radius for what is placed around it (the notification bubble, the summary panel).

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

/// How many times its 100% size the circle is drawn
pub fn scale(app: &AppHandle) -> f64 {
    app.try_state::<Mutex<Settings>>().map_or(1.0, |s| f64::from(s.lock().unwrap().ui_size()) / 100.0)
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

/// Keeps the size (the page has already drawn the circle at it and sized its window)
#[tauri::command]
pub fn ui_size_set(app: AppHandle, size: u16) -> u16 {
    app.state::<Mutex<Settings>>().lock().unwrap().set_ui_size(size);
    ui_size_get(app)
}
