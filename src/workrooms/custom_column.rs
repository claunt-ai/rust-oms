use eframe::egui;

// ── Demo value pool ───────────────────────────────────────────────────────────

const DEMO_VALUES: &[&str] = &[
    "Alpha", "Beta", "Gamma", "Delta", "Epsilon", "Zeta", "Eta",
];

pub fn demo_value(row_idx: usize) -> String {
    DEMO_VALUES[row_idx % DEMO_VALUES.len()].to_owned()
}

// ── CustomColumn ──────────────────────────────────────────────────────────────

pub struct CustomColumn {
    pub name:   String,
    pub values: Vec<String>, // indexed by data row
}

impl CustomColumn {
    pub fn new(name: String, num_rows: usize) -> Self {
        let values = (0..num_rows).map(demo_value).collect();
        Self { name, values }
    }
}

// ── Shared toolbar UI ─────────────────────────────────────────────────────────

/// Renders the "+ Add Column" toolbar and any existing custom column pills.
/// Returns the index of a custom column that was removed (if any).
pub fn toolbar_ui(
    ui: &mut egui::Ui,
    custom_columns: &mut Vec<CustomColumn>,
    adding_col: &mut bool,
    new_col_name: &mut String,
    num_data_rows: usize,
) -> Option<usize> {
    let mut to_remove: Option<usize> = None;

    ui.horizontal(|ui| {
        if *adding_col {
            let resp = ui.add(
                egui::TextEdit::singleline(new_col_name)
                    .hint_text("Column name...")
                    .desired_width(160.0),
            );
            resp.request_focus();

            let enter_pressed = resp.lost_focus()
                && ui.input(|i| i.key_pressed(egui::Key::Enter));

            let add_clicked = ui.button("Add").clicked();

            if (enter_pressed || add_clicked) && !new_col_name.trim().is_empty() {
                let name = new_col_name.trim().to_owned();
                custom_columns.push(CustomColumn::new(name, num_data_rows));
                new_col_name.clear();
                *adding_col = false;
            }

            if ui.button("Cancel").clicked()
                || ui.input(|i| i.key_pressed(egui::Key::Escape))
            {
                new_col_name.clear();
                *adding_col = false;
            }
        } else {
            if ui.button("+ Add Column").clicked() {
                *adding_col = true;
            }
            for (i, col) in custom_columns.iter().enumerate() {
                ui.separator();
                ui.label(
                    egui::RichText::new(&col.name)
                        .small()
                        .color(egui::Color32::from_rgb(148, 163, 184)),
                );
                if ui.small_button("x").on_hover_text("Remove column").clicked() {
                    to_remove = Some(i);
                }
            }
        }
    });

    to_remove
}
