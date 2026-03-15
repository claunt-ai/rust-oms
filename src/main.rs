mod app;
mod components;
mod ui;
mod workrooms;

use eframe::egui;

fn load_icon() -> egui::viewport::IconData {
    let bytes = include_bytes!("assets/logo.png");
    let img   = image::load_from_memory(bytes).expect("valid logo.png").into_rgba8();
    let (w, h) = img.dimensions();
    egui::viewport::IconData { rgba: img.into_raw(), width: w, height: h }
}

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_icon(load_icon()),
        ..Default::default()
    };
    eframe::run_native(
        "Trading Platform Prototype",
        options,
        Box::new(|cc| {
            let mut visuals = egui::Visuals::dark();
            let bg = egui::Color32::from_rgb(10, 16, 28);
            visuals.panel_fill  = bg;
            visuals.window_fill = bg;
            cc.egui_ctx.set_visuals(visuals);
            Box::new(app::MyApp::default())
        }),
    )
}
