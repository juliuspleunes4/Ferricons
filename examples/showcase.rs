//! Renders every icon in one grid. Used for the README hero image.
//!
//!     cargo run --release --example showcase
//!
//! `SHOWCASE_SHOT=out.png` saves a screenshot and quits, `SHOWCASE_DARK=1` picks the dark look.

use eframe::egui::{self, Color32, Rect, Vec2};
use ferricons::{icons, Weight};

struct Showcase {
    dark: bool,
    shot: Option<String>,
    frames: u32,
}

impl eframe::App for Showcase {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let (bg, fg) = if self.dark {
            (
                Color32::from_rgb(0x0d, 0x11, 0x17),
                Color32::from_rgb(0xe6, 0xed, 0xf3),
            )
        } else {
            (Color32::WHITE, Color32::from_rgb(0x1f, 0x23, 0x28))
        };
        let accent = Color32::from_rgb(0xF7, 0x4C, 0x00);

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(bg))
            .show(ui, |ui| {
                let (cell, size, pad) = (46.0, 28.0, 20.0);
                let cols = ((ui.available_width() - pad * 2.0) / cell).floor() as usize;
                let origin = ui.min_rect().min + Vec2::splat(pad);
                for (i, (name, icon)) in icons::ALL.iter().enumerate() {
                    let (c, r) = (i % cols, i / cols);
                    let center = origin
                        + Vec2::new(c as f32 * cell, r as f32 * cell)
                        + Vec2::splat(cell / 2.0);
                    let color = if *name == "crab" { accent } else { fg };
                    icon.paint_weighted(
                        ui.painter(),
                        Rect::from_center_size(center, Vec2::splat(size)),
                        color,
                        Weight::Regular,
                    );
                }
            });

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

fn main() -> eframe::Result {
    let dark = std::env::var("SHOWCASE_DARK").is_ok();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 620.0])
            .with_title("ferricons"),
        ..Default::default()
    };
    eframe::run_native(
        "ferricons showcase",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_theme(if dark {
                egui::Theme::Dark
            } else {
                egui::Theme::Light
            });
            Ok(Box::new(Showcase {
                dark,
                shot: std::env::var("SHOWCASE_SHOT").ok(),
                frames: 0,
            }))
        }),
    )
}
