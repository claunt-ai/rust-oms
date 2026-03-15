use eframe::egui;
use crate::components::{Cell, Column, Row, Table, status_badge};
use super::custom_column::toolbar_ui;
use super::table_section::TableSection;

const FIXED: usize = 8;
const BUY: egui::Color32 = egui::Color32::from_rgb(52,  211, 153);
const SELL:egui::Color32 = egui::Color32::from_rgb(203, 213, 225);
const SYM: egui::Color32 = egui::Color32::from_rgb(250, 204,  21);

pub struct BrokerRow {
    pub time: &'static str, pub symbol: &'static str, pub side: &'static str,
    pub qty: f64, pub price: f64, pub broker: &'static str,
    pub order_id: &'static str, pub status: &'static str,
}

pub struct BrokerBlotterSection { pub data: Vec<BrokerRow>, pub sec: TableSection }

impl Default for BrokerBlotterSection {
    fn default() -> Self {
        Self { sec: TableSection::default(), data: vec![
            BrokerRow { time: "09:31:02", symbol: "AAPL",  side: "Buy",  qty: 100.0, price: 189.45, broker: "Goldman",  order_id: "ORD-001", status: "Sent"      },
            BrokerRow { time: "09:31:45", symbol: "TSLA",  side: "Sell", qty:  50.0, price: 242.10, broker: "Morgan",   order_id: "ORD-002", status: "Ack"       },
            BrokerRow { time: "09:32:10", symbol: "NVDA",  side: "Buy",  qty:  25.0, price: 875.30, broker: "Citi",     order_id: "ORD-003", status: "Partial"   },
            BrokerRow { time: "09:33:05", symbol: "MSFT",  side: "Buy",  qty:  75.0, price: 415.20, broker: "Goldman",  order_id: "ORD-004", status: "Filled"    },
            BrokerRow { time: "09:34:22", symbol: "GOOGL", side: "Sell", qty:  10.0, price: 175.80, broker: "JPMorgan", order_id: "ORD-005", status: "Pending"   },
            BrokerRow { time: "09:35:01", symbol: "AMZN",  side: "Buy",  qty:  30.0, price: 190.55, broker: "Barclays", order_id: "ORD-006", status: "Filled"    },
            BrokerRow { time: "09:36:14", symbol: "META",  side: "Sell", qty:  60.0, price: 520.00, broker: "Citi",     order_id: "ORD-007", status: "Cancelled" },
        ]}
    }
}

impl BrokerBlotterSection {
    pub fn summary(&self) -> (usize, usize, usize, f64) {
        let buys = self.data.iter().filter(|r| r.side == "Buy").count();
        let notional: f64 = self.data.iter().map(|r| r.qty * r.price).sum();
        (self.data.len(), buys, self.data.len() - buys, notional)
    }

    fn row_values(&self, i: usize) -> Vec<String> {
        let r = &self.data[i];
        vec![r.time.into(), r.symbol.into(), r.side.into(),
             format!("{:.2}", r.qty), format!("{:.2}", r.price),
             r.broker.into(), r.order_id.into(), r.status.into()]
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        let n = self.data.len();
        if let Some(i) = toolbar_ui(ui, &mut self.sec.custom_columns, &mut self.sec.adding_col, &mut self.sec.new_col_name, n) {
            self.sec.custom_columns.remove(i);
            if let Some(s) = self.sec.sort { if s.column >= FIXED + i { self.sec.sort = None; } }
        }
        ui.add_space(2.0);
        let mut cols = vec![
            Column::new("Time", 85.0), Column::new("Symbol", 72.0), Column::new("Side", 52.0),
            Column::new("Qty", 65.0),  Column::new("Price", 78.0),  Column::new("Broker", 88.0),
            Column::new("Order ID", 88.0), Column::new("Status", 82.0),
        ];
        for c in &self.sec.custom_columns { cols.push(Column::new(&c.name, 100.0)); }
        let mut table = Table::new("broker_blotter", cols);
        table.sort = self.sec.sort;
        let visible = self.sec.visible_indices(n, FIXED, |i| self.row_values(i), |col, a, b| {
            let (ra, rb) = (&self.data[a], &self.data[b]);
            match col {
                0 => ra.time.cmp(rb.time),       1 => ra.symbol.cmp(rb.symbol),
                2 => ra.side.cmp(rb.side),        3 => ra.qty.partial_cmp(&rb.qty).unwrap_or(std::cmp::Ordering::Equal),
                4 => ra.price.partial_cmp(&rb.price).unwrap_or(std::cmp::Ordering::Equal),
                5 => ra.broker.cmp(rb.broker),   6 => ra.order_id.cmp(rb.order_id),
                _ => std::cmp::Ordering::Equal,
            }
        });
        for &di in &visible {
            let r = &self.data[di];
            let sc = if r.side == "Buy" { BUY } else { SELL };
            let mut cells = vec![Cell::text(r.time), Cell::colored(r.symbol, SYM), Cell::colored(r.side, sc),
                Cell::number(r.qty), Cell::number(r.price), Cell::text(r.broker), Cell::text(r.order_id), status_badge(r.status)];
            for col in &self.sec.custom_columns { cells.push(Cell::text(col.values.get(di).cloned().unwrap_or_default())); }
            table.push_row(Row::new(cells));
        }
        if let Some(col) = table.ui(ui, &mut self.sec.filters) { self.sec.toggle_sort(col); }
    }
}
