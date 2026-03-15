use eframe::egui;
use super::Workroom;
use super::table_section::TableSection;
use super::custom_column::toolbar_ui;
use crate::components::{Cell, Column, Row, Table, status_badge};

const FIXED: usize = 9;
const POS: egui::Color32 = egui::Color32::from_rgb(52,  211, 153);
const NEG: egui::Color32 = egui::Color32::from_rgb(203, 213, 225);
const SYM: egui::Color32 = egui::Color32::from_rgb(250, 204,  21);

struct Position {
    symbol:     &'static str,
    name:       &'static str,
    qty:        f64,
    avg_cost:   f64,
    last_price: f64,
    market_val: f64,
    unrealised: f64,
    realised:   f64,
    status:     &'static str,
}

pub struct Portfolio { data: Vec<Position>, sec: TableSection }

impl Default for Portfolio {
    fn default() -> Self {
        Self { sec: TableSection::default(), data: vec![
            Position { symbol: "AAPL",  name: "Apple Inc.",          qty: 200.0, avg_cost: 172.30, last_price: 191.20, market_val: 38_240.0, unrealised:  3_780.0, realised:   920.0, status: "Open"   },
            Position { symbol: "TSLA",  name: "Tesla Inc.",           qty: -50.0, avg_cost: 251.00, last_price: 238.75, market_val:-11_937.5, unrealised:    612.5, realised:  -340.0, status: "Short"  },
            Position { symbol: "NVDA",  name: "NVIDIA Corp.",         qty:  40.0, avg_cost: 820.00, last_price: 880.10, market_val: 35_204.0, unrealised:  2_404.0, realised:  1_200.0, status: "Open"   },
            Position { symbol: "MSFT",  name: "Microsoft Corp.",      qty:  95.0, avg_cost: 400.10, last_price: 418.90, market_val: 39_795.5, unrealised:  1_785.5, realised:   450.0, status: "Open"   },
            Position { symbol: "GOOGL", name: "Alphabet Inc.",        qty: -10.0, avg_cost: 168.50, last_price: 175.80, market_val: -1_758.0, unrealised:   -73.0, realised:   220.0, status: "Short"  },
            Position { symbol: "AMZN",  name: "Amazon.com Inc.",      qty:  80.0, avg_cost: 185.00, last_price: 190.55, market_val: 15_244.0, unrealised:    444.0, realised:     0.0, status: "Open"   },
            Position { symbol: "META",  name: "Meta Platforms Inc.",  qty:   0.0, avg_cost: 510.00, last_price: 520.00, market_val:      0.0, unrealised:      0.0, realised:   600.0, status: "Closed" },
            Position { symbol: "JPM",   name: "JPMorgan Chase & Co.", qty:  60.0, avg_cost: 195.40, last_price: 201.80, market_val: 12_108.0, unrealised:    384.0, realised:   110.0, status: "Open"   },
            Position { symbol: "GS",    name: "Goldman Sachs Group",  qty:  25.0, avg_cost: 448.00, last_price: 462.30, market_val: 11_557.5, unrealised:    357.5, realised:     0.0, status: "Open"   },
            Position { symbol: "SPY",   name: "SPDR S&P 500 ETF",    qty: 150.0, avg_cost: 478.20, last_price: 495.10, market_val: 74_265.0, unrealised:  2_535.0, realised:  3_200.0, status: "Open"   },
        ]}
    }
}

impl Portfolio {
    fn row_values(&self, i: usize) -> Vec<String> {
        let p = &self.data[i];
        vec![p.symbol.into(), p.name.into(),
             format!("{:.0}", p.qty), format!("{:.2}", p.avg_cost), format!("{:.2}", p.last_price),
             format!("{:.0}", p.market_val), format!("{:.2}", p.unrealised), format!("{:.2}", p.realised),
             p.status.into()]
    }

    fn summary(&self) -> (f64, f64, f64) {
        let open: Vec<_> = self.data.iter().filter(|p| p.status != "Closed").collect();
        let market_val: f64 = open.iter().map(|p| p.market_val).sum();
        let unrealised: f64 = open.iter().map(|p| p.unrealised).sum();
        let realised:   f64 = self.data.iter().map(|p| p.realised).sum();
        (market_val, unrealised, realised)
    }
}

impl Workroom for Portfolio {
    fn name(&self) -> &str { "Portfolio" }

    fn ui(&mut self, ui: &mut egui::Ui) {
        let (market_val, unrealised, realised) = self.summary();
        let pnl_col = |v: f64| if v >= 0.0 { POS } else { NEG };

        // ── Summary bar ───────────────────────────────────────────────────────
        egui::Frame::none()
            .fill(egui::Color32::from_rgb(15, 22, 36))
            .inner_margin(egui::Margin::symmetric(12.0, 8.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let dim = egui::Color32::from_rgb(100, 116, 139);
                    let hi  = egui::Color32::from_rgb(226, 232, 240);
                    for (label, value, color) in [
                        ("Market Value", format!("${:.0}", market_val), hi),
                        ("Unrealised P&L", format!("${:.2}", unrealised), pnl_col(unrealised)),
                        ("Realised P&L",   format!("${:.2}", realised),   pnl_col(realised)),
                    ] {
                        ui.label(egui::RichText::new(label).small().color(dim));
                        ui.label(egui::RichText::new(&value).strong().color(color));
                        ui.add_space(16.0);
                    }
                });
            });
        ui.add_space(4.0);

        let n = self.data.len();
        if let Some(i) = toolbar_ui(ui, &mut self.sec.custom_columns, &mut self.sec.adding_col, &mut self.sec.new_col_name, n) {
            self.sec.custom_columns.remove(i);
            if let Some(s) = self.sec.sort { if s.column >= FIXED + i { self.sec.sort = None; } }
        }
        ui.add_space(2.0);

        let mut cols = vec![
            Column::new("Symbol", 72.0),      Column::new("Name", 180.0),
            Column::new("Qty", 65.0),          Column::new("Avg Cost", 88.0),
            Column::new("Last Price", 88.0),   Column::new("Mkt Value", 90.0),
            Column::new("Unrealised", 95.0),   Column::new("Realised", 88.0),
            Column::new("Status", 72.0),
        ];
        for c in &self.sec.custom_columns { cols.push(Column::new(&c.name, 100.0)); }
        let mut table = Table::new("portfolio", cols);
        table.sort = self.sec.sort;

        let visible = self.sec.visible_indices(n, FIXED, |i| self.row_values(i), |col, a, b| {
            let (pa, pb) = (&self.data[a], &self.data[b]);
            match col {
                0 => pa.symbol.cmp(pb.symbol),   1 => pa.name.cmp(pb.name),
                2 => pa.qty.partial_cmp(&pb.qty).unwrap_or(std::cmp::Ordering::Equal),
                3 => pa.avg_cost.partial_cmp(&pb.avg_cost).unwrap_or(std::cmp::Ordering::Equal),
                4 => pa.last_price.partial_cmp(&pb.last_price).unwrap_or(std::cmp::Ordering::Equal),
                5 => pa.market_val.partial_cmp(&pb.market_val).unwrap_or(std::cmp::Ordering::Equal),
                6 => pa.unrealised.partial_cmp(&pb.unrealised).unwrap_or(std::cmp::Ordering::Equal),
                7 => pa.realised.partial_cmp(&pb.realised).unwrap_or(std::cmp::Ordering::Equal),
                _ => std::cmp::Ordering::Equal,
            }
        });

        for &di in &visible {
            let p = &self.data[di];
            let uc = pnl_col(p.unrealised);
            let rc = pnl_col(p.realised);
            let mut cells = vec![
                Cell::colored(p.symbol, SYM),
                Cell::text(p.name),
                Cell::number(p.qty),
                Cell::number(p.avg_cost),
                Cell::number(p.last_price),
                Cell::number(p.market_val),
                Cell::colored(format!("{:.2}", p.unrealised), uc),
                Cell::colored(format!("{:.2}", p.realised),   rc),
                status_badge(p.status),
            ];
            for col in &self.sec.custom_columns { cells.push(Cell::text(col.values.get(di).cloned().unwrap_or_default())); }
            table.push_row(Row::new(cells));
        }
        if let Some(col) = table.ui(ui, &mut self.sec.filters) { self.sec.toggle_sort(col); }
    }
}
