mod app;
mod export;
mod renderer;

use app::EEquation;
use eframe::egui;
use std::sync::Arc;

fn setup_japanese_font(ctx: &egui::Context) {
    let font_path = "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc";

    let font_data = std::fs::read(font_path).expect("Noto Sans CJK JP font not found");

    let mut fonts = egui::FontDefinitions::default();

    fonts.font_data.insert(
        "noto_sans_cjk".to_owned(),
        Arc::new(egui::FontData::from_owned(font_data)),
    );

    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, "noto_sans_cjk".to_owned());

    fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .insert(0, "noto_sans_cjk".to_owned());

    ctx.set_fonts(fonts);
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("e-equation")
            .with_inner_size([1000.0, 760.0])
            .with_min_inner_size([680.0, 520.0]),
        ..Default::default()
    };

    eframe::run_native(
        "e-equation",
        options,
        Box::new(|cc| {
            setup_japanese_font(&cc.egui_ctx);
            Ok(Box::new(EEquation::default()))
        }),
    )
}
