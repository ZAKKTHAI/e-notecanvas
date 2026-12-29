use crate::{
    model::{Block, Document},
    storage,
};
use eframe::egui::{self, Align, Color32, FontId, Layout, RichText, Stroke};
use std::time::{Duration, Instant};

pub struct ENoteCanvas {
    document: Document,
    dirty_since: Option<Instant>,
    save_status: String,
    load_error: Option<String>,
}

pub fn setup_japanese_font(ctx: &egui::Context) {
    let font_data = std::fs::read("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc")
        .expect("Failed to load Japanese font");

    let mut fonts = egui::FontDefinitions::default();

    fonts.font_data.insert(
        "noto_sans_cjk".to_owned(),
        egui::FontData::from_owned(font_data).into(),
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

impl ENoteCanvas {
    pub fn new() -> Self {
        match storage::load() {
            Ok(document) => Self {
                document,
                dirty_since: None,
                save_status: "保存済み".to_owned(),
                load_error: None,
            },
            Err(error) => Self {
                document: Document::default(),
                dirty_since: None,
                save_status: "未保存".to_owned(),
                load_error: Some(error),
            },
        }
    }

    fn changed(&mut self) {
        self.dirty_since = Some(Instant::now());
        self.save_status = "変更あり".to_owned();
    }

    fn add_text(&mut self) {
        self.document.blocks.push(Block::Text {
            id: uuid::Uuid::new_v4().to_string(),
            content: String::new(),
        });
        self.changed();
    }

    fn add_math(&mut self) {
        self.document.blocks.push(Block::Math {
            id: uuid::Uuid::new_v4().to_string(),
            latex: r"\frac{a}{b}".to_owned(),
        });
        self.changed();
    }

    fn save_if_due(&mut self, ctx: &egui::Context) {
        if let Some(changed_at) = self.dirty_since {
            if changed_at.elapsed() >= Duration::from_millis(600) {
                match storage::save(&self.document) {
                    Ok(()) => {
                        self.save_status = "保存済み".to_owned();
                        self.dirty_since = None;
                    }
                    Err(error) => {
                        self.save_status = format!("保存失敗: {error}");
                        self.dirty_since = None;
                    }
                }
            } else {
                ctx.request_repaint_after(Duration::from_millis(100));
            }
        }
    }

    fn draw_dot_grid(ui: &egui::Ui, rect: egui::Rect) {
        let painter = ui.painter().with_clip_rect(rect);
        let spacing = 18.0;
        let dot = Color32::from_rgb(211, 216, 219);
        let mut x = rect.left() + 8.0;
        while x < rect.right() {
            let mut y = rect.top() + 8.0;
            while y < rect.bottom() {
                painter.circle_filled(egui::pos2(x, y), 0.85, dot);
                y += spacing;
            }
            x += spacing;
        }
    }
}

impl eframe::App for ENoteCanvas {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.save_if_due(ctx);

        egui::TopBottomPanel::top("topbar").show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                ui.label(RichText::new("e-notecanvas").strong().size(17.0));
                ui.separator();
                let title = ui.add(
                    egui::TextEdit::singleline(&mut self.document.title)
                        .desired_width(260.0)
                        .hint_text("ノートタイトル"),
                );
                if title.changed() {
                    self.changed();
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(&self.save_status).color(Color32::from_rgb(105, 135, 120)),
                    );
                });
            });
        });

        egui::SidePanel::left("sidebar")
            .default_width(190.0)
            .resizable(true)
            .show(ctx, |ui| {
                ui.add_space(12.0);
                ui.label(
                    RichText::new("WORKSPACE")
                        .small()
                        .strong()
                        .color(Color32::GRAY),
                );
                ui.add_space(8.0);
                let _ = ui.selectable_label(true, "▤  マイノート");
                ui.add_space(24.0);
                ui.label(RichText::new("PAGES").small().strong().color(Color32::GRAY));
                ui.add_space(8.0);
                let _ = ui.selectable_label(true, "01  無題のページ");
                ui.add_space(12.0);
                ui.separator();
                ui.label(RichText::new("MVP: 単一ページ").small().weak());
                if let Some(error) = &self.load_error {
                    ui.add_space(12.0);
                    ui.colored_label(Color32::LIGHT_RED, format!("読込エラー: {error}"));
                }
            });

        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("＋ テキスト").clicked() {
                    self.add_text();
                }
                if ui.button("ƒx 数式").clicked() {
                    self.add_math();
                }
                ui.separator();
                ui.label(RichText::new("DOT GRID  ·  A4相当").small().weak());
            });
        });

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(Color32::from_rgb(235, 237, 240)))
            .show(ctx, |ui| {
                egui::ScrollArea::both()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_space(26.0);
                        ui.horizontal(|ui| {
                            ui.add_space(35.0);
                            egui::Frame::new()
                                .fill(Color32::from_rgb(255, 254, 249))
                                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(225, 225, 220)))
                                .inner_margin(egui::Margin::same(48))
                                .show(ui, |ui| {
                                    ui.set_min_width(500.0);
                                    ui.set_min_height(760.0);

                                    let page_rect = ui.min_rect();
                                    Self::draw_dot_grid(ui, page_rect);

                                    ui.label(
                                        RichText::new("MY NOTEBOOK  /  PAGE 01")
                                            .size(9.0)
                                            .color(Color32::from_rgb(155, 160, 162)),
                                    );
                                    ui.add_space(25.0);

                                    let mut remove_index = None;
                                    let mut any_changed = false;

                                    for (index, block) in
                                        self.document.blocks.iter_mut().enumerate()
                                    {
                                        let block_id = block.id().to_owned();

                                        ui.push_id(block_id, |ui| {
                                            ui.horizontal(|ui| {
                                                let kind = match block {
                                                    Block::Text { .. } => "TEXT",
                                                    Block::Math { .. } => "LATEX",
                                                };
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{kind} · {:02}",
                                                        index + 1
                                                    ))
                                                    .size(9.0)
                                                    .color(Color32::GRAY),
                                                );
                                                ui.with_layout(
                                                    Layout::right_to_left(Align::Center),
                                                    |ui| {
                                                        if ui.small_button("×").clicked() {
                                                            remove_index = Some(index);
                                                        }
                                                    },
                                                );
                                            });

                                            match block {
                                                Block::Text { content, .. } => {
                                                    let response = ui.add(
                                                        egui::TextEdit::multiline(content)
                                                            .desired_width(f32::INFINITY)
                                                            .desired_rows(3)
                                                            .font(FontId::proportional(15.0))
                                                            .hint_text("テキストを入力..."),
                                                    );
                                                    any_changed |= response.changed();
                                                }
                                                Block::Math { latex, .. } => {
                                                    egui::Frame::new()
                                                        .fill(Color32::from_rgb(248, 248, 246))
                                                        .stroke(Stroke::new(
                                                            1.0_f32,
                                                            Color32::from_rgb(226, 229, 231),
                                                        ))
                                                        .inner_margin(10.0)
                                                        .show(ui, |ui| {
                                                            ui.label(
                                                                RichText::new("LaTeX SOURCE")
                                                                    .size(8.0)
                                                                    .color(Color32::GRAY),
                                                            );
                                                            let response = ui.add(
                                                                egui::TextEdit::multiline(latex)
                                                                    .desired_width(f32::INFINITY)
                                                                    .desired_rows(2)
                                                                    .font(FontId::monospace(13.0))
                                                                    .hint_text(r"\frac{a}{b}"),
                                                            );
                                                            any_changed |= response.changed();
                                                            ui.add_space(5.0);
                                                            ui.label(
                                                                RichText::new("PREVIEW (MVP)")
                                                                    .size(8.0)
                                                                    .color(Color32::GRAY),
                                                            );
                                                            ui.label(
                                                                RichText::new(latex.as_str())
                                                                    .font(FontId::monospace(14.0))
                                                                    .color(Color32::from_rgb(
                                                                        45, 60, 75,
                                                                    )),
                                                            );
                                                        });
                                                }
                                            }
                                        });
                                        ui.add_space(12.0);
                                    }

                                    if let Some(index) = remove_index {
                                        self.document.blocks.remove(index);
                                        any_changed = true;
                                    }

                                    if any_changed {
                                        self.changed();
                                    }

                                    if ui.link("＋ ここにテキストを追加").clicked() {
                                        self.add_text();
                                    }
                                    ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                                        ui.label(
                                            RichText::new("1").size(10.0).color(Color32::GRAY),
                                        );
                                    });
                                });
                        });
                        ui.add_space(30.0);
                    });
            });
    }
}
