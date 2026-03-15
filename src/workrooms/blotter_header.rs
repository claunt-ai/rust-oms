use eframe::egui;

pub fn show(ui: &mut egui::Ui, label: &str, stats: &[(&str, String)], open: &mut bool) {
    let bg      = egui::Color32::from_rgb(16, 24, 40);
    let border  = egui::Color32::from_rgb(44, 60, 90);
    let accent  = egui::Color32::from_rgb(59, 130, 246);
    let title   = egui::Color32::from_rgb(226, 232, 240);
    let key_fg  = egui::Color32::from_rgb(100, 116, 139);
    let val_fg  = egui::Color32::from_rgb(186, 230, 253);
    let buy_fg  = egui::Color32::from_rgb(52,  211, 153);
    let sell_fg = egui::Color32::from_rgb(203, 213, 225);

    let height = 34.0;
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), height), egui::Sense::click());

    ui.painter().rect_filled(rect, 0.0, bg);
    ui.painter().rect_filled(
        egui::Rect::from_min_size(rect.left_top(), egui::vec2(3.0, height)), 0.0, accent);
    ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], egui::Stroke::new(1.0, border));

    let tri = if *open { "▼" } else { "▶" };
    ui.painter().text(rect.left_center() + egui::vec2(12.0, 0.0), egui::Align2::LEFT_CENTER,
        tri, egui::FontId::new(9.0, egui::FontFamily::Proportional), key_fg);
    ui.painter().text(rect.left_center() + egui::vec2(26.0, 0.0), egui::Align2::LEFT_CENTER,
        label.to_uppercase(), egui::FontId::new(11.5, egui::FontFamily::Proportional), title);

    let mut x = rect.right() - 16.0;
    for (key, val) in stats.iter().rev() {
        let v_color = if *key == "Buy" { buy_fg } else if *key == "Sell" { sell_fg } else { val_fg };
        let val_width = (val.len() as f32) * 7.5 + 4.0;
        ui.painter().text(egui::pos2(x, rect.center().y), egui::Align2::RIGHT_CENTER,
            val.as_str(), egui::FontId::new(12.0, egui::FontFamily::Monospace), v_color);
        x -= val_width;
        ui.painter().text(egui::pos2(x, rect.center().y), egui::Align2::RIGHT_CENTER,
            *key, egui::FontId::new(10.0, egui::FontFamily::Proportional), key_fg);
        x -= (key.len() as f32) * 6.5 + 4.0;
        ui.painter().line_segment(
            [egui::pos2(x, rect.top() + 8.0), egui::pos2(x, rect.bottom() - 8.0)],
            egui::Stroke::new(1.0, border));
        x -= 12.0;
    }

    if response.clicked() { *open = !*open; }
    if response.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
}
