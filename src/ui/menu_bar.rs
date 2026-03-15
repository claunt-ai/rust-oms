use eframe::egui;
use super::palette::*;

pub enum MenuEvent {
    ToggleSidebar,
    OpenWorkroom(usize),
    CloseAll,
    ShowSettings,
    ShowAbout,
    Status(String),
}

pub fn show(
    ctx: &egui::Context,
    sidebar_open: bool,
    workroom_names: &[String],
    open_tabs: &[usize],
) -> Option<MenuEvent> {
    let mut event = None;
    egui::TopBottomPanel::top("menu_bar")
        .frame(egui::Frame::none().fill(HEADER_BG).inner_margin(egui::Margin::symmetric(4.0, 0.0)))
        .show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    for (lbl, msg) in [
                        ("New Workroom", "New Workroom — not yet implemented"),
                        ("Export CSV",   "Export CSV — not yet implemented"),
                        ("Export PDF",   "Export PDF — not yet implemented"),
                    ] {
                        if ui.button(lbl).clicked() { ui.close_menu(); event = Some(MenuEvent::Status(msg.into())); }
                    }
                    ui.separator();
                    if ui.button("Close All Tabs").clicked() { ui.close_menu(); event = Some(MenuEvent::CloseAll); }
                    ui.separator();
                    if ui.button("Exit").clicked() { ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
                });

                ui.menu_button("Views", |ui| {
                    let lbl = if sidebar_open { "Hide Sidebar    Ctrl+K" } else { "Show Sidebar    Ctrl+K" };
                    if ui.button(lbl).clicked() { ui.close_menu(); event = Some(MenuEvent::ToggleSidebar); }
                    ui.separator();
                    ui.label(egui::RichText::new("Open Workroom").small().color(egui::Color32::GRAY));
                    for (i, name) in workroom_names.iter().enumerate() {
                        let is_open = open_tabs.contains(&i);
                        let l = if is_open { egui::RichText::new(name).color(OPEN_DOT) } else { egui::RichText::new(name) };
                        if ui.button(l).clicked() { ui.close_menu(); event = Some(MenuEvent::OpenWorkroom(i)); }
                    }
                });

                ui.menu_button("Reports", |ui| {
                    for (lbl, msg) in [
                        ("Daily P&L Summary",    "Daily P&L Summary — not yet implemented"),
                        ("Trade Blotter Export", "Trade Blotter Export — not yet implemented"),
                        ("Risk Report",          "Risk Report — not yet implemented"),
                        ("Scheduled Reports...", "Scheduled Reports — not yet implemented"),
                    ] {
                        if ui.button(lbl).clicked() { ui.close_menu(); event = Some(MenuEvent::Status(msg.into())); }
                    }
                });

                ui.menu_button("Help", |ui| {
                    if ui.button("Documentation").clicked()    { ui.close_menu(); event = Some(MenuEvent::Status("Documentation — not yet implemented".into())); }
                    if ui.button("Keyboard Shortcuts").clicked(){ ui.close_menu(); event = Some(MenuEvent::Status("Ctrl+K — toggle sidebar".into())); }
                    ui.separator();
                    if ui.button("About").clicked() { ui.close_menu(); event = Some(MenuEvent::ShowAbout); }
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Settings").clicked() { event = Some(MenuEvent::ShowSettings); }
                });
            });
        });
    event
}
