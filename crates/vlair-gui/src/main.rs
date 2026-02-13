mod app;
mod state;
mod views;
mod widgets;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([900.0, 600.0])
            .with_min_inner_size([600.0, 400.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Vlair Password Manager",
        options,
        Box::new(|cc| Ok(Box::new(app::VlairApp::new(cc)))),
    )
}
