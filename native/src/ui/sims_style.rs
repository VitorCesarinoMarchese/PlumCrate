use egui::{
    Color32, CornerRadius, FontId, Mesh, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui,
    Vec2, epaint::Vertex, pos2, vec2,
};

use super::{ChromeColors, Icon, blend, readable_text};

pub(crate) const PILL_RADIUS: u8 = 18;
pub(crate) const CARD_RADIUS: u8 = 10;

pub(crate) fn relative_luminance(color: Color32) -> f32 {
    let channels = [color.r(), color.g(), color.b()].map(|value| {
        let value = f32::from(value) / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    });
    channels[0] * 0.2126 + channels[1] * 0.7152 + channels[2] * 0.0722
}

pub(crate) fn paint_horizontal_gradient(
    painter: &egui::Painter,
    rect: Rect,
    left: Color32,
    right: Color32,
) {
    let mut mesh = Mesh::default();
    let white_uv = egui::epaint::WHITE_UV;
    mesh.vertices.push(Vertex { pos: rect.left_top(), uv: white_uv, color: left });
    mesh.vertices.push(Vertex { pos: rect.right_top(), uv: white_uv, color: right });
    mesh.vertices.push(Vertex { pos: rect.right_bottom(), uv: white_uv, color: right });
    mesh.vertices.push(Vertex { pos: rect.left_bottom(), uv: white_uv, color: left });
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(mesh));
}

pub(crate) fn paint_header_backdrop(
    painter: &egui::Painter,
    rect: Rect,
    colors: ChromeColors,
    is_custom: bool,
) {
    if !is_custom {
        paint_horizontal_gradient(painter, rect, colors.rail, colors.header_end);
    } else {
        // Preserve base custom surface fill while adding subtle accent sheen so custom themes keep Sims 4 depth.
        let right_tint = Color32::from_rgba_unmultiplied(
            colors.tab_active.r(),
            colors.tab_active.g(),
            colors.tab_active.b(),
            if colors.dark { 42 } else { 28 },
        );
        paint_horizontal_gradient(painter, rect, Color32::TRANSPARENT, right_tint);
    }

    // Sims 4 main-menu diagonal spotlight beams (in Light, Dark, and Custom).
    let beam_color = if is_custom {
        Color32::from_rgba_unmultiplied(
            colors.tab_active.r(),
            colors.tab_active.g(),
            colors.tab_active.b(),
            if colors.dark { 28 } else { 22 },
        )
    } else if colors.dark {
        Color32::from_rgba_unmultiplied(128, 186, 255, 18)
    } else {
        Color32::from_rgba_unmultiplied(185, 226, 255, 30)
    };
    let cx = rect.center().x;
    let beam = vec![
        pos2(cx - 190.0, rect.top()),
        pos2(cx - 20.0, rect.top()),
        pos2(cx + 45.0, rect.bottom()),
        pos2(cx - 135.0, rect.bottom()),
    ];
    painter.add(Shape::convex_polygon(beam, beam_color, Stroke::NONE));
    let beam2 = vec![
        pos2(cx + 40.0, rect.top()),
        pos2(cx + 150.0, rect.top()),
        pos2(cx + 205.0, rect.bottom()),
        pos2(cx + 95.0, rect.bottom()),
    ];
    painter.add(Shape::convex_polygon(beam2, beam_color, Stroke::NONE));

    // Crisp bottom accent rule separating header from canvas.
    let rule = if is_custom {
        colors.header_end
    } else if colors.dark {
        Color32::from_rgb(56, 94, 166)
    } else {
        Color32::from_rgb(92, 166, 240)
    };
    painter.line_segment(
        [
            pos2(rect.left(), rect.bottom() - 0.5),
            pos2(rect.right(), rect.bottom() - 0.5),
        ],
        Stroke::new(1.5, rule),
    );
}

pub(crate) fn skewed_tab(
    ui: &mut Ui,
    icon: Icon,
    label: &str,
    active: bool,
    compact: bool,
    colors: ChromeColors,
) -> Response {
    let upper = label.to_ascii_uppercase();
    let font = FontId::proportional(if compact { 12.5 } else { 13.5 });
    let galley = ui
        .painter()
        .layout_no_wrap(upper.clone(), font.clone(), Color32::WHITE);
    let skew = if compact { 6.0 } else { 8.0 };
    let icon_size = if compact { 15.0 } else { 16.0 };
    let pad_x = if compact { 12.0 } else { 14.0 };
    let width = galley.size().x + icon_size + 7.0 + pad_x * 2.0 + skew;
    let height = if compact { 32.0 } else { 36.0 };

    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered();
        let pressed = response.is_pointer_button_down_on();
        let fill = if active {
            colors.tab_active
        } else if hovered {
            colors.tab_hover
        } else {
            colors.tab_inactive
        };
        let ink = if active {
            colors.tab_active_text
        } else {
            colors.tab_inactive_text
        };

        let poly = |r: Rect, dy: f32| {
            vec![
                pos2(r.left() + skew, r.top() + dy),
                pos2(r.right(), r.top() + dy),
                pos2(r.right() - skew, r.bottom() + dy),
                pos2(r.left(), r.bottom() + dy),
            ]
        };

        if (active || hovered) && !pressed {
            ui.painter().add(Shape::convex_polygon(
                poly(rect, 2.0),
                Color32::from_rgba_unmultiplied(6, 18, 48, if active { 68 } else { 36 }),
                Stroke::NONE,
            ));
        }

        let dy = if pressed { 1.0 } else { 0.0 };
        let focus_color = readable_text(ink, &[fill, colors.rail]);
        let border = if response.has_focus() {
            Stroke::new(2.0, focus_color)
        } else if active {
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 115))
        } else if hovered {
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(ink.r(), ink.g(), ink.b(), 140))
        } else {
            Stroke::NONE
        };
        ui.painter()
            .add(Shape::convex_polygon(poly(rect, dy), fill, border));

        let content_width = icon_size + 7.0 + galley.size().x;
        let start_x = rect.center().x - content_width * 0.5;
        let icon_rect = Rect::from_center_size(
            pos2(start_x + icon_size * 0.5, rect.center().y + dy),
            Vec2::splat(icon_size),
        );
        icon.image(ink, icon_size).paint_at(ui, icon_rect);
        let text_pos = pos2(
            start_x + icon_size + 7.0,
            rect.center().y - galley.size().y * 0.5 + dy,
        );
        let painted_galley = ui.painter().layout_no_wrap(upper, font, ink);
        ui.painter().galley(text_pos, painted_galley, ink);
    }

    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Button, ui.is_enabled(), active, label)
    });
    response
}

pub(crate) fn section_banner(ui: &mut Ui, title: &str, meta: Option<&str>, colors: ChromeColors) {
    let height = 30.0;
    let (rect, _) =
        ui.allocate_exact_size(vec2(ui.available_width().max(120.0), height), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    ui.painter()
        .rect_filled(rect, CornerRadius::same(6), colors.banner_left);
    let inner = rect.shrink(1.0);
    paint_horizontal_gradient(ui.painter(), inner, colors.banner_left, colors.banner_right);
    // Subtle glossy upper sheen.
    let highlight = Rect::from_min_max(
        inner.left_top(),
        pos2(inner.right(), inner.top() + inner.height() * 0.42),
    );
    ui.painter().rect_filled(
        highlight,
        CornerRadius { nw: 5, ne: 5, sw: 0, se: 0 },
        Color32::from_rgba_unmultiplied(255, 255, 255, if colors.dark { 10 } else { 20 }),
    );
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(
            1.0,
            Color32::from_rgba_unmultiplied(255, 255, 255, if colors.dark { 22 } else { 48 }),
        ),
        StrokeKind::Inside,
    );

    let text = match meta {
        Some(m) if !m.is_empty() => {
            format!("{}  ·  {}", title.to_ascii_uppercase(), m.to_ascii_uppercase())
        }
        _ => title.to_ascii_uppercase(),
    };
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        text,
        FontId::proportional(13.0),
        colors.banner_text,
    );
}

pub(crate) fn paint_card_surface(
    painter: &egui::Painter,
    rect: Rect,
    fill: Color32,
    stroke: Stroke,
    shadow_color: Color32,
) {
    let shadow = egui::Shadow {
        offset: [0, 3],
        blur: 10,
        spread: 0,
        color: shadow_color,
    };
    painter.add(shadow.as_shape(rect, CornerRadius::same(CARD_RADIUS)));
    painter.rect(
        rect,
        CornerRadius::same(CARD_RADIUS),
        fill,
        stroke,
        StrokeKind::Inside,
    );
}

pub(crate) fn paint_no_preview_backdrop(
    painter: &egui::Painter,
    rect: Rect,
    colors: ChromeColors,
    border: Color32,
) {
    painter.rect_filled(
        rect,
        CornerRadius { nw: 8, ne: 8, sw: 0, se: 0 },
        colors.preview_bg,
    );
    // Subtle Sims diamond/plumbob geometric motif in the background.
    if rect.width() >= 96.0 && rect.height() >= 64.0 {
        let cx = rect.center().x;
        let cy = rect.center().y;
        let diamond = vec![
            pos2(cx, cy - 22.0),
            pos2(cx + 13.0, cy),
            pos2(cx, cy + 22.0),
            pos2(cx - 13.0, cy),
        ];
        painter.add(Shape::convex_polygon(
            diamond,
            colors.preview_pattern,
            Stroke::NONE,
        ));
    }
    painter.line_segment(
        [pos2(rect.left(), rect.bottom()), pos2(rect.right(), rect.bottom())],
        Stroke::new(1.0, border),
    );
}

#[derive(Clone, Copy)]
pub(crate) struct GlossyPillStyle {
    pub top: Color32,
    pub bottom: Color32,
    pub border: Color32,
    pub accent: Color32,
    pub shadow: Color32,
    pub ink: Color32,
}

pub(crate) fn pill_fill(style: GlossyPillStyle, hovered: bool, pressed: bool) -> Color32 {
    if pressed {
        blend(style.bottom, Color32::BLACK, 0.06)
    } else if hovered {
        if relative_luminance(style.top) > 0.72 {
            blend(style.top, style.accent, 0.08)
        } else if relative_luminance(style.ink) > 0.5 {
            blend(style.top, Color32::BLACK, 0.10)
        } else {
            blend(style.top, Color32::WHITE, 0.10)
        }
    } else {
        style.top
    }
}

pub(crate) fn paint_glossy_pill(
    painter: &egui::Painter,
    rect: Rect,
    style: GlossyPillStyle,
    hovered: bool,
    pressed: bool,
    focused: bool,
) {
    let fill = pill_fill(style, hovered, pressed);
    paint_glossy_pill_with_fill(painter, rect, style, fill, hovered, pressed, focused);
}

fn paint_glossy_pill_with_fill(
    painter: &egui::Painter,
    rect: Rect,
    style: GlossyPillStyle,
    fill: Color32,
    hovered: bool,
    pressed: bool,
    focused: bool,
) {
    let radius = (rect.height() * 0.5).round().min(PILL_RADIUS as f32) as u8;
    let dy = if pressed { 1.5 } else { 0.0 };
    let pill = rect.translate(vec2(0.0, dy));

    // Real GPU-blurred Sims 4 floating drop shadow underneath the pill.
    if style.shadow.a() > 0 {
        let shadow = if pressed {
            egui::Shadow {
                offset: [0, 1],
                blur: 3,
                spread: 0,
                color: Color32::from_rgba_unmultiplied(
                    style.shadow.r(),
                    style.shadow.g(),
                    style.shadow.b(),
                    style.shadow.a() / 2,
                ),
            }
        } else if hovered {
            egui::Shadow {
                offset: [0, 4],
                blur: 9,
                spread: 0,
                color: style.shadow,
            }
        } else {
            egui::Shadow {
                offset: [0, 3],
                blur: 7,
                spread: 0,
                color: style.shadow,
            }
        };
        painter.add(shadow.as_shape(pill, CornerRadius::same(radius)));
    }

    // Subtle 3D bottom pebble lip (1.5px lower edge) + smooth clean pill body on top.
    painter.rect_filled(pill, CornerRadius::same(radius), style.bottom);
    let body = Rect::from_min_max(pill.min, pos2(pill.right(), (pill.bottom() - 1.5).max(pill.top() + 2.0)));
    painter.rect_filled(body, CornerRadius::same(radius), fill);

    // Subtle border: gentle rim when idle so the pill floats like Sims 4, high-contrast ring on hover/focus.
    let stroke = if focused {
        Stroke::new(2.0, readable_text(style.accent, &[fill]))
    } else if hovered {
        Stroke::new(1.4, blend(style.border, style.accent, 0.65))
    } else if style.border.a() > 0 {
        Stroke::new(1.0, style.border)
    } else {
        Stroke::NONE
    };
    if stroke != Stroke::NONE {
        painter.rect_stroke(pill, CornerRadius::same(radius), stroke, StrokeKind::Inside);
    }
}

pub(crate) fn glossy_pill_button(
    ui: &mut Ui,
    icon: Option<Icon>,
    label: &str,
    height: f32,
    style: GlossyPillStyle,
) -> Response {
    glossy_pill_inner(ui, icon, label, None, None, height, style)
}

pub(crate) fn glossy_pill_named(
    ui: &mut Ui,
    icon: Option<Icon>,
    label: &str,
    accessible_name: &str,
    height: f32,
    style: GlossyPillStyle,
) -> Response {
    glossy_pill_inner(ui, icon, label, Some(accessible_name), None, height, style)
}

pub(crate) fn glossy_toggle_pill(
    ui: &mut Ui,
    icon: Option<Icon>,
    label: &str,
    accessible_name: Option<&str>,
    selected: bool,
    height: f32,
    style: GlossyPillStyle,
) -> Response {
    glossy_pill_inner(ui, icon, label, accessible_name, Some(selected), height, style)
}

fn glossy_pill_inner(
    ui: &mut Ui,
    icon: Option<Icon>,
    label: &str,
    accessible_name: Option<&str>,
    selected: Option<bool>,
    height: f32,
    style: GlossyPillStyle,
) -> Response {
    let font = FontId::proportional(13.0);
    let has_text = !label.is_empty();
    let icon_size = if has_text { 15.0 } else { 16.0 };
    let enabled = ui.is_enabled();
    let measure_galley = has_text.then(|| ui.painter().layout_no_wrap(label.to_owned(), font.clone(), style.ink));
    let content_w = match (&icon, &measure_galley) {
        (Some(_), Some(g)) => icon_size + 6.0 + g.size().x,
        (Some(_), None) => icon_size,
        (None, Some(g)) => g.size().x,
        (None, None) => 0.0,
    };
    let pad_x = if has_text { 14.0 } else { 10.0 };
    let width = (content_w + pad_x * 2.0).max(height + 2.0);
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());

    if ui.is_rect_visible(rect) {
        let pressed = response.is_pointer_button_down_on() && enabled;
        let hovered = response.hovered() && enabled;
        let painted_fill = pill_fill(style, hovered, pressed);
        let draw_ink = if enabled {
            readable_text(style.ink, &[painted_fill])
        } else {
            blend(style.ink, painted_fill, 0.40)
        };
        let dy = if pressed { 1.0 } else { 0.0 };
        let mut draw_style = style;
        draw_style.ink = draw_ink;
        if !enabled {
            draw_style.shadow = Color32::TRANSPARENT;
        }
        paint_glossy_pill_with_fill(
            ui.painter(),
            rect,
            draw_style,
            painted_fill,
            hovered,
            pressed,
            response.has_focus(),
        );

        let start_x = rect.center().x - content_w * 0.5;
        let cy = rect.center().y + dy;
        let mut cursor_x = start_x;
        if let Some(ic) = icon {
            let icon_rect = Rect::from_center_size(
                pos2(cursor_x + icon_size * 0.5, cy),
                Vec2::splat(icon_size),
            );
            ic.image(draw_ink, icon_size).paint_at(ui, icon_rect);
            cursor_x += icon_size + 6.0;
        }
        if has_text {
            let galley = ui.painter().layout_no_wrap(label.to_owned(), font, draw_ink);
            let text_pos = pos2(cursor_x, cy - galley.size().y * 0.5);
            ui.painter().galley(text_pos, galley, draw_ink);
        }
    }

    let a11y_label = accessible_name.unwrap_or(label);
    if !a11y_label.is_empty() {
        response.widget_info(|| match selected {
            Some(is_selected) => {
                egui::WidgetInfo::selected(egui::WidgetType::Button, enabled, is_selected, a11y_label)
            }
            None => egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, a11y_label),
        });
    }

    response
}

pub(crate) fn header_pill_style(active: bool, colors: ChromeColors) -> GlossyPillStyle {
    if active {
        GlossyPillStyle {
            top: colors.tab_active,
            bottom: blend(colors.tab_active, Color32::BLACK, 0.16),
            border: Color32::TRANSPARENT,
            accent: colors.primary,
            shadow: Color32::from_rgba_unmultiplied(6, 18, 46, 115),
            ink: colors.tab_active_text,
        }
    } else if colors.dark {
        GlossyPillStyle {
            top: colors.header_pill,
            bottom: blend(colors.header_pill, Color32::BLACK, 0.24),
            border: Color32::from_rgba_unmultiplied(
                colors.header_pill_border.r(),
                colors.header_pill_border.g(),
                colors.header_pill_border.b(),
                185,
            ),
            accent: colors.primary,
            shadow: Color32::from_rgba_unmultiplied(2, 6, 18, 140),
            ink: colors.header_pill_text,
        }
    } else {
        GlossyPillStyle {
            top: colors.header_pill,
            bottom: blend(colors.header_pill, Color32::BLACK, 0.12),
            border: Color32::from_rgba_unmultiplied(
                colors.header_pill_border.r(),
                colors.header_pill_border.g(),
                colors.header_pill_border.b(),
                110,
            ),
            accent: colors.primary,
            shadow: Color32::from_rgba_unmultiplied(8, 26, 68, 108),
            ink: colors.header_pill_text,
        }
    }
}

pub(crate) fn surface_pill_style(ui: &Ui, selected: bool, colors: ChromeColors) -> GlossyPillStyle {
    if selected {
        let base = ui.visuals().selection.bg_fill;
        let stroke = ui.visuals().selection.stroke.color;
        GlossyPillStyle {
            top: base,
            bottom: blend(base, Color32::BLACK, if colors.dark { 0.16 } else { 0.08 }),
            border: stroke,
            accent: colors.primary,
            shadow: if colors.dark {
                Color32::from_rgba_unmultiplied(0, 0, 0, 128)
            } else {
                Color32::from_rgba_unmultiplied(16, 48, 86, 86)
            },
            ink: stroke,
        }
    } else {
        let base = ui.visuals().widgets.inactive.weak_bg_fill;
        let border = ui.visuals().widgets.inactive.bg_stroke.color;
        let ink = ui.visuals().widgets.inactive.fg_stroke.color;
        GlossyPillStyle {
            top: base,
            bottom: blend(base, Color32::BLACK, if colors.dark { 0.24 } else { 0.11 }),
            border: if colors.dark {
                Color32::from_rgba_unmultiplied(border.r(), border.g(), border.b(), 150)
            } else {
                Color32::from_rgba_unmultiplied(border.r(), border.g(), border.b(), 90)
            },
            accent: colors.primary,
            shadow: if colors.dark {
                Color32::from_rgba_unmultiplied(0, 0, 0, 130)
            } else {
                Color32::from_rgba_unmultiplied(16, 44, 88, 84)
            },
            ink,
        }
    }
}

pub(crate) fn primary_pill_style(colors: ChromeColors) -> GlossyPillStyle {
    GlossyPillStyle {
        top: colors.primary,
        bottom: blend(colors.primary, Color32::BLACK, 0.20),
        border: Color32::TRANSPARENT,
        accent: colors.primary,
        shadow: Color32::from_rgba_unmultiplied(10, 32, 80, 110),
        ink: colors.primary_text,
    }
}

pub(crate) fn header_pill_button(
    ui: &mut Ui,
    icon: Option<Icon>,
    label: &str,
    accessible_name: &str,
    active: Option<bool>,
    colors: ChromeColors,
) -> Response {
    glossy_pill_inner(
        ui,
        icon,
        label,
        Some(accessible_name),
        active,
        32.0,
        header_pill_style(active.unwrap_or(false), colors),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{CustomTheme, Settings, Theme};
    use crate::ui::{apply_settings_theme, chrome_colors, setup};

    fn composite_over(fg: Color32, bg: Color32) -> Color32 {
        let a = f32::from(fg.a()) / 255.0;
        Color32::from_rgb(
            (f32::from(fg.r()) * a + f32::from(bg.r()) * (1.0 - a)).round() as u8,
            (f32::from(fg.g()) * a + f32::from(bg.g()) * (1.0 - a)).round() as u8,
            (f32::from(fg.b()) * a + f32::from(bg.b()) * (1.0 - a)).round() as u8,
        )
    }

    fn contrast_ratio(a: Color32, b: Color32) -> f32 {
        let la = relative_luminance(a);
        let lb = relative_luminance(b);
        (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
    }

    #[test]
    fn builtin_chrome_pairs_meet_wcag_aa_contrast() {
        for (name, mode) in [("light", Theme::Light), ("dark", Theme::Dark)] {
            let ctx = egui::Context::default();
            setup(&ctx);
            apply_settings_theme(&ctx, &Settings { theme: mode, ..Default::default() });
            let mut captured = None;
            let mut pills = Vec::new();
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let c = chrome_colors(ui);
                pills.push(("primary", primary_pill_style(c)));
                pills.push(("header_idle", header_pill_style(false, c)));
                pills.push(("header_active", header_pill_style(true, c)));
                pills.push(("surface_idle", surface_pill_style(ui, false, c)));
                pills.push(("surface_selected", surface_pill_style(ui, true, c)));
                captured = Some(c);
            });
            output.textures_delta.clear();
            let c = captured.unwrap();

            for (kind, style) in pills {
                for (state, hovered, pressed) in [
                    ("idle", false, false),
                    ("hover", true, false),
                    ("pressed", true, true),
                ] {
                    let fill = pill_fill(style, hovered, pressed);
                    let ink = readable_text(style.ink, &[fill]);
                    assert!(
                        contrast_ratio(ink, fill) >= 4.5,
                        "{kind} ({state}) contrast too low in {name}: {:.2}",
                        contrast_ratio(ink, fill)
                    );
                    assert!(
                        contrast_ratio(style.ink, fill) >= 4.5,
                        "{kind} ({state}) requested ink contrast too low in {name}: {:.2}",
                        contrast_ratio(style.ink, fill)
                    );
                }
            }
            for bg in [c.rail, c.header_end] {
                for overlay in [c.tab_inactive, c.tab_hover] {
                    let actual = composite_over(overlay, bg);
                    assert!(
                        contrast_ratio(c.tab_inactive_text, actual) >= 4.5,
                        "inactive/hover tab contrast too low in {name}: {:.2}",
                        contrast_ratio(c.tab_inactive_text, actual)
                    );
                }
            }
            for banner_bg in [c.banner_left, c.banner_right] {
                assert!(
                    contrast_ratio(c.banner_text, banner_bg) >= 4.5,
                    "banner contrast too low in {name}: {:.2}",
                    contrast_ratio(c.banner_text, banner_bg)
                );
            }
        }
    }

    #[test]
    fn custom_light_header_pill_uses_palette_fill_not_hardcoded_white() {
        let theme = CustomTheme::parse(r##"{"name":"Tinted","light":{"accent":"#3B5998","background":"#E6ECF2","surface":"#DCE6F0","text":"#152238","mutedText":"#45576F","border":"#9CB2C9"},"dark":{"accent":"#8BB3F4","background":"#181E29","surface":"#222A38","text":"#EDF2FA","mutedText":"#AAB8CC","border":"#495A75"}}"##).unwrap();
        let ctx = egui::Context::default();
        setup(&ctx);
        apply_settings_theme(
            &ctx,
            &Settings {
                theme: Theme::Light,
                active_custom_theme: Some(theme.name.clone()),
                custom_themes: vec![theme],
                ..Default::default()
            },
        );
        let mut pill = None;
        let mut colors = None;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let c = chrome_colors(ui);
            pill = Some(header_pill_style(false, c));
            colors = Some(c);
        });
        output.textures_delta.clear();
        let pill = pill.unwrap();
        let colors = colors.unwrap();
        assert_eq!(pill.top, colors.header_pill);
        assert_ne!(pill.top, Color32::WHITE);
        assert!(contrast_ratio(pill.ink, pill.top) >= 4.5);

        // Even when a custom palette's requested ink flips luminance when resolved,
        // the painted hover fill stays the one ink was resolved against.
        let crossing = GlossyPillStyle {
            top: Color32::from_rgb(76, 96, 132),
            bottom: Color32::from_rgb(56, 72, 102),
            border: Color32::from_rgb(120, 140, 170),
            accent: Color32::from_rgb(130, 170, 240),
            shadow: Color32::TRANSPARENT,
            ink: Color32::from_rgb(80, 90, 110),
        };
        let hover_fill = pill_fill(crossing, true, false);
        let resolved_ink = readable_text(crossing.ink, &[hover_fill]);
        assert!(contrast_ratio(resolved_ink, hover_fill) >= 4.5);
    }

    #[test]
    fn glossy_pill_supports_keyboard_focus_and_enter_activation() {
        let ctx = egui::Context::default();
        setup(&ctx);
        let run = |events: Vec<egui::Event>| {
            let mut result = None;
            let mut output = ctx.run_ui(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    let c = chrome_colors(ui);
                    let resp = glossy_pill_button(ui, None, "Action", 34.0, surface_pill_style(ui, false, c));
                    result = Some((resp.id, resp.clicked()));
                },
            );
            output.textures_delta.clear();
            result.unwrap()
        };
        let (pill_id, _) = run(vec![]);
        ctx.memory_mut(|m| m.request_focus(pill_id));
        run(vec![]);
        assert!(ctx.memory(|m| m.has_focus(pill_id)));
        let (_, clicked) = run(vec![egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }]);
        assert!(clicked, "Enter key must activate a focused glossy pill button");
    }
}
