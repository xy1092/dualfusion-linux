use gtk4::CssProvider;

pub fn accent_color(preset: &str) -> (&'static str, &'static str) {
    match preset {
        "aurora" => ("#4CE0C6", "#0B1918"),
        "cobalt" => ("#4285F4", "#FFFFFF"),
        "orchid" => ("#A855F7", "#FFFFFF"),
        "emerald" => ("#22C55E", "#0C1A12"),
        _ => ("#DDB898", "#18181B"),
    }
}

pub fn accent_rgb(preset: &str) -> (f64, f64, f64) {
    match preset {
        "aurora" => (0.298, 0.878, 0.776),
        "cobalt" => (0.259, 0.522, 0.957),
        "orchid" => (0.659, 0.333, 0.969),
        "emerald" => (0.133, 0.773, 0.369),
        _ => (0.867, 0.722, 0.596),
    }
}

pub fn build_css(
    accent_preset: &str,
    surface_style: &str,
    ui_scale: &str,
    mode_color: &str,
) -> String {
    let (accent, accent_ink) = accent_color(accent_preset);
    let (bg, card_bg) = match surface_style {
        "frosted" => ("rgba(31, 31, 33, 0.95)", "rgba(41, 41, 43, 0.92)"),
        "ultra" => ("rgba(27, 27, 29, 0.88)", "rgba(38, 38, 41, 0.84)"),
        _ => ("#202022", "#29292B"),
    };
    let base_font = match ui_scale {
        "compact" => "12px",
        "comfortable" => "14px",
        _ => "13px",
    };

    format!(
        r#"
window.df-window {{
  background-color: {bg};
  color: #F4F4F5;
  font-size: {base_font};
  border: 1px solid rgba(255, 255, 255, 0.11);
  border-radius: 12px;
}}

.df-shell {{
  background-image: radial-gradient(ellipse at 48% 12%, alpha({mode_color}, 0.13), transparent 58%);
  background-color: {bg};
  padding: 10px 14px 10px 14px;
}}

.df-subshell {{
  background-color: {bg};
  padding: 10px 14px 10px 14px;
}}

/* Buttons */
button.df-flat {{
  background: transparent;
  border: 1px solid transparent;
  border-radius: 7px;
  color: #D4D4D8;
  padding: 4px 6px;
  min-width: 28px;
  min-height: 28px;
  box-shadow: none;
}}
button.df-flat:hover {{
  background: rgba(255, 255, 255, 0.08);
  color: #FFFFFF;
}}
button.df-flat.df-on {{
  background: rgba(255, 255, 255, 0.12);
  border-color: rgba(255, 255, 255, 0.14);
  color: #FFFFFF;
}}
button.df-flat.df-warn {{
  background: rgba(245, 158, 11, 0.18);
  border-color: rgba(245, 158, 11, 0.45);
  color: #FBBF24;
}}
button.df-bolt {{
  background: transparent;
  border: none;
  border-radius: 6px;
  color: #71717A;
  padding: 2px 6px;
  min-width: 22px;
  min-height: 22px;
  box-shadow: none;
}}
button.df-bolt:hover {{ background: rgba(255, 255, 255, 0.08); color: #FDE68A; }}
button.df-bolt.df-bolt-on {{ color: {accent}; }}

button.df-profile-btn {{
  background: transparent;
  border: 1px solid transparent;
  border-radius: 8px;
  color: #F4F4F5;
  padding: 3px 8px;
  min-height: 28px;
  box-shadow: none;
}}
button.df-profile-btn:hover {{ background: rgba(255, 255, 255, 0.08); }}

.df-profile-name {{ font-weight: 700; font-size: 13.5px; color: #F4F4F5; }}
.df-muted {{ color: #A1A1AA; font-size: 12px; }}
.df-readout-in {{ font-weight: 700; font-size: 15px; color: #F4F4F5; }}
.df-readout-arrow {{ color: #71717A; font-size: 13px; }}
.df-readout-out {{ font-weight: 700; font-size: 15px; color: {mode_color}; }}

/* Right-side curved protocol rail */
button.df-rail-btn {{
  background: transparent;
  border: none;
  border-radius: 99px;
  color: #B4B4BC;
  padding: 2px 9px 2px 7px;
  min-height: 24px;
  font-size: 12px;
  font-weight: 500;
  box-shadow: none;
}}
button.df-rail-btn:hover {{
  background: rgba(255, 255, 255, 0.08);
  color: #F4F4F5;
}}
button.df-rail-btn.df-rail-active {{
  background: alpha({mode_color}, 0.18);
  color: {mode_color};
  font-weight: 700;
}}

/* Hide physical shield pill */
button.df-shield {{
  background: #2C2C2F;
  border: 1px solid rgba(255, 255, 255, 0.12);
  border-radius: 7px;
  color: #D4D4D8;
  padding: 3px 10px;
  min-height: 26px;
  font-size: 12px;
  font-weight: 600;
  box-shadow: none;
}}
button.df-shield:hover {{ background: #36363A; }}
button.df-shield.df-shield-on {{
  background: {accent};
  border-color: {accent};
  color: {accent_ink};
  font-weight: 700;
}}

/* Hairline divider */
separator.df-sep {{
  background-color: rgba(255, 255, 255, 0.08);
  min-height: 1px;
  margin-top: 2px;
  margin-bottom: 2px;
}}

/* Sliders (GTK4 Scale) */
scale.df-scale trough {{
  background-color: #3F3F46;
  border-radius: 99px;
  min-height: 4px;
}}
scale.df-scale highlight {{
  background-color: {accent};
  border-radius: 99px;
  min-height: 4px;
}}
scale.df-scale slider {{
  background-color: {accent};
  border: 2px solid #202022;
  border-radius: 99px;
  min-width: 14px;
  min-height: 14px;
  box-shadow: 0 0 0 1px alpha({accent}, 0.55);
}}
scale.df-scale slider:hover {{
  min-width: 16px;
  min-height: 16px;
}}

/* Switches (GTK4 Switch) */
switch.df-switch {{
  background-color: transparent;
  border: 1px solid rgba(255, 255, 255, 0.30);
  border-radius: 99px;
  min-width: 38px;
  min-height: 20px;
  padding: 2px;
}}
switch.df-switch:checked {{
  background-color: {accent};
  border-color: {accent};
}}
switch.df-switch slider {{
  background-color: #D4D4D8;
  border-radius: 99px;
  min-width: 14px;
  min-height: 14px;
  box-shadow: none;
}}
switch.df-switch:checked slider {{
  background-color: {accent_ink};
}}

/* Toggle chip tile */
.df-toggle-chip {{
  background-color: {card_bg};
  border: 1px solid rgba(255, 255, 255, 0.07);
  border-radius: 8px;
  padding: 5px 10px;
}}

/* Entry pills */
button.df-entry {{
  background-color: {card_bg};
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 8px;
  color: #F4F4F5;
  padding: 6px 10px;
  min-height: 34px;
  font-size: 12.5px;
  font-weight: 600;
  box-shadow: none;
}}
button.df-entry:hover {{
  background-color: #323236;
  border-color: rgba(255, 255, 255, 0.14);
}}

/* Action buttons in subpages */
button.df-btn {{
  background-color: #323236;
  border: 1px solid rgba(255, 255, 255, 0.10);
  border-radius: 8px;
  color: #F4F4F5;
  padding: 5px 10px;
  min-height: 30px;
  font-size: 12.5px;
  font-weight: 500;
  box-shadow: none;
}}
button.df-btn:hover {{ background-color: #3C3C42; }}
button.df-btn.df-primary {{
  background-color: {accent};
  border-color: {accent};
  color: {accent_ink};
  font-weight: 700;
}}
button.df-btn.df-danger {{
  border-color: rgba(239, 68, 68, 0.40);
  color: #FCA5A5;
}}
button.df-btn.df-danger:hover {{ background-color: rgba(239, 68, 68, 0.16); }}
button.df-btn.df-active {{
  background-color: alpha({accent}, 0.18);
  border-color: {accent};
  color: {accent};
  font-weight: 700;
}}

/* Subpage Header & Underline Tabs */
button.df-backbtn {{
  background-color: {card_bg};
  border: 1px solid rgba(255, 255, 255, 0.15);
  border-radius: 8px;
  color: #F4F4F5;
  min-width: 32px;
  min-height: 32px;
  padding: 0;
  box-shadow: none;
}}
button.df-backbtn:hover {{
  background-color: #35353A;
  border-color: alpha({accent}, 0.55);
  color: {accent};
}}
.df-subtitle-h1 {{ font-size: 15px; font-weight: 700; color: #F4F4F5; }}
.df-subtitle-h2 {{ font-size: 11.5px; color: #A1A1AA; }}

.df-tabbar {{
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
  padding-bottom: 0;
}}
button.df-tab {{
  background: transparent;
  border: none;
  border-bottom: 2.5px solid transparent;
  border-radius: 0;
  color: #A1A1AA;
  padding: 5px 4px 7px 4px;
  margin-right: 10px;
  min-height: 28px;
  font-size: 13px;
  font-weight: 500;
  box-shadow: none;
}}
button.df-tab:hover {{ color: #F4F4F5; }}
button.df-tab.df-tab-on {{
  color: #FFFFFF;
  font-weight: 700;
  border-bottom: 2.5px solid {accent};
}}

/* Grouped settings cards */
.df-sec-label {{
  font-size: 12px;
  font-weight: 600;
  color: #A1A1AA;
  margin-top: 4px;
  margin-bottom: 2px;
}}
.df-group {{
  background-color: {card_bg};
  border: 1px solid rgba(255, 255, 255, 0.07);
  border-radius: 10px;
  padding: 10px 12px;
}}
.df-metric {{
  background-color: #202022;
  border: 1px solid rgba(255, 255, 255, 0.06);
  border-radius: 8px;
  padding: 7px 10px;
}}
.df-metric-val {{ color: {accent}; font-weight: 700; font-size: 14px; }}
.df-codebox {{
  background-color: #1A1A1C;
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 8px;
  color: #CED6E6;
  font-family: monospace;
  font-size: 11px;
  padding: 8px;
}}
.df-ok {{ color: #4ADE80; font-weight: 700; }}
.df-warn-txt {{ color: #FBBF24; font-weight: 600; }}
.df-val-accent {{ color: {accent}; font-weight: 700; font-size: 12.5px; }}

/* Dark DropDown & Popover menus */
dropdown.df-dropdown > button {{
  background-color: #323236;
  border: 1px solid rgba(255, 255, 255, 0.12);
  border-radius: 8px;
  color: #F4F4F5;
  min-height: 30px;
  padding: 2px 10px;
  font-size: 12.5px;
  box-shadow: none;
}}
dropdown.df-dropdown > button:hover {{
  background-color: #3A3A40;
  border-color: rgba(255, 255, 255, 0.20);
}}
popover.background > contents {{
  background-color: #2B2B2F;
  border: 1px solid rgba(255, 255, 255, 0.14);
  border-radius: 10px;
  color: #F4F4F5;
  padding: 4px;
}}
popover.background listview row {{
  border-radius: 6px;
  padding: 4px 8px;
  color: #F4F4F5;
}}
popover.background listview row:hover,
popover.background listview row:selected {{
  background-color: alpha({accent}, 0.22);
  color: {accent};
}}

/* Thin translucent scrollbars */
scrollbar slider {{
  background-color: rgba(255, 255, 255, 0.18);
  border-radius: 99px;
  min-width: 5px;
  min-height: 24px;
}}
scrollbar slider:hover {{ background-color: rgba(255, 255, 255, 0.32); }}
scrollbar trough {{ background-color: transparent; }}
"#
    )
}

pub fn apply_css(
    provider: &CssProvider,
    accent_preset: &str,
    surface_style: &str,
    ui_scale: &str,
    mode_color: &str,
) {
    let css = build_css(accent_preset, surface_style, ui_scale, mode_color);
    provider.load_from_data(&css);
}
