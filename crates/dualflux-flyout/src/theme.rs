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

/* Zone 4: Option F — Nothing OS 3.0 2×2 Architectural Micro-Tiles */
.df-ftile {{
  background-color: {tile};
  background-image: none;
  border: 1px solid {edge};
  border-radius: 14px;
  color: {muted};
  padding: 6px 10px 6px 7px;
  min-height: 44px;
  box-shadow: none;
}}
.df-ftile:hover {{
  border-color: rgba({mode_rgb}, 0.44);
  color: {text};
}}
.df-ftile.df-ftile-on {{
  background-color: {tile2};
  border-color: rgba({mode_rgb}, 0.58);
  color: {text};
}}
.df-ftile-badge {{
  background-color: {card};
  border: 1px solid {edge};
  border-radius: 9px;
  min-width: 28px;
  min-height: 28px;
}}
.df-ftile.df-ftile-on .df-ftile-badge {{
  background-color: {paper};
  border-color: {paper};
}}
.df-ftile.df-ftile-nav .df-ftile-badge {{
  background-color: {tile2};
  border-color: {edge};
}}
.df-ftile-lbl {{
  font-size: 11px;
  font-weight: 700;
  color: {muted};
}}
.df-ftile.df-ftile-on .df-ftile-lbl,
.df-ftile.df-ftile-nav .df-ftile-lbl {{
  color: {text};
}}
.df-ftile-sub {{
  font-family: monospace;
  font-size: 9px;
  font-weight: 700;
  color: {dim};
}}
.df-ftile.df-ftile-on .df-ftile-sub {{
  color: {mode_hex};
}}
.df-ftile-dot {{
  background-color: {edge};
  border-radius: 999px;
  min-width: 5px;
  min-height: 5px;
}}
.df-ftile.df-ftile-on .df-ftile-dot {{
  background-color: {mode_hex};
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

/* Restrained Mineral Glass Transparent Floating Radial HUD (760 × 456, ZERO outer card!) */
.df-rad-root {{
  background-color: transparent;
  background-image: none;
  border: none;
  box-shadow: none;
  padding: 10px 10px;
}}
.df-rad-slider-pill {{
  background-color: rgba(15, 17, 23, 0.88);
  border: 1px solid rgba(255, 255, 255, 0.13);
  border-radius: 999px;
  padding: 16px 12px;
  box-shadow: 0 10px 28px rgba(0, 0, 0, 0.42);
}}
.df-rad-sl-val {{
  font-family: monospace;
  font-size: 12px;
  font-weight: 700;
  color: rgba(238, 240, 245, 0.90);
}}
button.df-rad-r1 {{
  background-color: rgba(15, 17, 23, 0.88);
  background-image: none;
  border: 1px solid rgba(255, 255, 255, 0.15);
  border-radius: 999px;
  color: #E8EBF2;
  padding: 7px 18px;
  min-height: 36px;
  font-size: 13px;
  font-weight: 700;
  box-shadow: 0 8px 22px rgba(0, 0, 0, 0.40);
}}
button.df-rad-r1:hover {{
  border-color: rgba(207, 162, 94, 0.58);
}}
.df-rad-r1-cap {{
  background-color: rgba(207, 162, 94, 0.18);
  border: 1px solid rgba(207, 162, 94, 0.38);
  border-radius: 6px;
  color: #D8B377;
  font-family: monospace;
  font-size: 11px;
  font-weight: 800;
  padding: 1px 6px;
}}
button.df-ps-btn {{
  background-color: rgba(15, 17, 23, 0.88);
  background-image: none;
  border: 1px solid rgba(255, 255, 255, 0.15);
  border-radius: 999px;
  color: #E8EBF2;
  min-width: 62px;
  min-height: 62px;
  padding: 0;
  font-size: 11px;
  font-weight: 700;
  box-shadow: 0 8px 20px rgba(0, 0, 0, 0.42);
}}
button.df-ps-btn:hover {{
  border-color: rgba(255, 255, 255, 0.28);
}}
.df-ps-sym-tri {{ color: #58B98B; font-size: 16px; font-weight: 800; }}
.df-ps-sym-sq  {{ color: #7B9BE6; font-size: 16px; font-weight: 800; }}
.df-ps-sym-cir {{ color: #CF748E; font-size: 16px; font-weight: 800; }}
.df-ps-sym-x   {{ color: #9B8EE0; font-size: 16px; font-weight: 800; }}
.df-ps-lbl     {{ color: rgba(238, 240, 246, 0.90); font-size: 11px; font-weight: 600; }}
button.df-ps-btn.df-ps-tri.df-ps-on {{
  background-color: rgba(47, 107, 81, 0.86);
  border-color: rgba(88, 185, 139, 0.85);
}}
button.df-ps-btn.df-ps-sq.df-ps-on {{
  background-color: rgba(59, 83, 138, 0.86);
  border-color: rgba(123, 155, 230, 0.85);
}}
button.df-ps-btn.df-ps-on .df-ps-sym-tri,
button.df-ps-btn.df-ps-on .df-ps-sym-sq {{
  color: #F5F7FB;
}}
.df-rad-batt-pill {{
  background-color: rgba(15, 17, 23, 0.88);
  border: 1px solid rgba(255, 255, 255, 0.13);
  border-radius: 999px;
  padding: 6px 14px;
  box-shadow: 0 8px 20px rgba(0, 0, 0, 0.40);
}}
.df-rad-batt-txt {{
  font-family: monospace;
  font-size: 12.5px;
  font-weight: 700;
  color: #E5E8F0;
}}
scale.df-vscale trough {{
  background-color: rgba(255, 255, 255, 0.14);
  background-image: none;
  border-radius: 999px;
  min-width: 8px;
}}
scale.df-vscale highlight {{
  background-color: {mode_hex};
  background-image: none;
  border-radius: 999px;
  min-width: 8px;
}}
scale.df-vscale slider {{
  background-color: #ECEBE6;
  background-image: none;
  border: 2px solid {mode_hex};
  border-radius: 999px;
  min-width: 18px;
  min-height: 18px;
  margin: 0 -5px;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.45);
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
