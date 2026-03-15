use eframe::egui;

#[derive(Default)]
pub struct FilterBar {
    pub trade_id:  String,
    pub symbol:    String,
    pub side:      String,
    pub date_from: String,
    pub date_to:   String,
}

impl FilterBar {
    pub fn matches(&self, trade_id: &str, symbol: &str, side: &str, date: &str) -> bool {
        if !self.trade_id.is_empty() && !trade_id.to_lowercase().contains(&self.trade_id.to_lowercase()) { return false; }
        if !self.symbol.is_empty()   && !symbol.to_lowercase().contains(&self.symbol.to_lowercase())     { return false; }
        if !self.side.is_empty() && self.side != "All" && side.to_lowercase() != self.side.to_lowercase() { return false; }
        if !self.date_from.is_empty() && date < self.date_from.as_str() { return false; }
        if !self.date_to.is_empty()   && date > self.date_to.as_str()   { return false; }
        true
    }
}

pub fn show(ui: &mut egui::Ui, fb: &mut FilterBar) {
    let accent  = egui::Color32::from_rgb(59,  130, 246);
    let border  = egui::Color32::from_rgb(44,  60,  90);
    let key_fg  = egui::Color32::from_rgb(100, 116, 139);

    egui::Frame::none()
        .fill(egui::Color32::from_rgb(16, 24, 40))
        .inner_margin(egui::Margin::symmetric(12.0, 8.0))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let r = ui.max_rect();
                ui.painter().rect_filled(
                    egui::Rect::from_min_size(r.left_top(), egui::vec2(3.0, r.height())), 0.0, accent);
                ui.add_space(8.0);
                ui.label(egui::RichText::new("FILTERS").small().strong().color(egui::Color32::from_rgb(148, 163, 184)));
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);

                labelled_input(ui, "Trade ID", &mut fb.trade_id, 90.0);
                ui.add_space(8.0);
                labelled_input(ui, "Symbol",   &mut fb.symbol,   70.0);
                ui.add_space(8.0);

                ui.label(egui::RichText::new("Side").small().color(key_fg));
                egui::ComboBox::from_id_source("th_side")
                    .width(65.0)
                    .selected_text(if fb.side.is_empty() { "All" } else { &fb.side })
                    .show_ui(ui, |ui| {
                        for opt in ["All", "Buy", "Sell"] {
                            ui.selectable_value(&mut fb.side, opt.into(), opt);
                        }
                    });
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);

                labelled_input(ui, "From", &mut fb.date_from, 95.0);
                ui.add_space(4.0);
                ui.label(egui::RichText::new("—").color(key_fg));
                ui.add_space(4.0);
                labelled_input(ui, "To", &mut fb.date_to, 95.0);
                ui.add_space(8.0);

                if ui.add(egui::Button::new(egui::RichText::new("Clear").small().color(key_fg))
                    .fill(egui::Color32::TRANSPARENT)
                    .stroke(egui::Stroke::new(1.0, border))).clicked() {
                    *fb = FilterBar::default();
                }
            });
        });
}

fn labelled_input(ui: &mut egui::Ui, label: &str, value: &mut String, width: f32) {
    ui.label(egui::RichText::new(label).small().color(egui::Color32::from_rgb(100, 116, 139)));
    ui.add(egui::TextEdit::singleline(value).desired_width(width).font(egui::TextStyle::Small));
}
