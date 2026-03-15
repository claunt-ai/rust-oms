use eframe::egui;
use super::market_overview_data::{Breadth, IndexQuote, Mover, Sector};

const POS: egui::Color32 = egui::Color32::from_rgb(52,  211, 153);
const NEG: egui::Color32 = egui::Color32::from_rgb(248, 113, 113);
const DIM: egui::Color32 = egui::Color32::from_rgb(100, 116, 139);
const MID: egui::Color32 = egui::Color32::from_rgb(148, 163, 184);
const HDR: egui::Color32 = egui::Color32::from_rgb(15,  22,  36);

pub fn index_bar(ui: &mut egui::Ui, data: &[IndexQuote]) {
    egui::Frame::none().fill(HDR).inner_margin(egui::Margin::symmetric(12.0, 8.0))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for q in data {
                    let chg_col = if q.change_pct >= 0.0 { POS } else { NEG };
                    egui::Frame::none()
                        .fill(egui::Color32::from_rgb(20, 28, 46))
                        .rounding(6.0)
                        .inner_margin(egui::Margin::symmetric(10.0, 6.0))
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.label(egui::RichText::new(q.name).small().color(DIM));
                                ui.label(egui::RichText::new(q.price).strong()
                                    .color(egui::Color32::WHITE));
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(q.change_pts).small().color(chg_col));
                                    ui.label(egui::RichText::new(
                                        format!("({:+.2}%)", q.change_pct)).small().color(chg_col));
                                });
                            });
                        });
                    ui.add_space(6.0);
                }
            });
        });
}

pub fn section_header(ui: &mut egui::Ui, title: &str) {
    ui.add_space(8.0);
    ui.label(egui::RichText::new(title).small().strong()
        .color(egui::Color32::from_rgb(148, 163, 184)));
    ui.add_space(4.0);
}

pub fn mover_table(ui: &mut egui::Ui, movers: &[Mover]) {
    for (i, m) in movers.iter().enumerate() {
        let chg_col = if m.change_pct >= 0.0 { POS } else { NEG };
        let row_bg = if i % 2 == 0 { egui::Color32::from_rgb(16, 23, 38) }
                     else          { egui::Color32::from_rgb(18, 26, 42) };
        egui::Frame::none().fill(row_bg).rounding(4.0)
            .inner_margin(egui::Margin::symmetric(8.0, 5.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(m.ticker).strong()
                        .color(egui::Color32::WHITE));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(egui::RichText::new(
                            format!("{:+.2}%", m.change_pct)).small().color(chg_col));
                        ui.label(egui::RichText::new(
                            format!("${:.2}", m.price)).small().color(MID));
                    });
                });
                ui.label(egui::RichText::new(m.name).small().color(DIM));
            });
        ui.add_space(2.0);
    }
}

pub fn sector_table(ui: &mut egui::Ui, sectors: &[Sector], max_abs: f32) {
    for s in sectors {
        let chg_col = if s.change_pct >= 0.0 { POS } else { NEG };
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(s.name).small().color(MID)
                .text_style(egui::TextStyle::Small));
            let (bar_rect, _) = ui.allocate_exact_size(
                egui::vec2(80.0, 10.0), egui::Sense::hover());
            let mid_x  = bar_rect.left() + 40.0;
            let bar_w  = (s.change_pct.abs() as f32 / max_abs * 39.0).min(39.0);
            let bar_r  = egui::Rect::from_x_y_ranges(
                if s.change_pct >= 0.0 { mid_x..=mid_x + bar_w } else { mid_x - bar_w..=mid_x },
                bar_rect.y_range());
            ui.painter().rect_filled(bar_r, 2.0, chg_col);
            ui.painter().line_segment(
                [egui::pos2(mid_x, bar_rect.top()), egui::pos2(mid_x, bar_rect.bottom())],
                egui::Stroke::new(1.0, DIM));
            ui.label(egui::RichText::new(format!("{:+.2}%", s.change_pct))
                .small().color(chg_col));
        });
        ui.add_space(1.0);
    }
}

pub fn breadth_bar(ui: &mut egui::Ui, data: &[Breadth]) {
    ui.add_space(8.0);
    egui::Frame::none().fill(HDR).inner_margin(egui::Margin::symmetric(12.0, 8.0))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for b in data {
                    egui::Frame::none()
                        .fill(egui::Color32::from_rgb(20, 28, 46))
                        .rounding(6.0)
                        .inner_margin(egui::Margin::symmetric(12.0, 6.0))
                        .show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                ui.label(egui::RichText::new(b.label).small().color(DIM));
                                ui.label(egui::RichText::new(b.value).strong()
                                    .color(egui::Color32::WHITE));
                                ui.label(egui::RichText::new(b.note).small().color(DIM));
                            });
                        });
                    ui.add_space(6.0);
                }
            });
        });
}
