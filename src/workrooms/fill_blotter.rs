use eframe::egui;
use crate::components::{Cell, Column, Row, Table, status_badge};
use super::custom_column::toolbar_ui;
use super::table_section::TableSection;

const FIXED: usize = 8;
const BUY: egui::Color32 = egui::Color32::from_rgb(52,  211, 153);
const SELL:egui::Color32 = egui::Color32::from_rgb(203, 213, 225);
const SYM: egui::Color32 = egui::Color32::from_rgb(250, 204,  21);

pub struct FillRow {
    pub time: &'static str, pub symbol: &'static str, pub side: &'static str,
    pub fill_qty: f64, pub fill_price: f64, pub commission: f64,
    pub counterparty: &'static str, pub status: &'static str,
}

pub struct FillBlotterSection { pub data: Vec<FillRow>, pub sec: TableSection }

impl Default for FillBlotterSection {
    fn default() -> Self {
        Self { sec: TableSection::default(), data: vec![
            FillRow { time: "09:31:14", symbol: "AAPL", side: "Buy",  fill_qty:  60.0, fill_price: 189.42, commission: 1.20, counterparty: "GSCO", status: "Complete" },
            FillRow { time: "09:31:18", symbol: "AAPL", side: "Buy",  fill_qty:  40.0, fill_price: 189.48, commission: 0.80, counterparty: "MSCO", status: "Complete" },
            FillRow { time: "09:31:50", symbol: "TSLA", side: "Sell", fill_qty:  50.0, fill_price: 242.05, commission: 1.50, counterparty: "GSCO", status: "Complete" },
            FillRow { time: "09:32:22", symbol: "NVDA", side: "Buy",  fill_qty:  15.0, fill_price: 875.10, commission: 2.10, counterparty: "CITI", status: "Complete" },
            FillRow { time: "09:32:35", symbol: "NVDA", side: "Buy",  fill_qty:  10.0, fill_price: 875.55, commission: 1.40, counterparty: "BARC", status: "Pending"  },
            FillRow { time: "09:33:10", symbol: "MSFT", side: "Buy",  fill_qty:  75.0, fill_price: 415.18, commission: 1.80, counterparty: "JPMC", status: "Complete" },
            FillRow { time: "09:35:08", symbol: "AMZN", side: "Buy",  fill_qty:  30.0, fill_price: 190.52, commission: 0.90, counterparty: "CITI", status: "Complete" },
        ]}
    }
}

impl FillBlotterSection {
    pub fn summary(&self) -> (usize, usize, usize, f64) {
        let buys = self.data.iter().filter(|r| r.side == "Buy").count();
        let commission: f64 = self.data.iter().map(|r| r.commission).sum();
        (self.data.len(), buys, self.data.len() - buys, commission)
    }

    fn row_values(&self, i: usize) -> Vec<String> {
        let r = &self.data[i];
        vec![r.time.into(), r.symbol.into(), r.side.into(),
             format!("{:.2}", r.fill_qty), format!("{:.2}", r.fill_price),
             format!("{:.2}", r.commission), r.counterparty.into(), r.status.into()]
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        let n = self.data.len();
        if let Some(i) = toolbar_ui(ui, &mut self.sec.custom_columns, &mut self.sec.adding_col, &mut self.sec.new_col_name, n) {
            self.sec.custom_columns.remove(i);
            if let Some(s) = self.sec.sort { if s.column >= FIXED + i { self.sec.sort = None; } }
        }
        ui.add_space(2.0);
        let mut cols = vec![
            Column::new("Time", 85.0),          Column::new("Symbol", 72.0),
            Column::new("Side", 52.0),          Column::new("Fill Qty", 75.0),
            Column::new("Fill Price", 88.0),    Column::new("Commission", 90.0),
            Column::new("Counterparty", 100.0), Column::new("Status", 82.0),
        ];
        for c in &self.sec.custom_columns { cols.push(Column::new(&c.name, 100.0)); }
        let mut table = Table::new("fill_blotter", cols);
        table.sort = self.sec.sort;
        let visible = self.sec.visible_indices(n, FIXED, |i| self.row_values(i), |col, a, b| {
            let (ra, rb) = (&self.data[a], &self.data[b]);
            match col {
                0 => ra.time.cmp(rb.time),        1 => ra.symbol.cmp(rb.symbol),
                2 => ra.side.cmp(rb.side),         3 => ra.fill_qty.partial_cmp(&rb.fill_qty).unwrap_or(std::cmp::Ordering::Equal),
                4 => ra.fill_price.partial_cmp(&rb.fill_price).unwrap_or(std::cmp::Ordering::Equal),
                5 => ra.commission.partial_cmp(&rb.commission).unwrap_or(std::cmp::Ordering::Equal),
                6 => ra.counterparty.cmp(rb.counterparty),
                _ => std::cmp::Ordering::Equal,
            }
        });
        for &di in &visible {
            let r = &self.data[di];
            let sc = if r.side == "Buy" { BUY } else { SELL };
            let mut cells = vec![Cell::text(r.time), Cell::colored(r.symbol, SYM), Cell::colored(r.side, sc),
                Cell::number(r.fill_qty), Cell::number(r.fill_price), Cell::number(r.commission),
                Cell::text(r.counterparty), status_badge(r.status)];
            for col in &self.sec.custom_columns { cells.push(Cell::text(col.values.get(di).cloned().unwrap_or_default())); }
            table.push_row(Row::new(cells));
        }
        if let Some(col) = table.ui(ui, &mut self.sec.filters) { self.sec.toggle_sort(col); }
    }
}
