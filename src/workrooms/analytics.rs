use eframe::egui;
use super::Workroom;
use super::{analytics_math, analytics_charts};

pub struct Analytics {
    tab:     usize,   // 0 = Distribution  1 = MC Paths  2 = Heatmap
    mu:      f64,
    b:       f64,
    n_paths: usize,
    n_steps: usize,
    dirty:   bool,
    paths:   Vec<Vec<f64>>,
    hist:    Vec<(f64, f64)>,
}

impl Default for Analytics {
    fn default() -> Self {
        let mut a = Self {
            tab: 0, mu: 0.0, b: 5.0, n_paths: 200, n_steps: 30,
            dirty: true, paths: vec![], hist: vec![],
        };
        a.recompute();
        a
    }
}

impl Analytics {
    fn recompute(&mut self) {
        self.paths = analytics_math::run_mc(self.n_paths, self.n_steps, self.mu, self.b);
        let finals: Vec<f64> = self.paths.iter().map(|p| *p.last().unwrap_or(&0.0)).collect();
        self.hist  = analytics_math::histogram(&finals, 40);
        self.dirty = false;
    }
}

impl Workroom for Analytics {
    fn name(&self) -> &str { "Analytics" }

    fn ui(&mut self, ui: &mut egui::Ui) {
        if self.dirty { self.recompute(); }

        let dim = egui::Color32::from_rgb(100, 116, 139);

        // ── Controls bar ─────────────────────────────────────────────────────
        egui::Frame::none()
            .fill(egui::Color32::from_rgb(15, 22, 36))
            .inner_margin(egui::Margin::symmetric(12.0, 8.0))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (i, lbl) in ["Distribution", "MC Paths", "Heatmap"].iter().enumerate() {
                        if ui.selectable_label(self.tab == i, *lbl).clicked() { self.tab = i; }
                    }
                    ui.separator();

                    let mut changed = false;
                    ui.label(egui::RichText::new("μ drift").small().color(dim));
                    changed |= ui.add(egui::Slider::new(&mut self.mu, -5.0..=5.0).step_by(0.1).text("")).changed();
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new("b scale").small().color(dim));
                    changed |= ui.add(egui::Slider::new(&mut self.b, 0.5..=20.0).step_by(0.5).text("")).changed();
                    ui.separator();

                    ui.label(egui::RichText::new("Paths").small().color(dim));
                    for n in [50usize, 200, 500] {
                        if ui.selectable_label(self.n_paths == n, n.to_string()).clicked() {
                            self.n_paths = n; changed = true;
                        }
                    }
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new("Steps").small().color(dim));
                    for n in [10usize, 30, 60, 252] {
                        if ui.selectable_label(self.n_steps == n, n.to_string()).clicked() {
                            self.n_steps = n; changed = true;
                        }
                    }
                    if changed { self.dirty = true; }
                });
            });

        ui.add_space(4.0);

        // ── Chart ────────────────────────────────────────────────────────────
        egui::ScrollArea::vertical().show(ui, |ui| {
            match self.tab {
                0 => analytics_charts::draw_distribution(ui, &self.hist, self.mu, self.b),
                1 => analytics_charts::draw_paths(ui, &self.paths),
                _ => analytics_charts::draw_heatmap(ui),
            }
        });
    }
}
