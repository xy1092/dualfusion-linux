use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Adjustment, Align, Box as GtkBox, Button, DropDown, EventControllerScroll,
    EventControllerScrollFlags, Label, Orientation, PropagationPhase, Scale, ScrolledWindow,
    StringList, Switch, WindowHandle,
};
use std::cell::Cell;
use std::rc::Rc;

pub fn section_label(text: &str) -> Label {
    let lbl = Label::new(Some(text));
    lbl.set_halign(Align::Start);
    lbl.add_css_class("df-sec-label");
    lbl
}

pub fn group_box() -> GtkBox {
    let b = GtkBox::new(Orientation::Vertical, 8);
    b.add_css_class("df-group");
    b
}

pub fn switch_row(title: &str, subtitle: Option<&str>, active: bool) -> (GtkBox, Switch) {
    let row = GtkBox::new(Orientation::Horizontal, 8);
    row.set_valign(Align::Center);
    let col = GtkBox::new(Orientation::Vertical, 2);
    col.set_hexpand(true);
    let lbl = Label::new(Some(title));
    lbl.set_halign(Align::Start);
    lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    col.append(&lbl);
    if let Some(sub) = subtitle {
        let sl = Label::new(Some(sub));
        sl.set_halign(Align::Start);
        sl.add_css_class("df-muted");
        sl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        col.append(&sl);
    }
    let sw = Switch::new();
    sw.set_active(active);
    sw.set_valign(Align::Center);
    sw.add_css_class("df-switch");
    row.append(&col);
    row.append(&sw);
    (row, sw)
}

pub fn dropdown_row(title: &str, items: &[&str], selected: u32) -> (GtkBox, DropDown) {
    let row = GtkBox::new(Orientation::Horizontal, 8);
    row.set_valign(Align::Center);
    let lbl = Label::new(Some(title));
    lbl.set_halign(Align::Start);
    lbl.set_hexpand(true);
    let list = StringList::new(items);
    let dd = DropDown::new(Some(list), gtk4::Expression::NONE);
    dd.set_selected(selected);
    dd.set_size_request(164, -1);
    dd.add_css_class("df-dropdown");
    row.append(&lbl);
    row.append(&dd);
    (row, dd)
}

/// Creates a horizontal `GtkScale` whose mouse-wheel scrolling steps strictly linearly by `±step`
/// per notch (overriding GTK 4's default nonlinear `pow(page_size, 2/3)` `GtkRange` scroll delta).
pub fn make_linear_scale(min: f64, max: f64, step: f64, val: f64) -> Scale {
    let adj = Adjustment::new(val.clamp(min, max), min, max, step, step, 0.0);
    let scale = Scale::new(Orientation::Horizontal, Some(&adj));
    scale.set_draw_value(false);
    scale.set_hexpand(true);
    scale.set_round_digits(if step >= 1.0 { 0 } else { 1 });
    scale.add_css_class("df-scale");

    let ctrl = EventControllerScroll::new(EventControllerScrollFlags::VERTICAL);
    ctrl.set_propagation_phase(PropagationPhase::Capture);
    let acc = Rc::new(Cell::new(0.0f64));
    let sc_c = scale.clone();
    ctrl.connect_scroll(move |_, _dx, dy| {
        let mut sum = acc.get() + dy;
        let ticks = if sum.abs() >= 0.99 {
            let t = sum.trunc();
            sum -= t;
            t
        } else {
            acc.set(sum);
            return glib::Propagation::Stop;
        };
        acc.set(sum);

        let adj = sc_c.adjustment();
        let cur_step = adj.step_increment().max(1e-6);
        let lower = adj.lower();
        let upper = adj.upper();
        // Scroll up (dy < 0) increases linearly by +step; scroll down (dy > 0) decreases by -step.
        let raw = (adj.value() - ticks * cur_step).clamp(lower, upper);
        let snapped = (((raw - lower) / cur_step).round() * cur_step + lower).clamp(lower, upper);
        sc_c.set_value(snapped);
        glib::Propagation::Stop
    });
    scale.add_controller(ctrl);
    scale
}

pub fn slider_row(
    title: &str,
    min: f64,
    max: f64,
    step: f64,
    val: f64,
    fmt: &str,
) -> (GtkBox, Scale, Label) {
    let outer = GtkBox::new(Orientation::Vertical, 3);
    let head = GtkBox::new(Orientation::Horizontal, 8);
    let lbl = Label::new(Some(title));
    lbl.set_halign(Align::Start);
    lbl.set_hexpand(true);
    let val_lbl = Label::new(Some(fmt));
    val_lbl.add_css_class("df-val-accent");
    head.append(&lbl);
    head.append(&val_lbl);

    let scale = make_linear_scale(min, max, step, val);

    outer.append(&head);
    outer.append(&scale);
    (outer, scale, val_lbl)
}

pub fn scrolled_area(child: &impl IsA<gtk4::Widget>) -> ScrolledWindow {
    let sw = ScrolledWindow::new();
    sw.set_vexpand(true);
    sw.set_hexpand(true);
    sw.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    sw.set_child(Some(child));
    sw
}

/// Builds the Win11 Fluent subpage header (`← Back` + Title/Subtitle + `✕ Close`), wrapped in `WindowHandle` so it's draggable on X11/GNOME.
pub fn subpage_header(title: &str, subtitle: &str) -> (WindowHandle, Button, Button) {
    let handle = WindowHandle::new();
    let row = GtkBox::new(Orientation::Horizontal, 10);
    row.set_valign(Align::Center);

    let back = Button::with_label("‹ 返回");
    back.add_css_class("df-backbtn");

    let titles = GtkBox::new(Orientation::Vertical, 1);
    titles.set_hexpand(true);
    let h1 = Label::new(Some(title));
    h1.set_halign(Align::Start);
    h1.add_css_class("df-subtitle-h1");
    let h2 = Label::new(Some(subtitle));
    h2.set_halign(Align::Start);
    h2.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    h2.add_css_class("df-subtitle-h2");
    titles.append(&h1);
    titles.append(&h2);

    let close = Button::with_label("✕");
    close.add_css_class("df-flat");

    row.append(&back);
    row.append(&titles);
    row.append(&close);
    handle.set_child(Some(&row));
    (handle, back, close)
}
