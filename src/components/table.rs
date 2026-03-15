use eframe::egui;
use egui_extras::{Column as ExtColumn, TableBuilder};
use super::cell::Row;
use super::column::{Column, SortState};
use super::table_state::{ColInfo, Palette, TableState};
use super::{table_header, table_body};

pub struct Table {
    id:      egui::Id,
    columns: Vec<Column>,
    rows:    Vec<Row>,
    pub sort: Option<SortState>,
}

impl Table {
    pub fn new(id: impl std::hash::Hash, columns: Vec<Column>) -> Self {
        Self { id: egui::Id::new(id), columns, rows: Vec::new(), sort: None }
    }

    pub fn push_row(&mut self, row: Row) { self.rows.push(row); }

    pub fn ui(&self, ui: &mut egui::Ui, filters: &mut Vec<String>) -> Option<usize> {
        filters.resize(self.columns.len(), String::new());
        let p = Palette::new();
        let n = self.columns.len();

        let mut state: TableState = ui.ctx().data_mut(|d| d.get_temp(self.id).unwrap_or_default());
        if state.column_order.len() != n {
            state.column_order  = (0..n).collect();
            state.col_lefts     = vec![0.0; n];
            state.last_col_right = 0.0;
        }

        if state.drag_source.is_some() {
            if let Some(cursor) = ui.ctx().pointer_hover_pos() {
                let tgt = (0..n).find(|&i| {
                    let l = state.col_lefts.get(i).copied().unwrap_or(f32::MAX);
                    let r = if i + 1 < n { state.col_lefts.get(i + 1).copied().unwrap_or(f32::MAX) }
                            else { state.last_col_right };
                    cursor.x < (l + r) / 2.0
                }).unwrap_or(n);
                state.drag_target = Some(tgt);
            }
        }

        let drag_src = state.drag_source;
        let drag_tgt = state.drag_target;
        let ordered: Vec<ColInfo> = state.column_order.iter().map(|&i| ColInfo {
            header: self.columns[i].header.clone(),
            initial_width: self.columns[i].initial_width,
            orig_idx: i,
        }).collect();

        let mut hr = table_header::HeaderResult::default();
        let table_id = self.id;
        let sort = self.sort;

        ui.push_id(table_id, |ui| {
            let mut builder = TableBuilder::new(ui)
                .striped(false).resizable(true)
                .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                .min_scrolled_height(0.0)
                .column(ExtColumn::initial(36.0).resizable(false));
            for info in &ordered {
                builder = builder.column(ExtColumn::initial(info.initial_width).resizable(true).clip(true));
            }
            builder
                .header(26.0, |mut h| { hr = table_header::draw(&mut h, &ordered, drag_src, sort, &p, table_id); })
                .body(|mut b| {
                    table_body::draw_filter(&mut b, &ordered, filters, &p);
                    table_body::draw_rows(&mut b, &self.rows, &ordered, &p);
                });
        });

        if drag_src.is_some() {
            if let Some(tgt) = drag_tgt {
                let x = if tgt < hr.col_lefts.len() { hr.col_lefts[tgt] } else { hr.last_col_right };
                ui.painter().line_segment(
                    [egui::pos2(x, state.header_top), egui::pos2(x, state.header_bottom)],
                    egui::Stroke::new(3.0, p.accent));
            }
        }

        if let Some(src) = hr.drag_started { state.drag_source = Some(src); }
        if hr.drag_released {
            if let (Some(src), Some(tgt)) = (state.drag_source, state.drag_target) {
                if tgt != src && tgt != src + 1 {
                    let col = state.column_order.remove(src);
                    state.column_order.insert(if tgt > src { tgt - 1 } else { tgt }, col);
                }
            }
            state.drag_source = None;
            state.drag_target = None;
        }
        state.col_lefts      = hr.col_lefts;
        state.last_col_right = hr.last_col_right;
        state.header_top     = hr.header_top;
        state.header_bottom  = hr.header_bottom;
        ui.ctx().data_mut(|d| d.insert_temp(self.id, state));

        hr.clicked
    }
}
