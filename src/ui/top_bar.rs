use eframe::egui;
use super::palette::*;

pub enum TopBarEvent { ToggleSidebar, DismissStatus }

pub fn show(ctx: &egui::Context, status_msg: Option<&str>) -> Option<TopBarEvent> {
    let mut event = None;
    egui::TopBottomPanel::top("top_bar")
        .exact_height(40.0)
        .frame(egui::Frame::none().fill(HEADER_BG).inner_margin(egui::Margin::symmetric(4.0, 4.0)))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if hamburger(ui).clicked() { event = Some(TopBarEvent::ToggleSidebar); }
                ui.add_space(8.0);
                ui.label(egui::RichText::new("TRADING PLATFORM").size(13.0).strong().color(TEXT_BRIGHT));
                if let Some(msg) = status_msg {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(egui::RichText::new("x").small().color(TEXT_MID)).frame(false)).clicked() {
                            event = Some(TopBarEvent::DismissStatus);
                        }
                        ui.label(egui::RichText::new(msg).small().color(TEXT_DIM));
                    });
                }
            });
            let r = ui.min_rect();
            ui.painter().line_segment([r.left_bottom(), r.right_bottom()], egui::Stroke::new(1.0, BORDER));
        });
    event
}

fn hamburger(ui: &mut egui::Ui) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(32.0, 32.0), egui::Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, 4.0, HOVER_BG);
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let (cx, cy) = (rect.center().x, rect.center().y);
    for dy in [-4.0_f32, 0.0, 4.0] {
        ui.painter().line_segment(
            [egui::pos2(cx - 6.0, cy + dy), egui::pos2(cx + 6.0, cy + dy)],
            egui::Stroke::new(1.5, TEXT_MID),
        );
    }
    resp
}
