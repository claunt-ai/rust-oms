use eframe::egui;
use egui_extras::TableBody;
use super::cell::Row;
use super::table_state::{ColInfo, Palette};

pub fn draw_filter(body: &mut TableBody<'_>, ordered: &[ColInfo], filters: &mut Vec<String>, p: &Palette) {
    body.row(28.0, |mut row| {
        row.col(|ui| { ui.painter().rect_filled(ui.max_rect(), 0.0, p.filter_bg); });
        for info in ordered.iter() {
            row.col(|ui| {
                let rect = ui.max_rect();
                ui.painter().rect_filled(rect, 0.0, p.filter_bg);
                ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], egui::Stroke::new(1.0, p.filter_border));
                ui.allocate_ui_at_rect(rect.shrink2(egui::vec2(6.0, 5.0)), |ui| {
                    ui.style_mut().visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, p.filter_border);
                    ui.style_mut().visuals.widgets.hovered.bg_stroke  = egui::Stroke::new(1.0, p.accent);
                    ui.style_mut().visuals.widgets.active.bg_stroke   = egui::Stroke::new(1.5, p.accent);
                    ui.add(egui::TextEdit::singleline(&mut filters[info.orig_idx])
                        .hint_text("Search...").desired_width(f32::INFINITY)
                        .font(egui::TextStyle::Small).text_color(p.filter_fg));
                });
            });
        }
    });
}

pub fn draw_rows(body: &mut TableBody<'_>, rows: &[Row], ordered: &[ColInfo], p: &Palette) {
    for (row_num, row) in rows.iter().enumerate() {
        let bg = if row_num % 2 == 0 { p.row_even } else { p.row_odd };
        body.row(20.0, |mut row_ui| {
            row_ui.col(|ui| {
                ui.painter().rect_filled(ui.max_rect(), 0.0, bg);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add(egui::Label::new(
                        egui::RichText::new(format!("{}", row_num + 1))
                            .font(egui::FontId::new(10.0, egui::FontFamily::Monospace))
                            .color(p.row_num_fg)
                    ).truncate(true));
                });
            });
            for info in ordered.iter() {
                row_ui.col(|ui| {
                    ui.painter().rect_filled(ui.max_rect(), 0.0, bg);
                    if let Some(cell) = row.cells.get(info.orig_idx) { cell.show(ui); }
                });
            }
        });
    }
}
