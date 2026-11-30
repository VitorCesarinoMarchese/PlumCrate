use egui::{
    Color32, CornerRadius, FontId, Mesh, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui,
    Vec2, epaint::Vertex, pos2, vec2,
};

use super::{ChromeColors, Icon, blend};

pub(crate) const PILL_RADIUS: u8 = 18;
pub(crate) const CARD_RADIUS: u8 = 10;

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
        let border = if response.has_focus() {
            Stroke::new(2.0, Color32::WHITE)
        } else if active {
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 115))
        } else if hovered {
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 110))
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
    pub shadow: Color32,
    pub ink: Color32,
}

pub(crate) fn paint_glossy_pill(
    painter: &egui::Painter,
    rect: Rect,
    style: GlossyPillStyle,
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

    let fill = if hovered && !pressed {
        blend(style.top, Color32::WHITE, if style.top.r() > 200 { 0.0 } else { 0.12 })
    } else if pressed {
        blend(style.bottom, Color32::BLACK, 0.06)
    } else {
        style.top
    };

    // Subtle 3D bottom pebble lip (1.5px lower edge) + smooth clean pill body on top.
    painter.rect_filled(pill, CornerRadius::same(radius), style.bottom);
    let body = Rect::from_min_max(pill.min, pos2(pill.right(), (pill.bottom() - 1.5).max(pill.top() + 2.0)));
    painter.rect_filled(body, CornerRadius::same(radius), fill);

    // Subtle border: barely-there rim when idle so the pill floats like Sims 4, crisp ring on hover/focus.
    let stroke = if focused {
        Stroke::new(1.8, blend(style.border, Color32::WHITE, 0.35))
    } else if hovered {
        Stroke::new(1.4, blend(style.border, Color32::from_rgb(56, 152, 240), 0.65))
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
    let font = FontId::proportional(13.0);
    let has_text = !label.is_empty();
    let icon_size = if has_text { 15.0 } else { 16.0 };
    let galley = has_text.then(|| ui.painter().layout_no_wrap(label.to_owned(), font.clone(), style.ink));
    let content_w = match (&icon, &galley) {
        (Some(_), Some(g)) => icon_size + 6.0 + g.size().x,
        (Some(_), None) => icon_size,
        (None, Some(g)) => g.size().x,
        (None, None) => 0.0,
    };
    let pad_x = if has_text { 14.0 } else { 10.0 };
    let width = (content_w + pad_x * 2.0).max(height + 2.0);
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());

    if ui.is_rect_visible(rect) {
        let pressed = response.is_pointer_button_down_on() && ui.is_enabled();
        let hovered = response.hovered() && ui.is_enabled();
        let dy = if pressed { 1.0 } else { 0.0 };
        let mut draw_style = style;
        if !ui.is_enabled() {
            draw_style.ink = Color32::from_rgba_unmultiplied(
                style.ink.r(),
                style.ink.g(),
                style.ink.b(),
                130,
            );
            draw_style.shadow = Color32::TRANSPARENT;
        }
        paint_glossy_pill(
            ui.painter(),
            rect,
            draw_style,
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
            ic.image(draw_style.ink, icon_size).paint_at(ui, icon_rect);
            cursor_x += icon_size + 6.0;
        }
        if let Some(g) = galley {
            let text_pos = pos2(cursor_x, cy - g.size().y * 0.5);
            ui.painter().galley(text_pos, g, draw_style.ink);
        }
    }

    response
}

pub(crate) fn header_pill_style(active: bool, colors: ChromeColors) -> GlossyPillStyle {
    if active {
        GlossyPillStyle {
            top: colors.tab_active,
            bottom: blend(colors.tab_active, Color32::BLACK, 0.16),
            border: Color32::TRANSPARENT,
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
                130,
            ),
            shadow: Color32::from_rgba_unmultiplied(2, 6, 18, 140),
            ink: colors.header_pill_text,
        }
    } else {
        GlossyPillStyle {
            top: Color32::WHITE,
            bottom: Color32::from_rgb(206, 218, 232),
            border: Color32::TRANSPARENT,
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
            bottom: blend(base, Color32::BLACK, if colors.dark { 0.20 } else { 0.14 }),
            border: stroke,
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
                Color32::from_rgba_unmultiplied(border.r(), border.g(), border.b(), 120)
            } else {
                Color32::from_rgba_unmultiplied(border.r(), border.g(), border.b(), 90)
            },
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
        shadow: Color32::from_rgba_unmultiplied(10, 32, 80, 110),
        ink: colors.primary_text,
    }
}

pub(crate) fn header_pill_button(
    ui: &mut Ui,
    icon: Option<Icon>,
    label: &str,
    active: bool,
    colors: ChromeColors,
) -> Response {
    glossy_pill_button(ui, icon, label, 32.0, header_pill_style(active, colors))
}
