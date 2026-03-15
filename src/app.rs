use eframe::egui;
use crate::workrooms::{all_workrooms, Workroom};
use crate::ui::{menu_bar, sidebar, tab_bar, top_bar, windows};
use crate::ui::menu_bar::MenuEvent;
use crate::ui::tab_bar::TabEvent;
use crate::ui::top_bar::TopBarEvent;
use crate::ui::palette::*;

pub struct MyApp {
    sidebar_open:   bool,
    workrooms:      Vec<Box<dyn Workroom>>,
    open_tabs:      Vec<usize>,
    active_tab:     Option<usize>,
    show_settings:  bool,
    show_about:     bool,
    status_message: Option<String>,
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            sidebar_open: true,
            workrooms:    all_workrooms(),
            open_tabs:    Vec::new(),
            active_tab:   None,
            show_settings: false,
            show_about:    false,
            status_message: None,
        }
    }
}

impl MyApp {
    fn open_workroom(&mut self, idx: usize) {
        if let Some(pos) = self.open_tabs.iter().position(|&i| i == idx) {
            self.active_tab = Some(pos);
        } else {
            self.open_tabs.push(idx);
            self.active_tab = Some(self.open_tabs.len() - 1);
        }
    }

    fn close_tab(&mut self, pos: usize) {
        self.open_tabs.remove(pos);
        self.active_tab = if self.open_tabs.is_empty() { None }
            else { Some(pos.saturating_sub(1).min(self.open_tabs.len() - 1)) };
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::K)) {
            self.sidebar_open = !self.sidebar_open;
        }

        let names: Vec<String> = self.workrooms.iter().map(|w| w.name().to_owned()).collect();
        if let Some(ev) = menu_bar::show(ctx, self.sidebar_open, &names, &self.open_tabs) {
            match ev {
                MenuEvent::ToggleSidebar   => self.sidebar_open = !self.sidebar_open,
                MenuEvent::OpenWorkroom(i) => self.open_workroom(i),
                MenuEvent::CloseAll        => { self.open_tabs.clear(); self.active_tab = None; }
                MenuEvent::ShowSettings    => self.show_settings = !self.show_settings,
                MenuEvent::ShowAbout       => self.show_about = true,
                MenuEvent::Status(msg)     => self.status_message = Some(msg),
            }
        }

        if let Some(ev) = top_bar::show(ctx, self.status_message.as_deref()) {
            match ev {
                TopBarEvent::ToggleSidebar => self.sidebar_open = !self.sidebar_open,
                TopBarEvent::DismissStatus => self.status_message = None,
            }
        }

        windows::show_settings(ctx, &mut self.show_settings, &mut self.sidebar_open);
        windows::show_about(ctx, &mut self.show_about);

        if self.sidebar_open {
            let items: Vec<(String, bool)> = self.workrooms.iter().enumerate()
                .map(|(i, w)| (w.name().to_owned(), self.open_tabs.contains(&i)))
                .collect();
            let active_room = self.active_tab.and_then(|t| self.open_tabs.get(t).copied());
            if let Some(i) = sidebar::show(ctx, &items, active_room) {
                self.open_workroom(i);
            }
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(BG))
            .show(ctx, |ui| {
                if self.open_tabs.is_empty() {
                    ui.centered_and_justified(|ui| {
                        ui.label(egui::RichText::new("Open a workroom from the sidebar or Views menu")
                            .color(TEXT_DIM).size(16.0));
                    });
                    return;
                }
                let tab_names: Vec<String> = self.open_tabs.iter()
                    .map(|&ri| self.workrooms[ri].name().to_owned()).collect();
                match tab_bar::show(ui, &tab_names, self.active_tab) {
                    Some(TabEvent::Close(pos))    => { self.close_tab(pos); return; }
                    Some(TabEvent::Activate(pos)) => self.active_tab = Some(pos),
                    None => {}
                }
                ui.add_space(4.0);
                if let Some(pos) = self.active_tab {
                    if let Some(&ri) = self.open_tabs.get(pos) {
                        self.workrooms[ri].ui(ui);
                    }
                }
            });
    }
}
