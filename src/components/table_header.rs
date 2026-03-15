use eframe::egui;
use egui_extras::TableRow;
use super::table_state::{ColInfo, Palette};
use super::column::SortState;

#[derive(Default)]
pub struct HeaderResult {
    pub col_lefts:      Vec<f32>,
    pub last_col_right: f32,
    pub header_top:     f32,
    pub header_bottom:  f32,
    pub drag_started:   Option<usize>,
    pub drag_released:  bool,
    pub clicked:        Option<usize>,
}

pub fn draw(
    header: &mut TableRow<'_, '_>,
    ordered: &[ColInfo],
    drag_src: Option<usize>,
    sort: Option<SortState>,
    p: &Palette,
    table_id: egui::Id,
) -> HeaderResult {
    let mut r = HeaderResult::default();
    header.col(|ui| {
        let rect = ui.max_rect();
        r.header_top    = rect.top();
        r.header_bottom = rect.bottom();
        ui.painter().rect_filled(rect, 0.0, p.header_bg);
        ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], egui::Stroke::new(1.0, p.header_border));
    });
    for (vis_pos, info) in ordered.iter().enumerate() {
        header.col(|ui| {
            let rect = ui.max_rect();
            r.col_lefts.push(rect.left());
            if vis_pos == ordered.len() - 1 { r.last_col_right = rect.right(); }

            let is_dragged = drag_src == Some(vis_pos);
            let resp = ui.interact(rect, table_id.with(("col", vis_pos)), egui::Sense::click_and_drag());
            if resp.drag_started() { r.drag_started = Some(vis_pos); }
            if resp.drag_stopped() { r.drag_released = true; }
            if resp.clicked()      { r.clicked = Some(info.orig_idx); }

            if is_dragged        { ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing); }
            else if resp.hovered(){ ui.ctx().set_cursor_icon(egui::CursorIcon::Grab); }

            let bg = if is_dragged                         { p.header_down }
                     else if resp.hovered() || resp.dragged() { p.header_hover }
                     else                                   { p.header_bg };
            ui.painter().rect_filled(rect, 0.0, bg);
            ui.painter().line_segment([rect.left_bottom(),  rect.right_bottom()], egui::Stroke::new(1.0, p.header_border));
            ui.painter().line_segment([rect.right_top(),    rect.right_bottom()], egui::Stroke::new(1.0, p.header_border));

            let is_sorted  = sort.map_or(false, |s| s.column == info.orig_idx);
            let label_color = if is_sorted || is_dragged { p.accent } else { p.header_fg };
            ui.painter().text(rect.left_center() + egui::vec2(8.0, 0.0),
                egui::Align2::LEFT_CENTER, &info.header,
                egui::FontId::new(12.5, egui::FontFamily::Proportional), label_color);
            if is_sorted {
                let tri = if sort.unwrap().ascending { "▲" } else { "▼" };
                ui.painter().text(rect.right_center() + egui::vec2(-18.0, 0.0),
                    egui::Align2::LEFT_CENTER, tri,
                    egui::FontId::new(10.0, egui::FontFamily::Proportional), p.accent);
            }
        });
    }
    r
}
