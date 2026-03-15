use eframe::egui;
use super::Workroom;
use super::blotter_header;
use super::broker_blotter::BrokerBlotterSection;
use super::fill_blotter::FillBlotterSection;

pub struct Blotter {
    broker:      BrokerBlotterSection,
    fill:        FillBlotterSection,
    broker_open: bool,
    fill_open:   bool,
}

impl Default for Blotter {
    fn default() -> Self {
        Self { broker: BrokerBlotterSection::default(), fill: FillBlotterSection::default(),
               broker_open: true, fill_open: true }
    }
}

impl Workroom for Blotter {
    fn name(&self) -> &str { "Blotter" }

    fn ui(&mut self, ui: &mut egui::Ui) {
        egui::Frame::none()
            .fill(egui::Color32::from_rgb(10, 16, 28))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let (total, buys, sells, notional) = self.broker.summary();
                    blotter_header::show(ui, "Broker Blotter", &[
                        ("Orders",   format!("{}", total)),
                        ("Buy",      format!("{}", buys)),
                        ("Sell",     format!("{}", sells)),
                        ("Notional", format!("${:.0}", notional)),
                    ], &mut self.broker_open);
                    if self.broker_open {
                        egui::Frame::none()
                            .inner_margin(egui::Margin { left: 0.0, right: 0.0, top: 4.0, bottom: 8.0 })
                            .show(ui, |ui| { self.broker.ui(ui); });
                    }

                    let (total, buys, sells, commission) = self.fill.summary();
                    blotter_header::show(ui, "Fill Blotter", &[
                        ("Fills",      format!("{}", total)),
                        ("Buy",        format!("{}", buys)),
                        ("Sell",       format!("{}", sells)),
                        ("Commission", format!("${:.2}", commission)),
                    ], &mut self.fill_open);
                    if self.fill_open {
                        egui::Frame::none()
                            .inner_margin(egui::Margin { left: 0.0, right: 0.0, top: 4.0, bottom: 8.0 })
                            .show(ui, |ui| { self.fill.ui(ui); });
                    }
                });
            });
    }
}
