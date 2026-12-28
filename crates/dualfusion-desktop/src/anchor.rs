use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tao::dpi::PhysicalPosition;
use tao::window::Window;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlyoutAnchor {
    Auto,
    BottomRight,
    TopRight,
    BottomLeft,
    TopLeft,
    BottomCenter,
    TopCenter,
    Center,
}

impl FlyoutAnchor {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().replace('-', "_").as_str() {
            "auto" | "tray" => Some(Self::Auto),
            "bottom_right" => Some(Self::BottomRight),
            "top_right" => Some(Self::TopRight),
            "bottom_left" => Some(Self::BottomLeft),
            "top_left" => Some(Self::TopLeft),
            "bottom_center" => Some(Self::BottomCenter),
            "top_center" => Some(Self::TopCenter),
            "center" => Some(Self::Center),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::BottomRight => "bottom_right",
            Self::TopRight => "top_right",
            Self::BottomLeft => "bottom_left",
            Self::TopLeft => "top_left",
            Self::BottomCenter => "bottom_center",
            Self::TopCenter => "top_center",
            Self::Center => "center",
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct DesktopPrefs {
    #[serde(default = "default_anchor")]
    pub anchor: FlyoutAnchor,
    #[serde(default = "default_release_on_hide")]
    pub release_on_hide: bool,
}

fn default_anchor() -> FlyoutAnchor {
    FlyoutAnchor::Auto
}

fn default_release_on_hide() -> bool {
    true
}

impl Default for DesktopPrefs {
    fn default() -> Self {
        Self {
            anchor: default_anchor(),
            release_on_hide: default_release_on_hide(),
        }
    }
}

fn prefs_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    base.join("dualfusion").join("desktop.json")
}

pub fn load_prefs() -> DesktopPrefs {
    let path = prefs_path();
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<DesktopPrefs>(&s).ok())
        .unwrap_or_default()
}

pub fn save_prefs(prefs: DesktopPrefs) {
    let path = prefs_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(&prefs) {
        let _ = fs::write(path, json);
    }
}

/// Resolved layer-shell edge configuration (anchors + margins in logical pixels).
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

fn monitor_logical_size(window: &Window) -> (f64, f64, f64) {
    if let Some(mon) = window
        .current_monitor()
        .or_else(|| window.primary_monitor())
    {
        let scale = mon.scale_factor().max(0.5);
        let sz = mon.size();
        return (sz.width as f64 / scale, sz.height as f64 / scale, scale);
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

/// Computes exact layer-shell placement centered directly beside the clicked tray icon `(raw_x, raw_y)`.
fn placement_for_tray_point(
    window: &Window,
    raw_x: i32,
    raw_y: i32,
    width: f64,
    height: f64,
) -> LayerPlacement {
    let (mon_w, mon_h, scale) = monitor_logical_size(window);
    // Some SNI hosts report physical pixels while others report logical pixels; normalize safely.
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

#[cfg(all(target_os = "linux", has_gtk_layer_shell))]
mod layer {
    use std::ffi::{c_char, c_int, c_void};

    use gtk::prelude::{ObjectType, WidgetExt};
    use tao::platform::unix::WindowExtUnix;
    use tao::window::Window;

    use super::LayerPlacement;

    const LAYER_TOP: c_int = 2;
    const EDGE_LEFT: c_int = 0;
    const EDGE_RIGHT: c_int = 1;
    const EDGE_TOP: c_int = 2;
    const EDGE_BOTTOM: c_int = 3;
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

    pub fn init_and_apply(window: &Window, p: LayerPlacement) -> bool {
        // SAFETY: queries Wayland layer-shell capability on the GTK thread.
        if unsafe { gtk_layer_is_supported() } == 0 {
            return false;
        }
        let gtk_win = window.gtk_window();
        if gtk_win.is_realized() {
            gtk_win.unrealize();
        }
        let ptr = gtk_win.as_ptr() as *mut c_void;
        // SAFETY: ptr is a valid GtkApplicationWindow on the GTK main thread.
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

    pub fn apply(window: &Window, p: LayerPlacement) -> bool {
        let gtk_win = window.gtk_window();
        let ptr = gtk_win.as_ptr() as *mut c_void;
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

pub fn init_window(window: &Window, anchor: FlyoutAnchor, width: f64, height: f64) -> bool {
    let p = placement_for_anchor(anchor);
    #[cfg(all(target_os = "linux", has_gtk_layer_shell))]
    if layer::init_and_apply(window, p) {
        return true;
    }
    position_x11_corner(window, anchor, width, height);
    false
}

pub fn apply_anchor(window: &Window, anchor: FlyoutAnchor, width: f64, height: f64) {
    let p = placement_for_anchor(anchor);
    #[cfg(all(target_os = "linux", has_gtk_layer_shell))]
    if layer::apply(window, p) {
        return;
    }
    position_x11_corner(window, anchor, width, height);
}

/// Positions the flyout directly next to the clicked SNI tray icon `(x, y)` when `anchor == Auto`
/// and the tray host supplies valid pointer coordinates; otherwise falls back to the configured corner.
pub fn apply_near_tray(
    window: &Window,
    anchor: FlyoutAnchor,
    tray_x: i32,
    tray_y: i32,
    width: f64,
    height: f64,
) {
    if anchor != FlyoutAnchor::Auto || (tray_x <= 0 && tray_y <= 0) {
        apply_anchor(window, anchor, width, height);
        return;
    }
    let p = placement_for_tray_point(window, tray_x, tray_y, width, height);
    #[cfg(all(target_os = "linux", has_gtk_layer_shell))]
    if layer::apply(window, p) {
        return;
    }
    position_x11_near_point(window, tray_x, tray_y, width, height);
}

fn position_x11_near_point(window: &Window, tray_x: i32, tray_y: i32, width: f64, height: f64) {
    let Some(mon) = window
        .current_monitor()
        .or_else(|| window.primary_monitor())
    else {
        return;
    };
    let scale = mon.scale_factor();
    let mpos = mon.position();
    let msize = mon.size();
    let w = (width * scale).round() as i32;
    let h = (height * scale).round() as i32;
    let pad = (10.0 * scale).round() as i32;

    let min_x = mpos.x + pad;
    let max_x = (mpos.x + msize.width as i32 - w - pad).max(min_x);
    let x = (tray_x - w / 2).clamp(min_x, max_x);
    let on_top = (tray_y - mpos.y) < (msize.height as i32 / 2);
    let y = if on_top {
        (tray_y + pad).min(mpos.y + msize.height as i32 - h - pad)
    } else {
        (tray_y - h - pad).max(mpos.y + pad)
    };
    window.set_outer_position(PhysicalPosition::new(x, y));
}

fn position_x11_corner(window: &Window, anchor: FlyoutAnchor, width: f64, height: f64) {
    let Some(mon) = window
        .current_monitor()
        .or_else(|| window.primary_monitor())
    else {
        return;
    };
    let scale = mon.scale_factor();
    let mpos = mon.position();
    let msize = mon.size();
    let w = (width * scale).round() as i32;
    let h = (height * scale).round() as i32;
    let margin = (12.0 * scale).round() as i32;
    let bar_pad = (48.0 * scale).round() as i32;
    let effective = match anchor {
        FlyoutAnchor::Auto => FlyoutAnchor::BottomRight,
        other => other,
    };

    let x = match effective {
        FlyoutAnchor::BottomRight | FlyoutAnchor::TopRight | FlyoutAnchor::Auto => {
            mpos.x + msize.width as i32 - w - margin
        }
        FlyoutAnchor::BottomLeft | FlyoutAnchor::TopLeft => mpos.x + margin,
        FlyoutAnchor::BottomCenter | FlyoutAnchor::TopCenter | FlyoutAnchor::Center => {
            mpos.x + (msize.width as i32 - w) / 2
        }
    };
    let y = match effective {
        FlyoutAnchor::BottomRight
        | FlyoutAnchor::BottomLeft
        | FlyoutAnchor::BottomCenter
        | FlyoutAnchor::Auto => mpos.y + msize.height as i32 - h - bar_pad,
        FlyoutAnchor::TopRight | FlyoutAnchor::TopLeft | FlyoutAnchor::TopCenter => {
            mpos.y + bar_pad
        }
        FlyoutAnchor::Center => mpos.y + (msize.height as i32 - h) / 2,
    };
    window.set_outer_position(PhysicalPosition::new(x, y));
}
