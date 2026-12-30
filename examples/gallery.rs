//! Browse every icon, tweak size and weight, click a tile to copy its constant name.
//!
//!     cargo run --release --example gallery
//!
//! Set `GALLERY_SHOT=out.png` (and optionally `GALLERY_DARK=1`, `GALLERY_PAGE=n`)
//! to save a screenshot of the window and quit.

use eframe::egui::{self, Color32, RichText, Sense, Vec2};
use ferricons::{icons, IconButton, UiIconExt, Weight};

struct Gallery {
    size: f32,
    weight: f32,
    filter: String,
    dark: bool,
    toggle: bool,
    tab: usize,
    shot: Option<String>,
    page: f32,
    frames: u32,
    copied: Option<&'static str>,
}

impl Gallery {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let dark = std::env::var("GALLERY_DARK").is_ok();
        cc.egui_ctx.set_theme(if dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        });
        cc.egui_ctx.all_styles_mut(|s| {
            s.spacing.item_spacing = Vec2::new(8.0, 8.0);
        });
        Self {
            size: std::env::var("GALLERY_SIZE")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(28.0),
            weight: 1.5,
            filter: std::env::var("GALLERY_FILTER").unwrap_or_default(),
            dark,
            toggle: true,
            tab: 0,
            shot: std::env::var("GALLERY_SHOT").ok(),
            page: std::env::var("GALLERY_PAGE")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(0.0),
            frames: 0,
            copied: None,
        }
    }
}

impl eframe::App for Gallery {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        egui::Panel::top("top").show(ui, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.heading("ferricons");
                ui.label(RichText::new(format!("{} icons", icons::ALL.len())).weak());
                ui.add_space(16.0);

                ui.icon(icons::SEARCH);
                ui.add(
                    egui::TextEdit::singleline(&mut self.filter)
                        .hint_text("Search")
                        .desired_width(140.0),
                );

                ui.add_space(12.0);
                ui.label("Size");
                ui.add(egui::Slider::new(&mut self.size, 12.0..=64.0).show_value(false));
                ui.label("Weight");
                ui.add(egui::Slider::new(&mut self.weight, 1.0..=2.5).show_value(false));

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let theme = if self.dark { icons::SUN } else { icons::MOON };
                    if ui
                        .add(IconButton::new(theme))
                        .on_hover_text("Toggle theme")
                        .clicked()
                    {
                        self.dark = !self.dark;
                        ctx.set_theme(if self.dark {
                            egui::Theme::Dark
                        } else {
                            egui::Theme::Light
                        });
                    }
                    if let Some(name) = self.copied {
                        ui.label(RichText::new(format!("copied icons::{name}")).weak());
                    }
                });
            });
            ui.add_space(6.0);
        });

        egui::CentralPanel::default().show(ui, |ui| {
            let mut scroll = egui::ScrollArea::vertical().auto_shrink([false; 2]);
            if self.shot.is_some() {
                scroll = scroll.vertical_scroll_offset(self.page);
            }
            scroll.show(ui, |ui| {
                ui.add_space(4.0);
                specimen(ui, self.size, self.weight, &mut self.toggle, &mut self.tab);
                ui.add_space(12.0);

                let needle = self.filter.to_lowercase();
                let tile = Vec2::new(92.0, 40.0 + self.size.max(24.0));
                for (category, items) in icons::CATEGORIES {
                    let shown: Vec<_> = items.iter().filter(|(n, _)| n.contains(&needle)).collect();
                    if shown.is_empty() {
                        continue;
                    }
                    ui.add_space(8.0);
                    ui.label(RichText::new(*category).strong().weak());
                    ui.add_space(2.0);
                    ui.horizontal_wrapped(|ui| {
                        for (name, icon) in shown {
                            let (rect, resp) = ui.allocate_exact_size(tile, Sense::click());
                            let v = ui.style().interact(&resp);
                            let bg = if resp.hovered() {
                                ui.visuals().widgets.hovered.weak_bg_fill
                            } else {
                                ui.visuals().faint_bg_color
                            };
                            ui.painter().rect_filled(rect, 10.0, bg);
                            let icon_rect = egui::Rect::from_center_size(
                                rect.center_top()
                                    + Vec2::new(0.0, 8.0 + self.size.max(24.0) / 2.0 + 6.0),
                                Vec2::splat(self.size),
                            );
                            icon.paint_weighted(
                                ui.painter(),
                                icon_rect,
                                v.fg_stroke.color,
                                Weight::Custom(self.weight),
                            );
                            ui.painter().text(
                                rect.center_bottom() - Vec2::new(0.0, 12.0),
                                egui::Align2::CENTER_CENTER,
                                name,
                                egui::FontId::proportional(10.5),
                                ui.visuals().weak_text_color(),
                            );
                            if resp.clicked() {
                                let ident = name.to_uppercase().replace('-', "_");
                                ui.ctx().copy_text(format!("icons::{ident}"));
                                self.copied = Some(Box::leak(ident.into_boxed_str()));
                            }
                        }
                    });
                }
            });
        });

        // Screenshot mode for docs and CI.
        if let Some(path) = self.shot.clone() {
            self.frames += 1;
            ctx.request_repaint();
            if self.frames == 8 {
                ctx.request_screenshot(move |img| {
                    image::save_buffer(
                        &path,
                        img.as_raw(),
                        img.width() as u32,
                        img.height() as u32,
                        image::ColorType::Rgba8,
                    )
                    .expect("save screenshot");
                    std::process::exit(0);
                });
            }
        }
    }
}

/// A strip that shows the icons in context: sizes, buttons, toggles, colours.
fn specimen(ui: &mut egui::Ui, size: f32, weight: f32, toggle: &mut bool, tab: &mut usize) {
    egui::Frame::group(ui.style())
        .corner_radius(10.0)
        .inner_margin(14.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("In context").strong().weak());
            ui.add_space(6.0);

            ui.horizontal(|ui| {
                for s in [12.0, 16.0, 20.0, 24.0, 32.0, 48.0] {
                    ui.add(icons::SETTINGS.size(s).weight(Weight::Custom(weight)));
                }
                ui.separator();
                for c in [
                    Color32::from_rgb(0xE5, 0x48, 0x4D),
                    Color32::from_rgb(0xF7, 0x6B, 0x15),
                    Color32::from_rgb(0x30, 0xA4, 0x6C),
                    Color32::from_rgb(0x3E, 0x63, 0xDD),
                    Color32::from_rgb(0x8E, 0x4E, 0xC6),
                ] {
                    ui.add(
                        icons::HEART
                            .size(size)
                            .color(c)
                            .weight(Weight::Custom(weight)),
                    );
                }
                ui.separator();
                ui.add_enabled(false, IconButton::new(icons::LOCK).frame(true));
                ui.label(RichText::new("disabled").weak());
            });

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.add(IconButton::new(icons::PLUS).text("New").frame(true));
                ui.add(IconButton::new(icons::SAVE).text("Save").frame(true));
                ui.add(IconButton::new(icons::DOWNLOAD).text("Export"));
                ui.add(
                    IconButton::new(icons::TRASH)
                        .text("Delete")
                        .color(Color32::from_rgb(0xE5, 0x48, 0x4D)),
                );
                ui.separator();
                for (i, icon) in [
                    icons::HOME,
                    icons::SEARCH,
                    icons::BELL,
                    icons::USER,
                    icons::SETTINGS,
                ]
                .into_iter()
                .enumerate()
                {
                    if ui.add(IconButton::new(icon).selected(*tab == i)).clicked() {
                        *tab = i;
                    }
                }
                ui.separator();
                let t = if *toggle {
                    icons::TOGGLE_ON
                } else {
                    icons::TOGGLE_OFF
                };
                if ui.add(IconButton::new(t).size(28.0)).clicked() {
                    *toggle = !*toggle;
                }
                let c = if *toggle {
                    icons::CHECK_SQUARE
                } else {
                    icons::SQUARE
                };
                if ui.add(IconButton::new(c).text("Remember me")).clicked() {
                    *toggle = !*toggle;
                }
            });

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.icon_label(icons::INFO, "Inline label");
                ui.icon_label(icons::ALERT_TRIANGLE, "Warning");
                ui.icon_label(icons::CHECK_CIRCLE, "All good");
            });
        });
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([
                1040.0,
                std::env::var("GALLERY_H")
                    .ok()
                    .and_then(|h| h.parse().ok())
                    .unwrap_or(820.0),
            ])
            .with_title("ferricons gallery"),
        ..Default::default()
    };
    eframe::run_native(
        "ferricons gallery",
        options,
        Box::new(|cc| Ok(Box::new(Gallery::new(cc)))),
    )
}
