use eframe::egui;

#[derive(Clone, Copy)]
pub struct Palette {
    pub header_bg:     egui::Color32,
    pub header_hover:  egui::Color32,
    pub header_down:   egui::Color32,
    pub header_border: egui::Color32,
    pub header_fg:     egui::Color32,
    pub accent:        egui::Color32,
    pub filter_bg:     egui::Color32,
    pub filter_border: egui::Color32,
    pub filter_fg:     egui::Color32,
    pub row_num_fg:    egui::Color32,
    pub row_even:      egui::Color32,
    pub row_odd:       egui::Color32,
}

impl Palette {
    pub fn new() -> Self {
        Self {
            header_bg:     egui::Color32::from_rgb(22,  32,  51),
            header_hover:  egui::Color32::from_rgb(34,  47,  70),
            header_down:   egui::Color32::from_rgb(44,  60,  88),
            header_border: egui::Color32::from_rgb(55,  72,  99),
            header_fg:     egui::Color32::from_rgb(203, 213, 225),
            accent:        egui::Color32::from_rgb(96,  165, 250),
            filter_bg:     egui::Color32::from_rgb(14,  20,  33),
            filter_border: egui::Color32::from_rgb(55,  72,  99),
            filter_fg:     egui::Color32::from_rgb(148, 163, 184),
            row_num_fg:    egui::Color32::from_rgb(71,  85,  105),
            row_even:      egui::Color32::from_rgb(13,  19,  31),
            row_odd:       egui::Color32::from_rgb(18,  26,  41),
        }
    }
}

#[derive(Clone, Default)]
pub struct TableState {
    pub column_order:   Vec<usize>,
    pub drag_source:    Option<usize>,
    pub drag_target:    Option<usize>,
    pub col_lefts:      Vec<f32>,
    pub last_col_right: f32,
    pub header_top:     f32,
    pub header_bottom:  f32,
}

pub struct ColInfo {
    pub header:        String,
    pub initial_width: f32,
    pub orig_idx:      usize,
}
