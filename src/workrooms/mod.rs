pub mod analytics;
mod analytics_math;
mod analytics_charts;
pub mod blotter;
mod blotter_header;
pub mod broker_blotter;
pub mod custom_column;
pub mod fill_blotter;
pub mod market_overview;
mod market_overview_data;
mod market_overview_widgets;
pub mod portfolio;
mod table_section;
pub mod trade_history;
mod trade_history_filter;

use eframe::egui;

/// Implement this trait to create a new workroom.
/// Then add it to `all_workrooms()` below — that's the only other change needed.
pub trait Workroom {
    fn name(&self) -> &str;
    fn ui(&mut self, ui: &mut egui::Ui);
}

/// Registry — add one line here when creating a new workroom.
pub fn all_workrooms() -> Vec<Box<dyn Workroom>> {
    vec![
        Box::new(market_overview::MarketOverview::default()),
        Box::new(blotter::Blotter::default()),
        Box::new(trade_history::TradeHistory::default()),
        Box::new(portfolio::Portfolio::default()),
        Box::new(analytics::Analytics::default()),
    ]
}
