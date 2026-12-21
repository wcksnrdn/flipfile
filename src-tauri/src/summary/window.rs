// The summary panel: a second window beside the circle that runs the same web UI
// (src/main.tsx shows SummaryPanel in it). It is created on the first summary and only
// hidden afterwards, so it opens instantly and keeps the last summary.

use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub const LABEL: &str = "summary";
// Sizes are page pixels: the window takes them at the interface size (crate::ui_size)
const WIDTH: f64 = 420.0;
const HEIGHT: f64 = 640.0;
const MIN_WIDTH: f64 = 360.0;
const MIN_HEIGHT: f64 = 420.0;
/// Radius of the circle in the middle of the main window
const CORE_RADIUS: f64 = 60.0;
/// Space between the circle and the panel
const GAP: f64 = 22.0;
/// Space kept to the screen's edges
const MARGIN: f64 = 12.0;

/// Shows the panel beside the circle, creating it the first time. Returns whether it
/// was just created (its UI then picks up the waiting job by itself).
pub fn show(app: &AppHandle) -> tauri::Result<bool> {
    if let Some(panel) = app.get_webview_window(LABEL) {
        if !panel.is_visible().unwrap_or(false) {
            place(app, &panel);
        }
        panel.show()?;
        panel.set_focus()?;
        return Ok(false);
    }
    let k = crate::ui_size::scale(app);
    let panel = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("index.html".into()))
        .title("Summary")
        .inner_size(WIDTH * k, HEIGHT * k)
        .min_inner_size(MIN_WIDTH * k, MIN_HEIGHT * k)
        .decorations(false)
        .transparent(true)
        .shadow(true)
        .resizable(true)
        // Beside the circle, so as high up as the circle ("Keep on Top" in the tray menu)
        .always_on_top(crate::platform::tray::keep_on_top(app))
        .visible(false)
        .build()?;
    crate::ui_size::zoom(&panel);
    place(app, &panel);
    panel.show()?;
    panel.set_focus()?;
    Ok(true)
}

/// The interface size changed: the panel takes its default size at the new one
pub fn rescale(app: &AppHandle) {
    let Some(panel) = app.get_webview_window(LABEL) else { return };
    let k = crate::ui_size::scale(app);
    let _ = panel.set_min_size(Some(LogicalSize::new(MIN_WIDTH * k, MIN_HEIGHT * k)));
    let _ = panel.set_size(LogicalSize::new(WIDTH * k, HEIGHT * k));
    place(app, &panel);
}

pub fn hide(app: &AppHandle) {
    if let Some(panel) = app.get_webview_window(LABEL) {
        let _ = panel.hide();
    }
}

/// Next to the circle on the side with room for it (right first), vertically centered
/// on the circle and kept inside the screen's usable area.
fn place(app: &AppHandle, panel: &WebviewWindow) {
    let Some(main) = app.get_webview_window("main") else { return };
    let (Ok(position), Ok(size), Ok(scale)) = (main.outer_position(), main.outer_size(), main.scale_factor()) else {
        return;
    };
    let position = position.to_logical::<f64>(scale);
    let size = size.to_logical::<f64>(scale);
    let center = (position.x + size.width / 2.0, position.y + size.height / 2.0);
    let k = crate::ui_size::scale(app);
    let (core_radius, gap) = (CORE_RADIUS * k, GAP * k);

    let (mut width, mut height) = (WIDTH * k, HEIGHT * k);
    let area = main.current_monitor().ok().flatten().map(|monitor| {
        let area = monitor.work_area();
        let origin = area.position.to_logical::<f64>(scale);
        let extent = area.size.to_logical::<f64>(scale);
        (origin.x, origin.y, extent.width, extent.height)
    });
    if let Some((_, _, _, area_height)) = area
        && height > area_height - 2.0 * MARGIN
    {
        height = (area_height - 2.0 * MARGIN).max(MIN_HEIGHT * k);
        width = (WIDTH * k).min(height * 0.7).max(MIN_WIDTH * k);
        let _ = panel.set_size(LogicalSize::new(width, height));
    }

    let mut x = center.0 + core_radius + gap;
    let mut y = center.1 - height / 2.0;
    if let Some((left, top, area_width, area_height)) = area {
        if x + width > left + area_width - MARGIN {
            x = center.0 - core_radius - gap - width;
        }
        x = x.clamp(left + MARGIN, (left + area_width - width - MARGIN).max(left + MARGIN));
        y = y.clamp(top + MARGIN, (top + area_height - height - MARGIN).max(top + MARGIN));
    }
    let _ = panel.set_position(LogicalPosition::new(x, y));
}
