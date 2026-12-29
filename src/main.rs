mod app;
mod model;
mod storage;

use app::{setup_japanese_font, ENoteCanvas};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("e-notecanvas")
            .with_inner_size([1180.0, 820.0])
            .with_min_inner_size([800.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "e-notecanvas",
        options,
        Box::new(|cc| {
            setup_japanese_font(&cc.egui_ctx);
            Ok(Box::new(ENoteCanvas::new()))
        }),
    )
}
