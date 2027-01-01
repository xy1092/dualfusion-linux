use gtk4::CssProvider;

#[allow(dead_code)]
pub fn accent_color(preset: &str) -> (&'static str, &'static str) {
    match preset {
        "aurora" => ("#73C6CC", "#12141A"),
        "cobalt" => ("#8EA9F0", "#12141A"),
        "orchid" => ("#B49BF0", "#12141A"),
        "emerald" => ("#79C99B", "#12141A"),
        _ => ("#D4D8E2", "#12141A"),
    }
}

pub fn accent_rgb(preset: &str) -> (f64, f64, f64) {
    match preset {
        "aurora" => (0.451, 0.776, 0.800),
        "cobalt" => (0.557, 0.663, 0.941),
        "orchid" => (0.706, 0.608, 0.941),
        "emerald" => (0.475, 0.788, 0.608),
        _ => (0.831, 0.847, 0.886),
    }
}

/// Nothing OS 3.0 Calibrated Matte Dark & Nothing Light Paper stylesheet
/// with Option B (`1×4` Teenage Engineering / Nothing Hardware Squircle Keycaps + LED Pinhole)
/// and Nothing OS 3.0 Stick-Focused Radial HUD styling.
pub fn build_css(
    light_theme: bool,
    surface_style: &str,
    ui_scale: &str,
    mode_rgb: &str,
    mode_hex: &str,
    led_hex: &str,
) -> String {
    let (bg, card_solid, tile, tile2, edge, paper, ink, text, muted, dim, dot_rgba, shadow_rgba) =
        if light_theme {
            (
                "#E7E8EC",
                "#F3F4F6",
                "#E7E9EE",
                "#DCDFE7",
                "#CBCFD9",
                "#2B2E36",
                "#F2F3F6",
                "#1A1C22",
                "#555966",
                "#8D92A0",
                "rgba(85, 89, 102, 0.22)",
                "rgba(18, 22, 34, 0.14)",
            )
        } else {
            (
                "#0C0D11",
                "#15171D",
                "#1E2129",
                "#282C37",
                "#353A47",
                "#D4D8E2",
                "#12141A",
                "#ECEFF5",
                "#B8BDCA",
                "#798090",
                "rgba(184, 189, 202, 0.24)",
                "rgba(0, 0, 0, 0.48)",
            )
        };

    let card = match (light_theme, surface_style) {
        (true, "frosted") => "rgba(243, 244, 246, 0.93)",
        (true, "ultra") => "rgba(243, 244, 246, 0.84)",
        (false, "frosted") => "rgba(21, 23, 29, 0.92)",
        (false, "ultra") => "rgba(21, 23, 29, 0.82)",
        _ => card_solid,
    };

    let base_font = match ui_scale {
        "compact" => "11px",
        "comfortable" => "13px",
        _ => "12px",
    };

    format!(
        r#"
window.df-window {{
  background-color: transparent;
  color: {text};
  font-size: {base_font};
}}

.df-shell, .df-subshell {{
  background-color: {card};
  border-radius: 26px;
  border: 1px solid {edge};
  box-shadow: 0 18px 46px {shadow_rgba};
  padding: 14px 15px 14px 15px;
}}
.df-subshell {{
  padding: 13px 15px 12px 15px;
}}

/* Zone 1: Symmetric Top Header Slim Capsules (30px) */
button.df-pill-btn, menubutton.df-pill-btn > button {{
  background-color: {tile};
  background-image: none;
  border: 1px solid {edge};
  border-radius: 999px;
  color: {text};
  padding: 0 11px;
  min-height: 30px;
  font-size: 11.5px;
  font-weight: 600;
  box-shadow: none;
}}
button.df-pill-btn:hover, menubutton.df-pill-btn > button:hover {{
  background-color: {tile2};
}}
.df-profile-name {{ font-weight: 600; font-size: 11.5px; color: {text}; }}
.df-muted {{ color: {muted}; font-size: 11px; }}
.df-dim {{ color: {dim}; font-size: 10px; }}
.df-sig-dot {{ color: {mode_hex}; font-size: 9px; }}
.df-led-dot {{ color: {led_hex}; font-size: 9px; }}

button.df-batt-chip {{
  background-color: {tile};
  background-image: none;
  border: 1px solid {edge};
  border-radius: 999px;
  color: {muted};
  padding: 0 10px;
  min-height: 30px;
  font-family: monospace;
  font-size: 10.5px;
  font-weight: 600;
  box-shadow: none;
}}
button.df-batt-chip:hover {{
  background-color: {tile2};
  color: {text};
}}

button.df-led-pill {{
  background-color: {tile};
  background-image: none;
  border: 1px solid {edge};
  border-radius: 999px;
  color: {text};
  padding: 0 10px;
  min-height: 30px;
  font-size: 11px;
  font-weight: 600;
  box-shadow: none;
}}
button.df-led-pill:hover {{
  background-color: {tile2};
}}

button.df-icbtn {{
  background-color: {tile};
  background-image: none;
  border: 1px solid {edge};
  border-radius: 999px;
  color: {muted};
  padding: 0;
  min-width: 30px;
  min-height: 30px;
  font-size: 13px;
  box-shadow: none;
}}
button.df-icbtn:hover {{
  background-color: {tile2};
  color: {text};
}}
button.df-icbtn.df-on {{
  background-color: {tile2};
  border-color: rgba({mode_rgb}, 0.62);
  color: {mode_hex};
}}
button.df-icbtn.df-warn {{
  background-color: rgba(217, 83, 90, 0.18);
  border-color: rgba(217, 83, 90, 0.45);
  color: #D9535A;
}}

button.df-flat {{
  background: transparent;
  background-image: none;
  border: 1px solid transparent;
  border-radius: 999px;
  color: {muted};
  padding: 2px 7px;
  min-width: 24px;
  min-height: 24px;
  font-size: 11px;
  box-shadow: none;
}}
button.df-flat:hover {{
  background: {tile2};
  color: {text};
}}
button.df-flat.df-auto-on {{
  background-color: rgba({mode_rgb}, 0.18);
  border: 1px solid rgba({mode_rgb}, 0.50);
  color: {mode_hex};
  font-weight: 700;
  font-size: 10px;
}}

/* Zone 2: Symmetric 1fr : 1fr Bento Grid (Nothing OS 3.0) */
.df-hero-card {{
  background-color: {tile};
  background-image: radial-gradient({dot_rgba} 1px, transparent 1px);
  background-size: 11px 11px;
  border-radius: 17px;
  border: 1px solid {edge};
  padding: 10px 11px 9px 11px;
}}
.df-hero-card:hover {{
  border-color: rgba({mode_rgb}, 0.45);
}}
.df-hero-dev {{
  font-family: monospace;
  font-size: 9px;
  font-weight: 600;
  letter-spacing: 1px;
  color: {muted};
}}
.df-hero-eyebrow {{
  font-family: monospace;
  font-size: 8.5px;
  color: {dim};
}}
.df-hero-code {{
  font-family: monospace;
  font-size: 9.5px;
  font-weight: 600;
  color: {muted};
}}

button.df-pdot {{
  background-color: {edge};
  background-image: none;
  border: none;
  border-radius: 999px;
  min-width: 6px;
  min-height: 6px;
  padding: 0;
  margin: 0;
  box-shadow: none;
}}
button.df-pdot.df-pdot-on {{
  background-color: {mode_hex};
  min-width: 14px;
}}

.df-btile, button.df-btile {{
  background-color: {tile};
  background-image: none;
  border: 1px solid {edge};
  border-radius: 17px;
  color: {muted};
  padding: 8px 10px;
  box-shadow: none;
}}
.df-btile:hover, button.df-btile:hover {{
  border-color: rgba({mode_rgb}, 0.42);
}}
.df-btile.df-btile-on, button.df-btile.df-btile-on {{
  background-color: {tile2};
  border-color: rgba({mode_rgb}, 0.54);
  color: {text};
}}
.df-btile-head {{
  font-family: monospace;
  font-size: 9px;
  letter-spacing: 0.7px;
  color: {muted};
}}
.df-btile-label {{
  font-size: 12px;
  font-weight: 700;
  color: {text};
}}
.df-btile:not(.df-btile-on) .df-btile-label {{
  color: {muted};
}}
button.df-chev-circ {{
  background-color: transparent;
  background-image: none;
  border: 1px solid {edge};
  border-radius: 999px;
  color: {muted};
  min-width: 19px;
  min-height: 19px;
  padding: 0;
  font-size: 10px;
  box-shadow: none;
}}
button.df-chev-circ:hover {{
  background-color: {card};
  color: {text};
}}

/* Zone 3: Framed Dual Dotted-Track Slider Card */
.df-slider-card {{
  background-color: {tile};
  border: 1px solid {edge};
  border-radius: 16px;
  padding: 6px 10px;
}}
.df-sl-sep {{
  background-color: {edge};
  min-height: 1px;
  opacity: 0.6;
}}
.df-slider-val {{
  font-family: monospace;
  font-size: 10.5px;
  font-weight: 600;
  color: {muted};
}}

scale.df-pill-scale, scale.df-scale {{
  padding: 2px 0;
}}
scale.df-pill-scale trough, scale.df-scale trough {{
  background-color: {edge};
  background-image: none;
  border-radius: 999px;
  min-height: 3px;
}}
scale.df-pill-scale highlight, scale.df-scale highlight {{
  background-color: {paper};
  background-image: none;
  border-radius: 999px;
  min-height: 3px;
}}
scale.df-pill-scale slider, scale.df-scale slider {{
  background-color: {paper};
  background-image: none;
  border: 2px solid {tile};
  border-radius: 999px;
  min-width: 13px;
  min-height: 13px;
  margin: -5px 0;
  box-shadow: none;
}}

/* Zone 4: Option B — Teenage Engineering / Nothing 1×4 Hardware Squircle Keycaps + LED Pinhole */
.df-keycap {{
  background-color: {tile};
  background-image: none;
  border: 1px solid {edge};
  border-radius: 15px;
  color: {muted};
  padding: 8px 9px 7px 9px;
  min-height: 68px;
  box-shadow: none;
}}
.df-keycap:hover {{
  border-color: rgba({mode_rgb}, 0.45);
  color: {text};
}}
.df-keycap.df-keycap-on {{
  background-color: {tile2};
  border-color: rgba({mode_rgb}, 0.58);
  color: {text};
}}
.df-keycap-ic {{
  font-size: 14px;
  color: {muted};
}}
.df-keycap.df-keycap-on .df-keycap-ic {{
  color: {mode_hex};
}}
.df-keycap-nav .df-keycap-ic {{
  color: {text};
}}
.df-led-pin {{
  background-color: {card};
  border: 1px solid {edge};
  border-radius: 999px;
  min-width: 7px;
  min-height: 7px;
}}
.df-keycap.df-keycap-on .df-led-pin {{
  background-color: {mode_hex};
  border-color: {mode_hex};
}}
.df-keycap-lbl {{
  font-size: 11px;
  font-weight: 700;
  color: {text};
}}
.df-keycap:not(.df-keycap-on):not(.df-keycap-nav) .df-keycap-lbl {{
  color: {muted};
}}
.df-keycap-sub {{
  font-family: monospace;
  font-size: 8.5px;
  font-weight: 600;
  color: {dim};
}}
.df-keycap.df-keycap-on .df-keycap-sub {{
  color: {muted};
}}

/* Switches (GTK4 Switch — Nothing Matte Paper) */
switch.df-switch {{
  background-color: {card};
  border: 1px solid {edge};
  border-radius: 999px;
  min-width: 36px;
  min-height: 19px;
  padding: 2px;
}}
switch.df-switch:checked {{
  background-color: {paper};
  border-color: {paper};
}}
switch.df-switch slider {{
  background-color: {muted};
  border-radius: 999px;
  min-width: 13px;
  min-height: 13px;
  box-shadow: none;
}}
switch.df-switch:checked slider {{
  background-color: {ink};
}}

/* Buttons in Subpages */
button.df-btn {{
  background-color: {tile};
  background-image: none;
  border: 1px solid {edge};
  border-radius: 999px;
  color: {text};
  padding: 4px 10px;
  min-height: 28px;
  font-size: 11px;
  font-weight: 600;
  box-shadow: none;
}}
button.df-btn:hover {{ background-color: {tile2}; }}
button.df-btn.df-primary {{
  background-color: {paper};
  border-color: {paper};
  color: {ink};
  font-weight: 700;
}}
button.df-btn.df-danger {{
  border-color: rgba(217, 83, 90, 0.45);
  color: #D9535A;
}}
button.df-btn.df-active {{
  background-color: {paper};
  border-color: {paper};
  color: {ink};
  font-weight: 700;
}}

/* Subpage Header & Segmented Tabs */
button.df-backbtn {{
  background-color: {tile};
  background-image: none;
  border: 1px solid {edge};
  border-radius: 999px;
  color: {text};
  min-width: 58px;
  min-height: 27px;
  padding: 0 10px;
  font-size: 11px;
  font-weight: 600;
  box-shadow: none;
}}
button.df-backbtn:hover {{
  background-color: {tile2};
}}
.df-subtitle-h1 {{ font-size: 13px; font-weight: 700; color: {text}; }}
.df-subtitle-h2 {{ font-family: monospace; font-size: 9.5px; color: {muted}; }}

.df-tabbar {{
  background-color: {tile};
  border: 1px solid {edge};
  border-radius: 999px;
  padding: 3px;
}}
button.df-tab {{
  background: transparent;
  background-image: none;
  border: 1px solid transparent;
  border-radius: 999px;
  color: {muted};
  padding: 4px 10px;
  min-height: 24px;
  font-size: 11px;
  font-weight: 600;
  box-shadow: none;
}}
button.df-tab:hover {{ color: {text}; }}
button.df-tab.df-tab-on {{
  background-color: {paper};
  border-color: {paper};
  color: {ink};
  font-weight: 700;
}}

/* Grouped Tonal Cards in Subpages */
.df-sec-label {{
  font-family: monospace;
  font-size: 10px;
  font-weight: 600;
  color: {muted};
  margin-top: 2px;
}}
.df-group {{
  background-color: {tile};
  border: 1px solid {edge};
  border-radius: 14px;
  padding: 9px 11px;
}}
.df-val-accent {{ color: {mode_hex}; font-family: monospace; font-weight: 700; font-size: 11px; }}
.df-codebox {{
  background-color: {bg};
  border: 1px solid {edge};
  border-radius: 10px;
  padding: 7px 9px;
  font-family: monospace;
  font-size: 10px;
  color: {muted};
}}

/* Dropdowns & Popovers */
dropdown.df-dropdown > button {{
  background-color: {card};
  background-image: none;
  border: 1px solid {edge};
  border-radius: 10px;
  color: {text};
  padding: 3px 9px;
  min-height: 27px;
  font-size: 11px;
  box-shadow: none;
}}
dropdown.df-dropdown > button:hover {{ background-color: {tile2}; }}

popover.background > contents {{
  background-color: {card};
  border: 1px solid {edge};
  border-radius: 16px;
  padding: 5px;
  box-shadow: 0 16px 40px {shadow_rgba};
  color: {text};
}}
popover.background button {{
  background: transparent;
  background-image: none;
  border: none;
  border-radius: 10px;
  color: {text};
  padding: 6px 10px;
  font-size: 11.5px;
  font-weight: 600;
  box-shadow: none;
}}
popover.background button:hover {{
  background: {tile};
}}
popover.background button.df-pop-active {{
  background: {paper};
  color: {ink};
  font-weight: 700;
}}

/* Nothing OS 3.0 Stick-Focused Radial HUD (464 × 288) */
.df-rad-card {{
  background-color: {card};
  background-image: radial-gradient({dot_rgba} 0.9px, transparent 0.9px);
  background-size: 12px 12px;
  border-radius: 26px;
  border: 1px solid {edge};
  box-shadow: 0 24px 60px {shadow_rgba};
  padding: 16px 20px;
}}
button.df-rad-r1 {{
  background-color: {tile};
  background-image: none;
  border: 1px solid {edge};
  border-radius: 999px;
  color: {text};
  padding: 4px 14px;
  min-height: 28px;
  font-size: 11px;
  font-weight: 700;
  box-shadow: none;
}}
button.df-rad-r1:hover {{
  background-color: {tile2};
  border-color: rgba({mode_rgb}, 0.55);
}}
button.df-ps-btn {{
  background-color: {tile};
  background-image: none;
  border: 1px solid {edge};
  border-radius: 999px;
  color: {text};
  min-width: 42px;
  min-height: 42px;
  padding: 0;
  font-size: 9.5px;
  font-weight: 600;
  box-shadow: none;
}}
button.df-ps-btn:hover {{
  background-color: {tile2};
}}
button.df-ps-btn.df-ps-on {{
  background-color: {tile2};
  border-color: rgba({mode_rgb}, 0.65);
  color: {mode_hex};
}}
scale.df-vscale trough {{
  background-color: {edge};
  background-image: none;
  border-radius: 999px;
  min-width: 3px;
}}
scale.df-vscale highlight {{
  background-color: {paper};
  background-image: none;
  border-radius: 999px;
  min-width: 3px;
}}
scale.df-vscale slider {{
  background-color: {paper};
  background-image: none;
  border: 2px solid {card};
  border-radius: 999px;
  min-width: 13px;
  min-height: 13px;
  margin: 0 -5px;
  box-shadow: none;
}}
"#
    )
}

pub fn apply_css(
    provider: &CssProvider,
    light_theme: bool,
    surface_style: &str,
    ui_scale: &str,
    mode_rgb: &str,
    mode_hex: &str,
    led_hex: &str,
) {
    let css = build_css(
        light_theme,
        surface_style,
        ui_scale,
        mode_rgb,
        mode_hex,
        led_hex,
    );
    provider.load_from_data(&css);
}
