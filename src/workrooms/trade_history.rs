use eframe::egui;
use super::Workroom;
use super::custom_column::toolbar_ui;
use super::table_section::TableSection;
use super::trade_history_filter::{FilterBar, show as filter_bar_ui};
use crate::components::{Cell, Column, Row, Table, status_badge};

const FIXED: usize = 9;
const BUY: egui::Color32 = egui::Color32::from_rgb(52,  211, 153);
const SELL:egui::Color32 = egui::Color32::from_rgb(203, 213, 225);
const SYM: egui::Color32 = egui::Color32::from_rgb(250, 204,  21);

struct TradeRow {
    trade_id: &'static str, date: &'static str, time: &'static str,
    symbol: &'static str,   side: &'static str, qty: f64, price: f64,
    broker: &'static str,   status: &'static str,
}

pub struct TradeHistory { data: Vec<TradeRow>, sec: TableSection, filter_bar: FilterBar }

impl Default for TradeHistory {
    fn default() -> Self {
        Self { sec: TableSection::default(), filter_bar: FilterBar::default(), data: vec![
            TradeRow { trade_id: "TRD-1001", date: "2024-11-01", time: "09:31:02", symbol: "AAPL",  side: "Buy",  qty: 100.0, price: 189.45, broker: "Goldman",  status: "Filled"    },
            TradeRow { trade_id: "TRD-1002", date: "2024-11-01", time: "09:31:45", symbol: "TSLA",  side: "Sell", qty:  50.0, price: 242.10, broker: "Morgan",   status: "Filled"    },
            TradeRow { trade_id: "TRD-1003", date: "2024-11-01", time: "09:32:10", symbol: "NVDA",  side: "Buy",  qty:  25.0, price: 875.30, broker: "Citi",     status: "Partial"   },
            TradeRow { trade_id: "TRD-1004", date: "2024-11-02", time: "10:14:33", symbol: "MSFT",  side: "Buy",  qty:  75.0, price: 415.20, broker: "Goldman",  status: "Filled"    },
            TradeRow { trade_id: "TRD-1005", date: "2024-11-02", time: "10:45:18", symbol: "GOOGL", side: "Sell", qty:  10.0, price: 175.80, broker: "JPMorgan", status: "Filled"    },
            TradeRow { trade_id: "TRD-1006", date: "2024-11-03", time: "11:02:55", symbol: "AMZN",  side: "Buy",  qty:  30.0, price: 190.55, broker: "Barclays", status: "Filled"    },
            TradeRow { trade_id: "TRD-1007", date: "2024-11-03", time: "11:33:41", symbol: "META",  side: "Sell", qty:  60.0, price: 520.00, broker: "Citi",     status: "Cancelled" },
            TradeRow { trade_id: "TRD-1008", date: "2024-11-04", time: "09:05:22", symbol: "AAPL",  side: "Sell", qty:  40.0, price: 191.20, broker: "Morgan",   status: "Filled"    },
            TradeRow { trade_id: "TRD-1009", date: "2024-11-04", time: "09:41:09", symbol: "NVDA",  side: "Buy",  qty:  15.0, price: 880.10, broker: "Goldman",  status: "Filled"    },
            TradeRow { trade_id: "TRD-1010", date: "2024-11-05", time: "14:22:17", symbol: "TSLA",  side: "Buy",  qty:  80.0, price: 238.75, broker: "Citi",     status: "Filled"    },
            TradeRow { trade_id: "TRD-1011", date: "2024-11-05", time: "14:55:03", symbol: "MSFT",  side: "Sell", qty:  20.0, price: 418.90, broker: "JPMorgan", status: "Filled"    },
            TradeRow { trade_id: "TRD-1012", date: "2024-11-06", time: "10:08:44", symbol: "AMZN",  side: "Buy",  qty:  50.0, price: 188.30, broker: "Barclays", status: "Pending"   },
        ]}
    }
}

impl TradeHistory {
    fn row_values(&self, i: usize) -> Vec<String> {
        let r = &self.data[i];
        vec![r.trade_id.into(), r.date.into(), r.time.into(), r.symbol.into(), r.side.into(),
             format!("{:.2}", r.qty), format!("{:.2}", r.price), r.broker.into(), r.status.into()]
    }
}

impl Workroom for TradeHistory {
    fn name(&self) -> &str { "Trade History" }

    fn ui(&mut self, ui: &mut egui::Ui) {
        filter_bar_ui(ui, &mut self.filter_bar);
        ui.add_space(4.0);

        let n = self.data.len();
        if let Some(i) = toolbar_ui(ui, &mut self.sec.custom_columns, &mut self.sec.adding_col, &mut self.sec.new_col_name, n) {
            self.sec.custom_columns.remove(i);
            if let Some(s) = self.sec.sort { if s.column >= FIXED + i { self.sec.sort = None; } }
        }
        ui.add_space(2.0);

        let mut cols = vec![
            Column::new("Trade ID", 90.0), Column::new("Date", 95.0), Column::new("Time", 80.0),
            Column::new("Symbol", 72.0),   Column::new("Side", 52.0), Column::new("Qty", 65.0),
            Column::new("Price", 78.0),    Column::new("Broker", 88.0), Column::new("Status", 82.0),
        ];
        for c in &self.sec.custom_columns { cols.push(Column::new(&c.name, 100.0)); }
        let mut table = Table::new("trade_history", cols);
        table.sort = self.sec.sort;

        let fb = &self.filter_bar;
        let visible: Vec<usize> = self.sec.visible_indices(n, FIXED, |i| self.row_values(i), |col, a, b| {
            let (ra, rb) = (&self.data[a], &self.data[b]);
            match col {
                0 => ra.trade_id.cmp(rb.trade_id), 1 => ra.date.cmp(rb.date),
                2 => ra.time.cmp(rb.time),          3 => ra.symbol.cmp(rb.symbol),
                4 => ra.side.cmp(rb.side),
                5 => ra.qty.partial_cmp(&rb.qty).unwrap_or(std::cmp::Ordering::Equal),
                6 => ra.price.partial_cmp(&rb.price).unwrap_or(std::cmp::Ordering::Equal),
                7 => ra.broker.cmp(rb.broker),
                _ => std::cmp::Ordering::Equal,
            }
        }).into_iter().filter(|&i| {
            let r = &self.data[i];
            fb.matches(r.trade_id, r.symbol, r.side, r.date)
        }).collect();

        let buys = visible.iter().filter(|&&i| self.data[i].side == "Buy").count();
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(format!("{} trades  ·  {} Buy  ·  {} Sell", visible.len(), buys, visible.len() - buys))
                .small().color(egui::Color32::from_rgb(100, 116, 139)));
        });
        ui.add_space(2.0);

        for &di in &visible {
            let r = &self.data[di];
            let sc = if r.side == "Buy" { BUY } else { SELL };
            let mut cells = vec![Cell::text(r.trade_id), Cell::text(r.date), Cell::text(r.time),
                Cell::colored(r.symbol, SYM), Cell::colored(r.side, sc),
                Cell::number(r.qty), Cell::number(r.price), Cell::text(r.broker), status_badge(r.status)];
            for col in &self.sec.custom_columns { cells.push(Cell::text(col.values.get(di).cloned().unwrap_or_default())); }
            table.push_row(Row::new(cells));
        }
        if let Some(col) = table.ui(ui, &mut self.sec.filters) { self.sec.toggle_sort(col); }
    }
}
