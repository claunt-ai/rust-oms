use eframe::egui;

pub enum Cell {
    Text(String),
    Number(f64),
    Colored(String, egui::Color32),
    Badge(String, egui::Color32, egui::Color32),
}

impl Cell {
    pub fn text(s: impl Into<String>) -> Self { Cell::Text(s.into()) }
    pub fn number(n: f64) -> Self { Cell::Number(n) }
    pub fn colored(s: impl Into<String>, c: egui::Color32) -> Self { Cell::Colored(s.into(), c) }

    pub fn show(&self, ui: &mut egui::Ui) {
        let font_p = egui::FontId::new(12.0, egui::FontFamily::Proportional);
        let font_m = egui::FontId::new(12.0, egui::FontFamily::Monospace);
        match self {
            Cell::Text(s) => {
                ui.add(egui::Label::new(egui::RichText::new(s).font(font_p)).truncate(true));
            }
            Cell::Number(n) => {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add(egui::Label::new(egui::RichText::new(format!("{:.2}", n)).font(font_m)).truncate(true));
                });
            }
            Cell::Colored(s, color) => {
                ui.add(egui::Label::new(egui::RichText::new(s).font(font_p).color(*color)).truncate(true));
            }
            Cell::Badge(s, bg, fg) => {
                let galley = ui.fonts(|f| f.layout_no_wrap(
                    s.clone(), egui::FontId::new(11.0, egui::FontFamily::Proportional), *fg));
                let pad = egui::vec2(7.0, 2.5);
                let size = galley.size() + pad * 2.0;
                let rect = ui.max_rect();
                let br = egui::Rect::from_min_size(
                    egui::pos2(rect.left() + 2.0, rect.center().y - size.y / 2.0), size);
                ui.painter().rect_filled(br, egui::Rounding::same(3.0), *bg);
                ui.painter().galley(br.min + pad, galley, *fg);
            }
        }
    }
}

pub struct Row {
    pub cells: Vec<Cell>,
}

impl Row {
    pub fn new(cells: Vec<Cell>) -> Self { Self { cells } }
}

pub fn status_badge(status: &str) -> Cell {
    let (bg, fg) = match status {
        "Filled" | "Complete" => (egui::Color32::from_rgb(22, 101, 52),  egui::Color32::from_rgb(134, 239, 172)),
        "Partial"             => (egui::Color32::from_rgb(92, 64,  15),  egui::Color32::from_rgb(253, 211, 77)),
        "Pending" | "Sent" | "Ack" => (egui::Color32::from_rgb(30, 58, 95), egui::Color32::from_rgb(147, 197, 253)),
        "Cancelled" | "Closed"=> (egui::Color32::from_rgb(45, 45,  55),  egui::Color32::from_rgb(148, 163, 184)),
        "Short"               => (egui::Color32::from_rgb(80, 40,  80),  egui::Color32::from_rgb(216, 180, 254)),
        "Open"                => (egui::Color32::from_rgb(20, 50,  80),  egui::Color32::from_rgb(147, 197, 253)),
        _                     => (egui::Color32::from_rgb(40, 40,  40),  egui::Color32::from_rgb(148, 163, 184)),
    };
    Cell::Badge(status.to_owned(), bg, fg)
}
