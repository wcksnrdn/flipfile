// Native glass behind the transparent webview (macOS only).
//
// CSS backdrop-filter can only blur what is inside the webview, never the desktop
// behind the window, so the real material is a native view placed underneath the
// webview and shaped as a circle that follows the UI (core while idle, full ring
// while dragging), as the rounded card of the summary panel, or as the Ring Workshop's
// card beside the circle (a second view in the main window). On Windows and Linux
// the native effects only cover the whole window rectangle, so those platforms keep
// the CSS-only glass.

#[cfg(target_os = "macos")]
mod imp {
    use std::cell::RefCell;
    use std::ffi::c_void;

    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject, Bool, Imp, Sel};
    use objc2::{msg_send, sel, MainThreadMarker};
    use objc2_app_kit::{
        NSGlassEffectView, NSGlassEffectViewStyle, NSView, NSVisualEffectBlendingMode, NSVisualEffectMaterial, NSVisualEffectState,
        NSVisualEffectView, NSWindow, NSWindowOrderingMode,
    };
    use objc2_foundation::{NSPoint, NSRect, NSSize};

    enum Glass {
        // Liquid Glass, macOS 26+
        Liquid(Retained<NSGlassEffectView>),
        // Classic blur for older macOS versions
        Vibrancy(Retained<NSVisualEffectView>),
    }

    impl Glass {
        fn view(&self) -> &NSView {
            match self {
                Glass::Liquid(v) => v,
                Glass::Vibrancy(v) => v,
            }
        }

        fn set_radius(&self, radius: f64) {
            match self {
                Glass::Liquid(v) => v.setCornerRadius(radius),
                Glass::Vibrancy(v) => unsafe {
                    let layer: Option<Retained<AnyObject>> = msg_send![&**v, layer];
                    if let Some(layer) = layer {
                        let _: () = msg_send![&*layer, setCornerRadius: radius];
                        let _: () = msg_send![&*layer, setMasksToBounds: true];
                    }
                },
            }
        }
    }

    thread_local! {
        // Only ever touched on the main thread, where AppKit lives. One per window and layer
        // (the circle, the Workshop beside it, the summary panel), by the address of its
        // NSWindow and whether it is the panel layer.
        static GLASS: RefCell<Vec<(usize, bool, Glass)>> = const { RefCell::new(Vec::new()) };
    }

    fn create(mtm: MainThreadMarker, frame: NSRect, clear: bool) -> Glass {
        if AnyClass::get(c"NSGlassEffectView").is_some() {
            let v = NSGlassEffectView::initWithFrame(mtm.alloc(), frame);
            // Clear bends the desktop with barely any frost; Regular frosts it for long text
            if clear {
                v.setStyle(NSGlassEffectViewStyle::Clear);
            }
            Glass::Liquid(v)
        } else {
            let v = NSVisualEffectView::initWithFrame(mtm.alloc(), frame);
            v.setMaterial(NSVisualEffectMaterial::HUDWindow);
            v.setBlendingMode(NSVisualEffectBlendingMode::BehindWindow);
            // Stay blurred while the window is inactive (it usually is during a file drag)
            v.setState(NSVisualEffectState::Active);
            v.setWantsLayer(true);
            Glass::Vibrancy(v)
        }
    }

    /// Liquid Glass dims when its window is not the active one, and the circle almost never
    /// is: files are dragged in from Finder or another app. Like `NSVisualEffectState::Active`
    /// for the classic blur, tell AppKit the window always looks active. Added to the window's
    /// own class (flipfile's borderless windows), never to NSWindow itself.
    fn keep_active_look(window: &NSWindow) {
        extern "C-unwind" fn yes(_: &AnyObject, _: Sel) -> Bool {
            Bool::YES
        }
        let cls = window.class();
        let Some(base) = AnyClass::get(c"NSWindow") else { return };
        if std::ptr::eq(cls, base) {
            return;
        }
        for sel in [sel!(_hasActiveAppearance), sel!(_hasActiveAppearanceIgnoringKeyFocus)] {
            // Private selectors: do nothing if this macOS doesn't have them
            let Some(method) = base.instance_method(sel) else { continue };
            unsafe {
                let imp: Imp = std::mem::transmute(yes as extern "C-unwind" fn(&AnyObject, Sel) -> Bool);
                let types = objc2::ffi::method_getTypeEncoding(method);
                // Fails harmlessly if the class already has its own
                objc2::ffi::class_addMethod(cls as *const AnyClass as *mut AnyClass, sel, imp, types);
            }
        }
    }

    /// Positions a glass view of `width` x `height` with rounded corners, centered at
    /// (cx, cy) in webview points, at `alpha`. An empty size hides it. `panel` picks the
    /// window's second view; `clear` picks Liquid Glass's style (the classic blur of older
    /// macOS versions always blurs). Must run on the main thread.
    #[allow(clippy::too_many_arguments)]
    pub fn set_shape(
        ns_window: *mut c_void,
        panel: bool,
        cx: f64,
        cy: f64,
        width: f64,
        height: f64,
        radius: f64,
        alpha: f64,
        clear: bool,
    ) {
        let Some(mtm) = MainThreadMarker::new() else { return };
        let window = unsafe { &*(ns_window as *const NSWindow) };
        let Some(content) = window.contentView() else { return };

        let bounds = content.bounds();
        // AppKit views use a bottom-left origin unless flipped; the webview uses top-left.
        let top = cy - height / 2.0;
        let y = if content.isFlipped() { top } else { bounds.size.height - top - height };
        let frame = NSRect::new(NSPoint::new(cx - width / 2.0, y), NSSize::new(width, height));

        GLASS.with_borrow_mut(|views| {
            let index = match views.iter().position(|(owner, layer, _)| *owner == ns_window as usize && *layer == panel) {
                Some(index) => index,
                None => {
                    let glass = create(mtm, frame, clear);
                    if matches!(glass, Glass::Liquid(_)) {
                        keep_active_look(window);
                    }
                    // Below the webview, so the HTML draws on top of the material
                    content.addSubview_positioned_relativeTo(glass.view(), NSWindowOrderingMode::Below, None);
                    views.push((ns_window as usize, panel, glass));
                    views.len() - 1
                }
            };
            let glass = &views[index].2;
            if let Glass::Liquid(v) = glass {
                let style = if clear { NSGlassEffectViewStyle::Clear } else { NSGlassEffectViewStyle::Regular };
                if v.style() != style {
                    v.setStyle(style);
                }
            }
            glass.view().setFrame(frame);
            glass.set_radius(radius);
            glass.view().setAlphaValue(alpha);
            glass.view().setHidden(width <= 0.0 || height <= 0.0);
        });
    }
}

/// Returns whether native glass is available, so the UI can lighten its CSS tint.
/// A circle of `diameter` (the main window), or a rounded rectangle when `width`,
/// `height` and `radius` are given (the summary panel). `panel` places the main window's
/// second view, behind the Workshop; `alpha` fades a view as its panel slides in and out.
/// The circle is clear glass unless `blurred` ("Behind the circle" in Ring Look), which
/// blurs what is behind it so busy windows, like a page of text, don't cross its labels.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn set_glass(
    window: tauri::WebviewWindow,
    cx: f64,
    cy: f64,
    diameter: f64,
    width: Option<f64>,
    height: Option<f64>,
    radius: Option<f64>,
    panel: Option<bool>,
    alpha: Option<f64>,
    blurred: Option<bool>,
) -> bool {
    // Panels (cards full of text) are always frosted, so what is behind them blurs instead
    // of crossing their text; the circle is too when `blurred`
    let panel = panel.unwrap_or(false);
    let clear = width.is_none() && height.is_none() && !blurred.unwrap_or(false);
    let alpha = alpha.filter(|a| a.is_finite()).unwrap_or(1.0).clamp(0.0, 1.0);
    let (width, height, radius) = (width.unwrap_or(diameter), height.unwrap_or(diameter), radius.unwrap_or(diameter / 2.0));
    // Values come from the UI: keep them sane before they reach AppKit.
    if ![cx, cy, width, height, radius].iter().all(|v| v.is_finite()) {
        return false;
    }
    let (cx, cy) = (cx.clamp(-4096.0, 4096.0), cy.clamp(-4096.0, 4096.0));
    let (width, height) = (width.clamp(0.0, 4096.0), height.clamp(0.0, 4096.0));
    let radius = radius.clamp(0.0, width.min(height) / 2.0);
    #[cfg(target_os = "macos")]
    {
        let Ok(ns_window) = window.ns_window() else { return false };
        let ns_window = ns_window as usize;
        window
            .run_on_main_thread(move || {
                imp::set_shape(ns_window as *mut _, panel, cx, cy, width, height, radius, alpha, clear)
            })
            .is_ok()
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (window, cx, cy, width, height, radius, panel, alpha, clear);
        false
    }
}
