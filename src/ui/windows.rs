use eframe::egui;

pub fn show_settings(ctx: &egui::Context, visible: &mut bool, sidebar_open: &mut bool) {
    if !*visible { return; }
    egui::Window::new("Settings")
        .collapsible(false).resizable(false).default_width(320.0)
        .show(ctx, |ui| {
            ui.heading("Appearance");
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("Theme:");
                if ui.button("Dark").clicked()  { ctx.set_visuals(egui::Visuals::dark()); }
                if ui.button("Light").clicked() { ctx.set_visuals(egui::Visuals::light()); }
            });
            ui.add_space(12.0);
            ui.heading("Layout");
            ui.separator();
            ui.checkbox(sidebar_open, "Show Sidebar");
            ui.add_space(16.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                if ui.button("Close").clicked() { *visible = false; }
            });
        });
}

pub fn show_about(ctx: &egui::Context, visible: &mut bool) {
    if !*visible { return; }
    egui::Window::new("About")
        .collapsible(false).resizable(false).default_width(280.0)
        .show(ctx, |ui| {
            ui.heading("Trading Platform");
            ui.add_space(4.0);
            ui.label("Version 0.1.0");
            ui.add_space(8.0);
            ui.label("Built with Rust + egui.");
            ui.add_space(16.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                if ui.button("Close").clicked() { *visible = false; }
            });
        });
}
