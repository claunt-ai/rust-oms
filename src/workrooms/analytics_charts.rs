use eframe::egui;
use egui_plot::{Bar, BarChart, Line, Plot, PlotPoints};
use super::analytics_math::{correlation, laplace_pdf, percentile, synth_returns, Lcg};

const SYMS: &[&str] = &["AAPL", "TSLA", "NVDA", "MSFT", "GOOGL", "AMZN", "JPM", "SPY"];

pub fn draw_distribution(ui: &mut egui::Ui, hist: &[(f64, f64)], mu: f64, b: f64) {
    let total: f64 = hist.iter().map(|(_, c)| c).sum::<f64>().max(1.0);
    let w = if hist.len() > 1 { (hist[1].0 - hist[0].0).abs() } else { 1.0 };
    let bars: Vec<Bar> = hist.iter()
        .map(|&(x, c)| Bar::new(x, c / (total * w)).width(w * 0.9)
            .fill(egui::Color32::from_rgba_unmultiplied(96, 165, 250, 180)))
        .collect();
    let x0 = hist.first().map(|h| h.0 - w).unwrap_or(-20.0);
    let x1 = hist.last().map(|h| h.0 + w).unwrap_or(20.0);
    let curve: Vec<[f64; 2]> = (0..300)
        .map(|i| { let x = x0 + (x1 - x0) * i as f64 / 299.0; [x, laplace_pdf(x, mu, b)] })
        .collect();
    Plot::new("dist_plot").height(280.0).show(ui, |p| {
        p.bar_chart(BarChart::new(bars).name("Simulated P&L"));
        p.line(Line::new(PlotPoints::new(curve))
            .color(egui::Color32::from_rgb(52, 211, 153)).width(2.5).name("Laplace PDF"));
    });
    ui.add_space(6.0);
    ui.label(egui::RichText::new(
        format!("Laplace(μ={mu:.2}, b={b:.2})   theoretical mean={mu:.2}   variance={:.2}", 2.0*b*b))
        .small().color(egui::Color32::from_rgb(100, 116, 139)));
}

pub fn draw_paths(ui: &mut egui::Ui, paths: &[Vec<f64>]) {
    let palette = [
        egui::Color32::from_rgba_unmultiplied(96,  165, 250, 60),
        egui::Color32::from_rgba_unmultiplied(52,  211, 153, 60),
        egui::Color32::from_rgba_unmultiplied(250, 204,  21, 60),
        egui::Color32::from_rgba_unmultiplied(167, 139, 250, 60),
        egui::Color32::from_rgba_unmultiplied(251, 146,  60, 60),
    ];
    Plot::new("paths_plot").height(280.0).show(ui, |p| {
        for (i, path) in paths.iter().enumerate() {
            let pts: Vec<[f64; 2]> = path.iter().enumerate().map(|(t, &v)| [t as f64, v]).collect();
            p.line(Line::new(PlotPoints::new(pts)).color(palette[i % palette.len()]).width(1.0));
        }
    });
    if !paths.is_empty() {
        let finals: Vec<f64> = paths.iter().map(|p| *p.last().unwrap_or(&0.0)).collect();
        let mean = finals.iter().sum::<f64>() / finals.len() as f64;
        let std  = (finals.iter().map(|x| (x-mean).powi(2)).sum::<f64>() / finals.len() as f64).sqrt();
        ui.add_space(6.0);
        ui.label(egui::RichText::new(format!(
            "Final P&L  —  mean: {mean:.2}   std: {std:.2}   5th pct: {:.2}   95th pct: {:.2}",
            percentile(&finals, 0.05), percentile(&finals, 0.95)))
            .small().color(egui::Color32::from_rgb(100, 116, 139)));
    }
}

pub fn draw_heatmap(ui: &mut egui::Ui) {
    let n = SYMS.len();
    let mut rng = Lcg::new(7);
    let market: Vec<f64> = (0..120).map(|_| rng.next() * 2.0 - 1.0).collect();
    let series: Vec<Vec<f64>> = SYMS.iter().map(|s| synth_returns(s, 120, &market)).collect();

    let cell = 54.0_f32;
    let lw   = 54.0_f32;
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(lw + cell * n as f32, lw + cell * n as f32), egui::Sense::hover());
    let dim  = egui::Color32::from_rgb(100, 116, 139);
    let font = egui::FontId::new(9.5, egui::FontFamily::Proportional);
    let mono = egui::FontId::new(9.5, egui::FontFamily::Monospace);

    for (j, &sym) in SYMS.iter().enumerate() {
        ui.painter().text(
            egui::pos2(rect.left() + lw + cell * j as f32 + cell / 2.0, rect.top() + lw * 0.5),
            egui::Align2::CENTER_CENTER, sym, font.clone(), dim);
    }
    for i in 0..n {
        ui.painter().text(
            egui::pos2(rect.left() + lw * 0.5, rect.top() + lw + cell * i as f32 + cell / 2.0),
            egui::Align2::CENTER_CENTER, SYMS[i], font.clone(), dim);
        for j in 0..n {
            let r = correlation(&series[i], &series[j]);
            let cr = egui::Rect::from_min_size(
                egui::pos2(rect.left() + lw + cell * j as f32, rect.top() + lw + cell * i as f32),
                egui::vec2(cell - 1.0, cell - 1.0));
            ui.painter().rect_filled(cr, 3.0, heat_color(r as f32));
            let text_col = if r.abs() > 0.45 { egui::Color32::WHITE } else { egui::Color32::from_rgb(20, 30, 50) };
            ui.painter().text(cr.center(), egui::Align2::CENTER_CENTER,
                format!("{:.2}", r), mono.clone(), text_col);
        }
    }
}

fn heat_color(r: f32) -> egui::Color32 {
    let t = (r + 1.0) / 2.0;
    if t < 0.5 {
        let s = t * 2.0;
        egui::Color32::from_rgb((18.0 + s*12.0) as u8, (28.0 + s*18.0) as u8, (110.0 + s*15.0) as u8)
    } else {
        let s = (t - 0.5) * 2.0;
        egui::Color32::from_rgb((30.0 - s*12.0) as u8, (46.0 + s*160.0) as u8, (125.0 - s*75.0) as u8)
    }
}
