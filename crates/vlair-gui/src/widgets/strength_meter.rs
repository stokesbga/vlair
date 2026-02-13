use eframe::egui;
use vlair_core::password_gen::estimate_strength;

/// Render a visual password strength indicator bar.
pub fn strength_meter(ui: &mut egui::Ui, password: &str) {
    let strength = estimate_strength(password);
    let (label, color) = match strength {
        0 => ("Very Weak", egui::Color32::from_rgb(220, 50, 50)),
        1 => ("Weak", egui::Color32::from_rgb(220, 140, 50)),
        2 => ("Fair", egui::Color32::from_rgb(220, 200, 50)),
        3 => ("Strong", egui::Color32::from_rgb(100, 200, 50)),
        _ => ("Very Strong", egui::Color32::from_rgb(50, 180, 50)),
    };

    let fill_ratio = (strength as f32 + 1.0) / 5.0;

    ui.horizontal(|ui| {
        let available = ui.available_width() - 80.0;
        let bar_width = available.max(100.0);
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(bar_width, 8.0),
            egui::Sense::hover(),
        );

        ui.painter().rect_filled(
            rect,
            4.0,
            egui::Color32::from_gray(60),
        );
        let filled = egui::Rect::from_min_size(
            rect.min,
            egui::vec2(rect.width() * fill_ratio, rect.height()),
        );
        ui.painter().rect_filled(filled, 4.0, color);

        ui.label(egui::RichText::new(label).color(color).small());
    });
}
