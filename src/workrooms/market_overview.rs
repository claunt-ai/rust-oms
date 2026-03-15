use eframe::egui;
use super::Workroom;
use super::{market_overview_data as data, market_overview_widgets as w};

#[derive(Default)]
pub struct MarketOverview;

impl Workroom for MarketOverview {
    fn name(&self) -> &str { "Market Overview" }

    fn ui(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            // ── Index strip ───────────────────────────────────────────────
            w::index_bar(ui, data::indices());
            ui.add_space(8.0);

            // ── Three-column section ──────────────────────────────────────
            ui.columns(3, |cols| {
                // Winners
                w::section_header(&mut cols[0], "TOP WINNERS");
                w::mover_table(&mut cols[0], data::winners());

                // Losers
                w::section_header(&mut cols[1], "TOP LOSERS");
                w::mover_table(&mut cols[1], data::losers());

                // Sectors
                w::section_header(&mut cols[2], "SECTOR PERFORMANCE");
                let max_abs = data::sectors()
                    .iter()
                    .map(|s| s.change_pct.abs() as f32)
                    .fold(0.0_f32, f32::max)
                    .max(0.01);
                w::sector_table(&mut cols[2], data::sectors(), max_abs);
            });

            // ── Market breadth strip ──────────────────────────────────────
            w::breadth_bar(ui, data::breadth());
        });
    }
}
