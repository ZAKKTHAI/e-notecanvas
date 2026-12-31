use crate::{export, renderer};
use eframe::egui;
use std::time::{Duration, Instant};

pub struct EEquation {
    latex: String,
    texture: Option<egui::TextureHandle>,
    svg: Option<String>,
    error: Option<String>,
    last_edit: Option<Instant>,
    status: String,
}

impl Default for EEquation {
    fn default() -> Self {
        Self {
            latex: r"\frac{-b \pm \sqrt{b^2-4ac}}{2a}".to_owned(),
            texture: None,
            svg: None,
            error: None,
            last_edit: Some(Instant::now()),
            status: "数式を準備しています".to_owned(),
        }
    }
}

impl EEquation {
    fn compile_if_due(&mut self, ctx: &egui::Context) {
        let Some(last_edit) = self.last_edit else {
            return;
        };

        if last_edit.elapsed() < Duration::from_millis(450) {
            ctx.request_repaint_after(Duration::from_millis(80));
            return;
        }

        self.last_edit = None;
        match renderer::render_latex(&self.latex) {
            Ok(rendered) => {
                let image = egui::ColorImage::from_rgba_premultiplied(
                    [rendered.width as usize, rendered.height as usize],
                    &rendered.rgba,
                );

                self.texture =
                    Some(ctx.load_texture("equation-preview", image, egui::TextureOptions::LINEAR));
                self.svg = Some(rendered.svg);
                self.error = None;
                self.status = "プレビュー更新済み".to_owned();
            }
            Err(error) => {
                self.error = Some(error);
                self.status = "数式にエラーがあります".to_owned();
            }
        }
    }

    fn export(&mut self, png: bool) {
        let Some(svg) = self.svg.as_deref() else {
            self.status = "先に数式を正常にレンダリングしてください".to_owned();
            return;
        };

        let (dialog, extension) = if png {
            (
                rfd::FileDialog::new().add_filter("PNG image", &["png"]),
                "png",
            )
        } else {
            (
                rfd::FileDialog::new().add_filter("SVG image", &["svg"]),
                "svg",
            )
        };

        if let Some(path) = dialog
            .set_file_name(format!("equation.{extension}"))
            .save_file()
        {
            let result = if png {
                export::save_png(&path, svg)
            } else {
                export::save_svg(&path, svg)
            };

            match result {
                Ok(()) => self.status = format!("保存しました: {}", path.display()),
                Err(error) => self.status = error,
            }
        }
    }
}

impl eframe::App for EEquation {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.compile_if_due(ctx);

        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("e-equation");
                ui.separator();
                ui.label("LaTeX → Equation Image");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("PNGを書き出す").clicked() {
                        self.export(true);
                    }
                    if ui.button("SVGを書き出す").clicked() {
                        self.export(false);
                    }
                });
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("LATEX SOURCE")
                    .strong()
                    .small()
                    .color(egui::Color32::GRAY),
            );

            let response = ui.add_sized(
                [ui.available_width(), 150.0],
                egui::TextEdit::multiline(&mut self.latex)
                    .font(egui::TextStyle::Monospace)
                    .desired_rows(6)
                    .hint_text(r"\frac{a}{b}"),
            );

            if response.changed() {
                self.last_edit = Some(Instant::now());
                self.status = "入力を検出しました…".to_owned();
            }

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("PREVIEW")
                        .strong()
                        .small()
                        .color(egui::Color32::GRAY),
                );
                ui.separator();
                ui.label(egui::RichText::new(&self.status).weak().small());
            });

            egui::Frame::new()
                .fill(egui::Color32::WHITE)
                .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_gray(220)))
                .inner_margin(egui::Margin::same(20))
                .show(ui, |ui| {
                    ui.set_min_height(300.0);
                    ui.set_width(ui.available_width());

                    if let Some(texture) = &self.texture {
                        let available = ui.available_size();
                        let original = texture.size_vec2();
                        let scale = (available.x / original.x)
                            .min(available.y / original.y)
                            .min(1.0)
                            .max(0.05);
                        let display_size = original * scale;

                        ui.vertical_centered(|ui| {
                            ui.add_space((available.y - display_size.y).max(0.0) * 0.5);
                            ui.image((texture.id(), display_size));
                        });
                    } else {
                        ui.vertical_centered(|ui| {
                            ui.add_space(110.0);
                            ui.label(
                                egui::RichText::new("数式プレビューがここに表示されます")
                                    .color(egui::Color32::from_gray(145)),
                            );
                        });
                    }
                });

            if let Some(error) = &self.error {
                ui.add_space(8.0);
                egui::Frame::new()
                    .fill(egui::Color32::from_rgb(255, 242, 242))
                    .inner_margin(10.0)
                    .show(ui, |ui| {
                        ui.colored_label(egui::Color32::from_rgb(170, 35, 35), "LaTeX Error");
                        ui.label(egui::RichText::new(error).monospace().small());
                    });
            }
        });
    }
}
