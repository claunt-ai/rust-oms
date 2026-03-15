use eframe::egui;
use super::palette::*;

pub fn show(
    ctx: &egui::Context,
    items: &[(String, bool)],
    active_room: Option<usize>,
) -> Option<usize> {
    let mut to_open = None;
    egui::SidePanel::left("sidebar")
        .resizable(true)
        .default_width(200.0)
        .min_width(160.0)
        .frame(egui::Frame::none().fill(SIDEBAR_BG))
        .show(ctx, |ui| {
            // ── Section label ─────────────────────────────────────────────────
            ui.add_space(10.0);
            let w = ui.available_width();
            let (lr, _) = ui.allocate_exact_size(egui::vec2(w, 18.0), egui::Sense::hover());
            ui.painter().text(egui::pos2(lr.left() + 16.0, lr.center().y),
                egui::Align2::LEFT_CENTER, "WORKROOMS",
                egui::FontId::new(10.0, egui::FontFamily::Proportional), TEXT_DIM);
            ui.add_space(4.0);

            // ── Nav items ─────────────────────────────────────────────────────
            for (i, (name, is_open)) in items.iter().enumerate() {
                let is_active = active_room == Some(i);
                let w = ui.available_width();
                let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 34.0), egui::Sense::click());
                if is_active {
                    ui.painter().rect_filled(rect, 0.0, ACTIVE_BG);
                    ui.painter().rect_filled(
                        egui::Rect::from_min_size(rect.left_top(), egui::vec2(3.0, rect.height())),
                        0.0, ACCENT);
                } else if resp.hovered() {
                    ui.painter().rect_filled(rect, 0.0, HOVER_BG);
                }
                let tc = if is_active { TEXT_BRIGHT } else if *is_open { OPEN_TEXT } else { TEXT_MID };
                ui.painter().text(egui::pos2(rect.left() + 20.0, rect.center().y),
                    egui::Align2::LEFT_CENTER, name.as_str(),
                    egui::FontId::new(13.0, egui::FontFamily::Proportional), tc);
                if *is_open && !is_active {
                    ui.painter().circle_filled(egui::pos2(rect.right() - 14.0, rect.center().y), 3.0, OPEN_DOT);
                }
                if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
                if resp.clicked() { to_open = Some(i); }
            }

            // ── Footer ────────────────────────────────────────────────────────
            let rem = ui.available_height();
            if rem > 32.0 { ui.add_space(rem - 32.0); }
            let w = ui.available_width();
            let (foot, _) = ui.allocate_exact_size(egui::vec2(w, 32.0), egui::Sense::hover());
            ui.painter().line_segment([foot.left_top(), foot.right_top()], egui::Stroke::new(1.0, BORDER));
            ui.painter().text(egui::pos2(foot.left() + 14.0, foot.center().y),
                egui::Align2::LEFT_CENTER, "Ctrl+K  toggle sidebar",
                egui::FontId::new(10.0, egui::FontFamily::Proportional), TEXT_DIM);
        });
    to_open
}
