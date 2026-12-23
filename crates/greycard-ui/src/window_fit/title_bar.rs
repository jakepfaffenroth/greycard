//! The title bar on a Mac, in the top bar's color: AppKit's own, clear
//! and with no words, so the window's background shows through, and that
//! is given the theme's color for the top bar.

use objc2_app_kit::{NSColor, NSView, NSWindowTitleVisibility};
use slint::ComponentHandle;
use slint::winit_030::WinitWindowAccessor;
use slint::winit_030::winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::winit_030::winit::window::Theme as Appearance;

use crate::App;

/// Called before the first frame, and as the theme changes.
pub(crate) fn tint(app: &App) {
    let theme = app.global::<crate::Theme>();
    let base = theme.get_base().to_argb_f32();
    let [r, g, b] = [base.red, base.green, base.blue].map(f64::from);
    let color = NSColor::colorWithSRGBRed_green_blue_alpha(r, g, b, 1.0);
    app.window().with_winit_window(|w| {
        // The window's own buttons are drawn for a light or a dark bar.
        w.set_theme(Some(if theme.get_light() {
            Appearance::Light
        } else {
            Appearance::Dark
        }));
        let Ok(RawWindowHandle::AppKit(handle)) = w.window_handle().map(|h| h.as_raw()) else {
            return;
        };
        // SAFETY: winit's live NSView, borrowed for the closure, asked
        // on the main thread.
        let view: &NSView = unsafe { handle.ns_view.cast().as_ref() };
        if let Some(window) = view.window() {
            window.setTitlebarAppearsTransparent(true);
            window.setTitleVisibility(NSWindowTitleVisibility::Hidden);
            window.setBackgroundColor(Some(&color));
        }
    });
}
