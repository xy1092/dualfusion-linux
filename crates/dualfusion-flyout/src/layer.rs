use dualfusion_desktop::prefs::FlyoutAnchor;
use gtk4::ApplicationWindow;
use gtk4::gdk;
use gtk4::prelude::*;

#[cfg_attr(not(all(target_os = "linux", has_gtk4_layer_shell)), allow(dead_code))]
#[derive(Clone, Copy, Debug)]
struct LayerPlacement {
    left: bool,
    right: bool,
    top: bool,
    bottom: bool,
    margin_left: i32,
    margin_right: i32,
    margin_top: i32,
    margin_bottom: i32,
}

fn primary_monitor_logical_size() -> (f64, f64, f64) {
    if let Some(display) = gdk::Display::default() {
        let monitors = display.monitors();
        if let Some(obj) = monitors.item(0)
            && let Ok(mon) = obj.downcast::<gdk::Monitor>()
        {
            let geom = mon.geometry();
            let scale = mon.scale_factor().max(1) as f64;
            return (geom.width() as f64, geom.height() as f64, scale);
        }
    }
    (1920.0, 1080.0, 1.0)
}

fn placement_for_anchor(anchor: FlyoutAnchor) -> LayerPlacement {
    const M: i32 = 10;
    let effective = match anchor {
        FlyoutAnchor::Auto => FlyoutAnchor::BottomRight,
        other => other,
    };
    match effective {
        FlyoutAnchor::BottomRight | FlyoutAnchor::Auto => LayerPlacement {
            left: false,
            right: true,
            top: false,
            bottom: true,
            margin_left: 0,
            margin_right: M,
            margin_top: 0,
            margin_bottom: M,
        },
        FlyoutAnchor::TopRight => LayerPlacement {
            left: false,
            right: true,
            top: true,
            bottom: false,
            margin_left: 0,
            margin_right: M,
            margin_top: M,
            margin_bottom: 0,
        },
        FlyoutAnchor::BottomLeft => LayerPlacement {
            left: true,
            right: false,
            top: false,
            bottom: true,
            margin_left: M,
            margin_right: 0,
            margin_top: 0,
            margin_bottom: M,
        },
        FlyoutAnchor::TopLeft => LayerPlacement {
            left: true,
            right: false,
            top: true,
            bottom: false,
            margin_left: M,
            margin_right: 0,
            margin_top: M,
            margin_bottom: 0,
        },
        FlyoutAnchor::BottomCenter => LayerPlacement {
            left: false,
            right: false,
            top: false,
            bottom: true,
            margin_left: 0,
            margin_right: 0,
            margin_top: 0,
            margin_bottom: M,
        },
        FlyoutAnchor::TopCenter => LayerPlacement {
            left: false,
            right: false,
            top: true,
            bottom: false,
            margin_left: 0,
            margin_right: 0,
            margin_top: M,
            margin_bottom: 0,
        },
        FlyoutAnchor::Center => LayerPlacement {
            left: false,
            right: false,
            top: false,
            bottom: false,
            margin_left: 0,
            margin_right: 0,
            margin_top: 0,
            margin_bottom: 0,
        },
    }
}

fn placement_for_tray_point(raw_x: i32, raw_y: i32, width: f64, height: f64) -> LayerPlacement {
    let (mon_w, mon_h, scale) = primary_monitor_logical_size();
    let (lx, ly) = if (raw_x as f64) > mon_w + 4.0 || (raw_y as f64) > mon_h + 4.0 {
        (raw_x as f64 / scale, raw_y as f64 / scale)
    } else {
        (raw_x as f64, raw_y as f64)
    };

    const M: i32 = 8;
    let is_left_bar = lx < 84.0 && ly > 84.0 && ly < (mon_h - 84.0);
    let is_right_bar = lx > (mon_w - 84.0) && ly > 84.0 && ly < (mon_h - 84.0);

    if is_left_bar || is_right_bar {
        let top_px = (ly - height / 2.0)
            .clamp(M as f64, (mon_h - height - M as f64).max(M as f64))
            .round() as i32;
        return LayerPlacement {
            left: is_left_bar,
            right: is_right_bar,
            top: true,
            bottom: false,
            margin_left: if is_left_bar { M } else { 0 },
            margin_right: if is_right_bar { M } else { 0 },
            margin_top: top_px,
            margin_bottom: 0,
        };
    }

    let left_px = (lx - width / 2.0)
        .clamp(M as f64, (mon_w - width - M as f64).max(M as f64))
        .round() as i32;
    let on_top = ly < mon_h / 2.0;

    LayerPlacement {
        left: true,
        right: false,
        top: on_top,
        bottom: !on_top,
        margin_left: left_px,
        margin_right: 0,
        margin_top: if on_top { M } else { 0 },
        margin_bottom: if on_top { 0 } else { M },
    }
}

#[cfg(all(target_os = "linux", has_gtk4_layer_shell))]
mod ffi {
    use std::ffi::{c_char, c_int, c_void};

    use gtk4::ApplicationWindow;
    use gtk4::prelude::*;

    use super::LayerPlacement;

    const LAYER_TOP: c_int = 2;
    const LAYER_OVERLAY: c_int = 3;
    const EDGE_LEFT: c_int = 0;
    const EDGE_RIGHT: c_int = 1;
    const EDGE_TOP: c_int = 2;
    const EDGE_BOTTOM: c_int = 3;
    const KEYBOARD_NONE: c_int = 0;
    const KEYBOARD_ON_DEMAND: c_int = 2;

    unsafe extern "C" {
        fn gtk_layer_is_supported() -> c_int;
        fn gtk_layer_init_for_window(window: *mut c_void);
        fn gtk_layer_is_layer_window(window: *mut c_void) -> c_int;
        fn gtk_layer_set_namespace(window: *mut c_void, name_space: *const c_char);
        fn gtk_layer_set_layer(window: *mut c_void, layer: c_int);
        fn gtk_layer_set_anchor(window: *mut c_void, edge: c_int, anchor_to_edge: c_int);
        fn gtk_layer_set_margin(window: *mut c_void, edge: c_int, margin_size: c_int);
        fn gtk_layer_set_keyboard_mode(window: *mut c_void, mode: c_int);
    }

    pub fn init(window: &ApplicationWindow, p: LayerPlacement) -> bool {
        // SAFETY: queries Wayland zwlr_layer_shell_v1 availability on the GTK main thread.
        if unsafe { gtk_layer_is_supported() } == 0 {
            return false;
        }
        let ptr = window.as_ptr() as *mut c_void;
        // SAFETY: ptr is a valid unrealized GtkApplicationWindow on the GTK main thread.
        unsafe {
            if gtk_layer_is_layer_window(ptr) == 0 {
                gtk_layer_init_for_window(ptr);
                gtk_layer_set_namespace(ptr, c"dualfusion-flyout".as_ptr());
                gtk_layer_set_layer(ptr, LAYER_TOP);
                gtk_layer_set_keyboard_mode(ptr, KEYBOARD_ON_DEMAND);
            }
        }
        apply(window, p);
        true
    }

    pub fn init_radial(window: &ApplicationWindow, p: LayerPlacement, interactive: bool) -> bool {
        // SAFETY: queries Wayland zwlr_layer_shell_v1 availability on the GTK main thread.
        if unsafe { gtk_layer_is_supported() } == 0 {
            return false;
        }
        let ptr = window.as_ptr() as *mut c_void;
        // SAFETY: ptr is a valid unrealized GtkApplicationWindow on the GTK main thread.
        unsafe {
            if gtk_layer_is_layer_window(ptr) == 0 {
                gtk_layer_init_for_window(ptr);
                gtk_layer_set_namespace(ptr, c"dualfusion-radial".as_ptr());
                gtk_layer_set_layer(ptr, LAYER_OVERLAY);
                gtk_layer_set_keyboard_mode(
                    ptr,
                    if interactive {
                        KEYBOARD_ON_DEMAND
                    } else {
                        KEYBOARD_NONE
                    },
                );
            }
        }
        apply(window, p);
        true
    }

    pub fn apply(window: &ApplicationWindow, p: LayerPlacement) -> bool {
        let ptr = window.as_ptr() as *mut c_void;
        // SAFETY: ptr is a valid GtkWindow on the GTK main thread.
        unsafe {
            if gtk_layer_is_layer_window(ptr) == 0 {
                return false;
            }
            gtk_layer_set_anchor(ptr, EDGE_LEFT, i32::from(p.left));
            gtk_layer_set_anchor(ptr, EDGE_RIGHT, i32::from(p.right));
            gtk_layer_set_anchor(ptr, EDGE_TOP, i32::from(p.top));
            gtk_layer_set_anchor(ptr, EDGE_BOTTOM, i32::from(p.bottom));
            gtk_layer_set_margin(ptr, EDGE_LEFT, p.margin_left);
            gtk_layer_set_margin(ptr, EDGE_RIGHT, p.margin_right);
            gtk_layer_set_margin(ptr, EDGE_TOP, p.margin_top);
            gtk_layer_set_margin(ptr, EDGE_BOTTOM, p.margin_bottom);
        }
        true
    }
}

pub fn init_layer_shell(
    window: &ApplicationWindow,
    anchor: FlyoutAnchor,
    tray_xy: Option<(i32, i32)>,
    width: f64,
    height: f64,
) -> bool {
    let p = match tray_xy {
        Some((x, y)) if anchor == FlyoutAnchor::Auto && (x > 0 || y > 0) => {
            placement_for_tray_point(x, y, width, height)
        }
        _ => placement_for_anchor(anchor),
    };
    #[cfg(all(target_os = "linux", has_gtk4_layer_shell))]
    {
        ffi::init(window, p)
    }
    #[cfg(not(all(target_os = "linux", has_gtk4_layer_shell)))]
    {
        let _ = (window, p);
        false
    }
}

pub fn update_anchor(window: &ApplicationWindow, anchor: FlyoutAnchor) {
    let p = placement_for_anchor(anchor);
    #[cfg(all(target_os = "linux", has_gtk4_layer_shell))]
    {
        let _ = ffi::apply(window, p);
    }
    #[cfg(not(all(target_os = "linux", has_gtk4_layer_shell)))]
    {
        let _ = (window, p);
    }
}

pub fn init_radial_layer_shell(
    window: &ApplicationWindow,
    anchor_str: &str,
    interactive: bool,
) -> bool {
    let anchor = FlyoutAnchor::parse(anchor_str).unwrap_or(FlyoutAnchor::Center);
    let mut p = placement_for_anchor(anchor);
    if p.left {
        p.margin_left = 18;
    }
    if p.right {
        p.margin_right = 18;
    }
    if p.top {
        p.margin_top = 18;
    }
    if p.bottom {
        p.margin_bottom = 18;
    }
    #[cfg(all(target_os = "linux", has_gtk4_layer_shell))]
    {
        ffi::init_radial(window, p, interactive)
    }
    #[cfg(not(all(target_os = "linux", has_gtk4_layer_shell)))]
    {
        let _ = (window, p, interactive);
        false
    }
}
