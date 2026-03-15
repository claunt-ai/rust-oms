use eframe::egui;
use super::palette::*;

pub enum TabEvent { Activate(usize), Close(usize) }

pub fn show(ui: &mut egui::Ui, names: &[String], active: Option<usize>) -> Option<TabEvent> {
    let mut event = None;
    let tab_h = 36.0;
    let avail_w = ui.available_width();
    let (bar, _) = ui.allocate_exact_size(egui::vec2(avail_w, tab_h), egui::Sense::hover());
    ui.painter().rect_filled(bar, 0.0, HEADER_BG);
    ui.painter().line_segment([bar.left_bottom(), bar.right_bottom()], egui::Stroke::new(1.0, BORDER));

    let mut x = bar.left() + 4.0;
    for (pos, name) in names.iter().enumerate() {
        let is_active = active == Some(pos);
        let tab_w = name.len() as f32 * 7.2 + 40.0;
        let tr = egui::Rect::from_min_size(egui::pos2(x, bar.top()), egui::vec2(tab_w, tab_h));
        let tab_resp = ui.interact(tr, ui.id().with(("tab", pos)), egui::Sense::click());
        if is_active {
            ui.painter().rect_filled(tr, 0.0, BG);
            ui.painter().line_segment([tr.left_top(), tr.right_top()], egui::Stroke::new(2.0, ACCENT));
        } else if tab_resp.hovered() {
            ui.painter().rect_filled(tr, 0.0, HOVER_BG);
        }
        ui.painter().line_segment([tr.right_top(), tr.right_bottom()], egui::Stroke::new(1.0, BORDER));
        let tc = if is_active { TEXT_BRIGHT } else { TEXT_MID };
        ui.painter().text(egui::pos2(tr.left() + 10.0, tr.center().y),
            egui::Align2::LEFT_CENTER, name.as_str(),
            egui::FontId::new(12.0, egui::FontFamily::Proportional), tc);

        let cc = egui::pos2(tr.right() - 12.0, tr.center().y);
        let cr = egui::Rect::from_center_size(cc, egui::vec2(16.0, 16.0));
        let close_resp = ui.interact(cr, ui.id().with(("tab_x", pos)), egui::Sense::click());
        if close_resp.hovered() { ui.painter().circle_filled(cc, 7.0, HOVER_BG); }
        let xc = if close_resp.hovered() { TEXT_BRIGHT } else { TEXT_DIM };
        ui.painter().text(cc, egui::Align2::CENTER_CENTER, "x",
            egui::FontId::new(10.0, egui::FontFamily::Proportional), xc);

        if close_resp.clicked() {
            event = Some(TabEvent::Close(pos));
        } else if tab_resp.clicked() {
            event = Some(TabEvent::Activate(pos));
        }
        if tab_resp.hovered() || close_resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        x += tab_w;
    }
    event
}
