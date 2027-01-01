mod draw;
mod layer;
mod model;
mod primary;
mod radial;
mod subpages;
mod theme;
mod ui;

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use dualfusion_desktop::ipc;
use dualfusion_desktop::prefs::{self, FlyoutAnchor};
use gtk4::gdk;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Application, ApplicationWindow, CssProvider, EventControllerKey, Stack, StackTransitionType,
};
use serde_json::Value;

use draw::PadTelemetry;
use model::{AppData, call_rpc_async, fetch_all_async};
use primary::PrimaryView;

const FLYOUT_W: i32 = 376;
const FLYOUT_H: i32 = 388;

#[derive(Clone, Debug)]
struct Cli {
    socket: PathBuf,
    managed: bool,
    radial: bool,
    radial_preview: bool,
    tray_xy: Option<(i32, i32)>,
    initial_page: Option<String>,
    anchor: Option<FlyoutAnchor>,
}

fn parse_cli() -> Cli {
    let mut socket = ipc::default_socket_path();
    let mut managed = false;
    let mut radial = false;
    let mut radial_preview = false;
    let mut tray_xy = None;
    let mut initial_page = None;
    let mut anchor = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--socket" => {
                if let Some(p) = args.next() {
                    socket = PathBuf::from(p);
                }
            }
            "--managed" => managed = true,
            "--radial" => radial = true,
            "--radial-preview" => radial_preview = true,
            "--page" => initial_page = args.next(),
            "--tray-xy" => {
                if let Some(val) = args.next()
                    && let Some((xs, ys)) = val.split_once(',')
                    && let (Ok(x), Ok(y)) = (xs.parse::<i32>(), ys.parse::<i32>())
                {
                    tray_xy = Some((x, y));
                }
            }
            "--anchor" => {
                if let Some(val) = args.next() {
                    anchor = FlyoutAnchor::parse(&val);
                }
            }
            "-v" | "--version" => {
                println!("dualfusion-flyout {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            _ => {}
        }
    }
    Cli {
        socket,
        managed,
        radial,
        radial_preview,
        tray_xy,
        initial_page,
        anchor,
    }
}

fn main() {
    if std::env::var_os("GSK_RENDERER").is_none() {
        // SAFETY: called at startup before any threads or GTK initialization.
        unsafe { std::env::set_var("GSK_RENDERER", "cairo") };
    }

    let cli = parse_cli();
    let app_id = if cli.radial {
        "org.dualfusion.Radial"
    } else {
        "org.dualfusion.Flyout"
    };
    let app = Application::builder()
        .application_id(app_id)
        .flags(gtk4::gio::ApplicationFlags::NON_UNIQUE)
        .build();

    app.connect_activate(move |app| {
        let css_provider = CssProvider::new();
        let disk_prefs = prefs::load_prefs();
        theme::apply_css(
            &css_provider,
            disk_prefs.light_theme,
            "solid",
            "standard",
            "142, 169, 240",
            "#8EA9F0",
            "#8EA9F0",
        );
        if let Some(display) = gdk::Display::default() {
            gtk4::style_context_add_provider_for_display(
                &display,
                &css_provider,
                gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
        }

        if cli.radial {
            radial::build_radial_window(app, cli.socket.clone(), cli.radial_preview, css_provider);
            return;
        }

        let window = ApplicationWindow::builder()
            .application(app)
            .title("DualFusion")
            .decorated(false)
            .resizable(false)
            .default_width(FLYOUT_W)
            .default_height(FLYOUT_H)
            .build();
        window.add_css_class("df-window");

        let cur_anchor = cli.anchor.unwrap_or(disk_prefs.anchor);
        layer::init_layer_shell(
            &window,
            cur_anchor,
            cli.tray_xy,
            FLYOUT_W as f64,
            FLYOUT_H as f64,
        );

        let stack = Stack::new();
        stack.set_transition_type(StackTransitionType::SlideLeftRight);
        stack.set_transition_duration(220);
        stack.set_size_request(FLYOUT_W, FLYOUT_H);
        window.set_child(Some(&stack));

        let shared_data: Rc<RefCell<AppData>> = Rc::new(RefCell::new(AppData::default()));
        let active_page: Rc<RefCell<String>> = Rc::new(RefCell::new("home".into()));
        let pad_tel: Rc<RefCell<PadTelemetry>> = Rc::new(RefCell::new(PadTelemetry::default()));
        let test_widgets: Rc<RefCell<Option<(gtk4::DrawingArea, gtk4::Label)>>> =
            Rc::new(RefCell::new(None));

        let on_close: Rc<dyn Fn()> = {
            let win = window.clone();
            Rc::new(move || win.close())
        };
        let on_quit: Rc<dyn Fn()> = {
            let managed = cli.managed;
            let win = window.clone();
            Rc::new(move || {
                if managed {
                    std::process::exit(42);
                } else {
                    win.close();
                }
            })
        };

        type RefreshSlot = Rc<RefCell<Option<Rc<dyn Fn()>>>>;
        let on_refresh_slot: RefreshSlot = Rc::new(RefCell::new(None));
        let on_refresh: Rc<dyn Fn()> = {
            let slot = on_refresh_slot.clone();
            Rc::new(move || {
                if let Some(cb) = slot.borrow().as_ref() {
                    cb();
                }
            })
        };

        let on_back: Rc<dyn Fn()> = {
            let st = stack.clone();
            let ap = active_page.clone();
            let tw = test_widgets.clone();
            Rc::new(move || {
                *ap.borrow_mut() = "home".into();
                *tw.borrow_mut() = None;
                st.set_visible_child_name("home");
            })
        };

        let on_open_page: Rc<dyn Fn(&str)> = {
            let st = stack.clone();
            let ap = active_page.clone();
            let sd = shared_data.clone();
            let sock = cli.socket.clone();
            let win = window.clone();
            let back = on_back.clone();
            let close = on_close.clone();
            let refresh = on_refresh.clone();
            let pt = pad_tel.clone();
            let tw = test_widgets.clone();
            Rc::new(move |page: &str| {
                if let Some(old) = st.child_by_name("subpage") {
                    st.remove(&old);
                }
                *tw.borrow_mut() = None;
                let snap = sd.borrow().clone();
                let widget = match page {
                    "trig" | "triggers" => subpages::build_feel_section_page(
                        "trig",
                        &snap,
                        sock.clone(),
                        back.clone(),
                        close.clone(),
                        refresh.clone(),
                    ),
                    "a2h" | "audio" => subpages::build_feel_section_page(
                        "a2h",
                        &snap,
                        sock.clone(),
                        back.clone(),
                        close.clone(),
                        refresh.clone(),
                    ),
                    "led" | "lightbar" => subpages::build_feel_section_page(
                        "led",
                        &snap,
                        sock.clone(),
                        back.clone(),
                        close.clone(),
                        refresh.clone(),
                    ),
                    "feel" => subpages::build_feel_page(
                        &snap,
                        sock.clone(),
                        back.clone(),
                        close.clone(),
                        refresh.clone(),
                    ),
                    "touch" | "gyro" | "map" | "controls" => subpages::build_controls_page(
                        &snap,
                        sock.clone(),
                        back.clone(),
                        close.clone(),
                        refresh.clone(),
                    ),
                    "test" | "poll" => {
                        let (w, area, lbl) = subpages::build_test_page(
                            &snap,
                            sock.clone(),
                            pt.clone(),
                            back.clone(),
                            close.clone(),
                        );
                        *tw.borrow_mut() = Some((area, lbl));
                        w
                    }
                    "settings" => subpages::build_settings_page(
                        &snap,
                        sock.clone(),
                        win.clone(),
                        back.clone(),
                        close.clone(),
                        refresh.clone(),
                    ),
                    _ => {
                        *ap.borrow_mut() = "home".into();
                        st.set_visible_child_name("home");
                        return;
                    }
                };
                *ap.borrow_mut() = page.to_string();
                st.add_named(&widget, Some("subpage"));
                st.set_visible_child_name("subpage");
            })
        };

        let primary = PrimaryView::build(
            cli.socket.clone(),
            css_provider.clone(),
            on_open_page.clone(),
            on_refresh.clone(),
            on_close.clone(),
            on_quit.clone(),
        );
        stack.add_named(&primary.root, Some("home"));
        stack.set_visible_child_name("home");

        {
            let sock = cli.socket.clone();
            let prim = primary.clone();
            let sd = shared_data.clone();
            let refresh_self = on_refresh.clone();
            let cb: Rc<dyn Fn()> = Rc::new(move || {
                let prim2 = prim.clone();
                let sd2 = sd.clone();
                let sock2 = sock.clone();
                let r2 = refresh_self.clone();
                fetch_all_async(sock.clone(), true, move |data| {
                    *sd2.borrow_mut() = data.clone();
                    prim2.update(&data, &sock2, &r2);
                });
            });
            *on_refresh_slot.borrow_mut() = Some(cb);
        }

        {
            let sock = cli.socket.clone();
            let prim = primary.clone();
            let sd = shared_data.clone();
            let refresh_self = on_refresh.clone();
            let init_page = cli.initial_page.clone();
            let open_page = on_open_page.clone();
            fetch_all_async(sock.clone(), true, move |data| {
                *sd.borrow_mut() = data.clone();
                prim.update(&data, &sock, &refresh_self);
                if let Some(p) = init_page.as_deref()
                    && p != "home"
                {
                    open_page(p);
                }
            });
        }

        {
            let sock = cli.socket.clone();
            let prim = primary.clone();
            let sd = shared_data.clone();
            let refresh_self = on_refresh.clone();
            glib::timeout_add_local(Duration::from_millis(1000), move || {
                let prim2 = prim.clone();
                let sd2 = sd.clone();
                let sock2 = sock.clone();
                let r2 = refresh_self.clone();
                fetch_all_async(sock.clone(), false, move |data| {
                    {
                        let mut slot = sd2.borrow_mut();
                        let prev_profiles = slot.profiles.clone();
                        let prev_settings = slot.settings.clone();
                        *slot = data.clone();
                        if slot.profiles.is_empty() {
                            slot.profiles = prev_profiles;
                        }
                        if slot.settings.is_none() {
                            slot.settings = prev_settings;
                        }
                    }
                    prim2.update(&data, &sock2, &r2);
                });
                glib::ControlFlow::Continue
            });
        }

        {
            let sock = cli.socket.clone();
            let ap = active_page.clone();
            let pt = pad_tel.clone();
            let tw = test_widgets.clone();
            glib::timeout_add_local(Duration::from_millis(66), move || {
                let cur = ap.borrow();
                if cur.as_str() != "test" && cur.as_str() != "poll" {
                    return glib::ControlFlow::Continue;
                }
                drop(cur);
                let pt2 = pt.clone();
                let tw2 = tw.clone();
                call_rpc_async(sock.clone(), "get_axes", vec![], move |res| {
                    if let Some(d) = res.get("data") {
                        let lx = d.get("lx").and_then(Value::as_f64).unwrap_or(128.0);
                        let ly = d.get("ly").and_then(Value::as_f64).unwrap_or(128.0);
                        let rx = d.get("rx").and_then(Value::as_f64).unwrap_or(128.0);
                        let ry = d.get("ry").and_then(Value::as_f64).unwrap_or(128.0);
                        let l2 = d.get("l2").and_then(Value::as_f64).unwrap_or(0.0);
                        let r2 = d.get("r2").and_then(Value::as_f64).unwrap_or(0.0);
                        let buttons = d.get("buttons").and_then(Value::as_u64).unwrap_or(0) as u32;
                        let circ = {
                            let mut t = pt2.borrow_mut();
                            t.record_sample(lx, ly, rx, ry, l2, r2, buttons);
                            t.circularity_summary()
                        };
                        if let Some((area, lbl)) = tw2.borrow().as_ref() {
                            area.queue_draw();
                            lbl.set_text(&format!(
                                "L:{:3.0},{:3.0} R:{:3.0},{:3.0} L2:{:2.0}% R2:{:2.0}% · {}",
                                lx,
                                ly,
                                rx,
                                ry,
                                (l2 / 255.0) * 100.0,
                                (r2 / 255.0) * 100.0,
                                circ
                            ));
                        }
                    }
                });
                glib::ControlFlow::Continue
            });
        }

        {
            let keys = EventControllerKey::new();
            let ap = active_page.clone();
            let back = on_back.clone();
            let close = on_close.clone();
            keys.connect_key_pressed(move |_, key, _, _| {
                if key == gdk::Key::Escape {
                    if ap.borrow().as_str() != "home" {
                        back();
                    } else {
                        close();
                    }
                    return glib::Propagation::Stop;
                }
                glib::Propagation::Proceed
            });
            window.add_controller(keys);
        }

        window.present();
    });

    app.run_with_args::<&str>(&[]);
}
