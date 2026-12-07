use egui::{Context, Id, ModalResponse, Response, Ui};

pub fn show<T>(
    ctx: &Context,
    id: &str,
    title: &str,
    content: impl FnOnce(&mut Ui) -> T,
) -> ModalResponse<T> {
    show_width(ctx, id, title, 460.0, content)
}

pub fn show_width<T>(
    ctx: &Context,
    id: &str,
    title: &str,
    width: f32,
    content: impl FnOnce(&mut Ui) -> T,
) -> ModalResponse<T> {
    let style = ctx.style_of(ctx.theme());
    let frame = egui::Frame::popup(&style)
        .fill(style.visuals.extreme_bg_color)
        .stroke(egui::Stroke::new(1.0, style.visuals.window_stroke.color))
        .corner_radius(14)
        .inner_margin(20);
    egui::Modal::new(Id::new((id, title)))
        .frame(frame)
        .show(ctx, |ui| {
            crate::ui::text_on_fill(ui, ui.visuals().extreme_bg_color);
            let modal_w = (ctx.content_rect().width() - 96.0).clamp(240.0, width);
            ui.set_width(modal_w);
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
            let colors = crate::ui::chrome_colors(ui);
            ui.allocate_ui_with_layout(
                egui::vec2(modal_w, 28.0),
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    let close_style =
                        crate::ui::sims_style::surface_pill_style(ui, false, colors);
                    let close_btn = crate::ui::sims_style::glossy_pill_named(
                        ui,
                        Some(crate::ui::Icon::Clear),
                        "",
                        "Close dialog",
                        26.0,
                        close_style,
                    )
                    .on_hover_text("Close");
                    if close_btn.clicked() {
                        ui.close();
                    }
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(title)
                                    .size(20.0)
                                    .strong()
                                    .color(ui.visuals().text_color()),
                            )
                            .truncate(),
                        );
                    });
                },
            );
            ui.add_space(4.0);
            ui.separator();
            ui.add_space(6.0);
            content(ui)
        })
}

pub fn body_height(ctx: &Context) -> f32 {
    (ctx.content_rect().height() - 220.0).clamp(120.0, 420.0)
}

fn footer_row<R>(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
    ui.add_space(12.0);
    ui.separator();
    ui.add_space(8.0);
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), 34.0),
        egui::Layout::right_to_left(egui::Align::Center),
        content,
    )
    .inner
}

pub fn actions(ui: &mut Ui, label: &str, enabled: bool) -> (Response, Response) {
    let colors = crate::ui::chrome_colors(ui);
    footer_row(ui, |ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let approve_style = crate::ui::sims_style::primary_pill_style(colors);
        let approve = ui
            .add_enabled_ui(enabled, |ui| {
                crate::ui::sims_style::glossy_pill_button(
                    ui,
                    None,
                    label,
                    34.0,
                    approve_style,
                )
            })
            .inner;
        approve.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label)
        });
        let cancel_style = crate::ui::sims_style::surface_pill_style(ui, false, colors);
        let cancel = crate::ui::sims_style::glossy_pill_button(
            ui,
            None,
            "Cancel",
            34.0,
            cancel_style,
        );
        cancel.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), "Cancel")
        });
        (approve, cancel)
    })
}

pub fn close(ui: &mut Ui) -> Response {
    let colors = crate::ui::chrome_colors(ui);
    footer_row(ui, |ui| {
        let close_style = crate::ui::sims_style::surface_pill_style(ui, false, colors);
        let btn = crate::ui::sims_style::glossy_pill_button(
            ui,
            None,
            "Close",
            34.0,
            close_style,
        );
        btn.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), "Close")
        });
        btn
    })
}

pub fn text_field(ui: &mut Ui, label: &str, value: &mut String) -> Response {
    let label = ui.label(label);
    let fill = ui.visuals().widgets.inactive.weak_bg_fill;
    ui.add_sized(
        [ui.available_width(), 36.0],
        egui::TextEdit::singleline(value)
            .text_color(crate::ui::readable_text(ui.visuals().text_color(), &[fill]))
            .background_color(fill)
            .margin(egui::vec2(10.0, 8.0)),
    ).labelled_by(label.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modal_keeps_close_button_inside_dialog_with_long_title_at_minimum_width() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        crate::ui::setup(&ctx);
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 480.0));
        let long_title =
            "Very long modal title that should truncate without pushing the close button offscreen";
        let mut output = None;
        for _ in 0..3 {
            let mut frame = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ui| {
                    show(ui.ctx(), "long-title-test", long_title, |ui| {
                        ui.label("Body");
                        close(ui);
                    });
                },
            );
            frame.textures_delta.clear();
            output = Some(frame);
        }
        let output = output.unwrap();
        let tree = output
            .platform_output
            .accesskit_update
            .expect("accesskit tree");
        let close_node = tree
            .nodes
            .iter()
            .find_map(|(_, node)| (node.label() == Some("Close dialog")).then_some(node))
            .expect("Close dialog button must be exposed");
        let bounds = close_node.bounds().expect("Close dialog bounds");
        let modal = ctx
            .read_response(egui::Id::new(("long-title-test", long_title)))
            .expect("modal rect")
            .rect;
        assert!(
            bounds.x1 <= f64::from(modal.right()) + 1.0
                && bounds.x0 >= f64::from(modal.left()) - 1.0,
            "Close dialog button must stay inside modal bounds: button={bounds:?}, modal={modal:?}"
        );
    }
}
