use eframe::egui;

/// A password input field with a show/hide toggle button.
pub fn password_field(ui: &mut egui::Ui, value: &mut String, visible: &mut bool) -> egui::Response {
    ui.horizontal(|ui| {
        let response = if *visible {
            ui.text_edit_singleline(value)
        } else {
            ui.add(egui::TextEdit::singleline(value).password(true))
        };

        if ui.button(if *visible { "Hide" } else { "Show" }).clicked() {
            *visible = !*visible;
        }

        response
    })
    .inner
}
