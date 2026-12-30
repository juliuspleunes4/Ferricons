//! egui integration: painting, a plain icon widget and an icon button.

use crate::{Icon, Prim, Weight, DOT_RADIUS, GRID};
use egui::{
    pos2, vec2, Color32, Painter, Pos2, Rect, Response, Role, Sense, Shape, Stroke, TextStyle, Ui,
    Vec2, Widget, WidgetInfo, WidgetText,
};

impl Icon {
    /// Paints the icon into `rect` (the shorter side decides the size) with the
    /// default [`Weight::Regular`] stroke.
    pub fn paint(self, painter: &Painter, rect: Rect, color: Color32) {
        self.paint_weighted(painter, rect, color, Weight::Regular);
    }

    /// Paints the icon into `rect` with a custom stroke weight.
    pub fn paint_weighted(self, painter: &Painter, rect: Rect, color: Color32, weight: Weight) {
        let size = rect.width().min(rect.height());
        let origin = rect.center() - Vec2::splat(size / 2.0);
        let s = size / GRID;
        let w = weight.units() * s;
        let stroke = Stroke::new(w, color);
        let to_screen = |p: [f32; 2]| pos2(origin.x + p[0] * s, origin.y + p[1] * s);

        self.walk(s, |prim| match prim {
            Prim::Path { points, closed } => {
                let pts: Vec<Pos2> = points.iter().map(|&p| to_screen(p)).collect();
                for (run, run_closed) in split_reversals(pts, closed) {
                    if w >= ROUND_JOIN_MIN_WIDTH {
                        round_joins(painter, &run, run_closed, w, color);
                    }
                    if run_closed {
                        painter.add(Shape::closed_line(run, stroke));
                    } else {
                        // Round caps: egui strokes have butt ends.
                        let (a, b) = (run[0], run[run.len() - 1]);
                        painter.add(Shape::line(run, stroke));
                        painter.add(Shape::circle_filled(a, w / 2.0, color));
                        painter.add(Shape::circle_filled(b, w / 2.0, color));
                    }
                }
            }
            Prim::Circle { center, radius } => {
                painter.add(Shape::circle_stroke(to_screen(center), radius * s, stroke));
            }
            Prim::Dot { center } => {
                painter.add(Shape::circle_filled(
                    to_screen(center),
                    w * DOT_RADIUS,
                    color,
                ));
            }
        });
    }

    /// Turns the icon into a widget with a custom size.
    pub fn size(self, size: f32) -> IconWidget {
        IconWidget::new(self).size(size)
    }

    /// Turns the icon into a widget with a custom colour.
    pub fn color(self, color: Color32) -> IconWidget {
        IconWidget::new(self).color(color)
    }

    /// Turns the icon into a widget with a custom stroke weight.
    pub fn weight(self, weight: impl Into<Weight>) -> IconWidget {
        IconWidget::new(self).weight(weight)
    }
}

/// Below this stroke width (in points) joins are too small to see, so we skip them.
const ROUND_JOIN_MIN_WIDTH: f32 = 2.0;

/// egui strokes have mitered joins; the design calls for round ones. Sharp
/// corners get a filled disc, which only matters once the stroke is thick.
fn round_joins(painter: &Painter, pts: &[Pos2], closed: bool, w: f32, color: Color32) {
    let n = pts.len();
    let range = if closed { 0..n } else { 1..n.saturating_sub(1) };
    for i in range {
        let (a, b, c) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
        let (d1, d2) = ((b - a).normalized(), (c - b).normalized());
        if d1.dot(d2) < 0.9 {
            painter.add(Shape::circle_filled(b, w / 2.0, color));
        }
    }
}

fn is_reversal(a: Pos2, b: Pos2, c: Pos2) -> bool {
    (b - a).normalized().dot((c - b).normalized()) < -0.5
}

/// A path that turns back on itself by more than 120 degrees would get a
/// miter spike from egui's stroker. Cut such paths at the turn; the round caps
/// of both halves then form a clean round join.
fn split_reversals(pts: Vec<Pos2>, closed: bool) -> Vec<(Vec<Pos2>, bool)> {
    let n = pts.len();
    let at = |i: usize| is_reversal(pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
    let first = if closed {
        (0..n).find(|&i| at(i))
    } else {
        (1..n.saturating_sub(1)).find(|&i| at(i))
    };
    let Some(first) = first else {
        return vec![(pts, closed)];
    };
    let mut v = pts.clone();
    if closed {
        v.rotate_left(first);
        v.push(v[0]);
    }
    let mut out = Vec::new();
    let mut cur = vec![v[0]];
    for i in 1..v.len() {
        cur.push(v[i]);
        if i + 1 < v.len() && is_reversal(v[i - 1], v[i], v[i + 1]) {
            out.push((std::mem::replace(&mut cur, vec![v[i]]), false));
        }
    }
    out.push((cur, false));
    out
}

/// The default icon size: the height of a line of button text.
fn default_size(ui: &Ui) -> f32 {
    ui.text_style_height(&TextStyle::Button).round()
}

fn tinted(ui: &Ui, color: Color32) -> Color32 {
    if ui.is_enabled() {
        color
    } else {
        ui.visuals().gray_out(color)
    }
}

/// A plain, non-interactive icon. Created with [`Icon::size`], [`Icon::color`],
/// or by adding an [`Icon`] directly with `ui.add(icon)`.
#[derive(Clone, Copy, Debug)]
#[must_use = "add it to a Ui with `ui.add(..)`"]
pub struct IconWidget {
    icon: Icon,
    size: Option<f32>,
    color: Option<Color32>,
    weight: Weight,
    sense: Sense,
}

impl IconWidget {
    /// A new icon widget with theme-aware defaults.
    pub fn new(icon: Icon) -> Self {
        Self {
            icon,
            size: None,
            color: None,
            weight: Weight::Regular,
            sense: Sense::hover(),
        }
    }

    /// Width and height in points. Default: the height of button text.
    pub fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }

    /// Stroke colour. Default: the current text colour.
    pub fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }

    /// Stroke weight. Default: [`Weight::Regular`].
    pub fn weight(mut self, weight: impl Into<Weight>) -> Self {
        self.weight = weight.into();
        self
    }

    /// Makes the icon respond to clicks and drags.
    pub fn sense(mut self, sense: Sense) -> Self {
        self.sense = sense;
        self
    }
}

impl Widget for IconWidget {
    fn ui(self, ui: &mut Ui) -> Response {
        let size = self.size.unwrap_or_else(|| default_size(ui));
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), self.sense);
        response.widget_info(|| WidgetInfo::new(Role::Image));
        if ui.is_rect_visible(rect) {
            let color = tinted(ui, self.color.unwrap_or_else(|| ui.visuals().text_color()));
            self.icon
                .paint_weighted(ui.painter(), rect, color, self.weight);
        }
        response
    }
}

impl Widget for Icon {
    fn ui(self, ui: &mut Ui) -> Response {
        IconWidget::new(self).ui(ui)
    }
}

/// A button that shows an icon, optionally followed by text.
///
/// By default it is "ghost" style: no frame until you hover it. That keeps
/// toolbars calm. Use [`IconButton::frame`] for a regular button look.
#[derive(Clone, Debug)]
#[must_use = "add it to a Ui with `ui.add(..)`"]
pub struct IconButton {
    icon: Icon,
    text: Option<WidgetText>,
    size: Option<f32>,
    weight: Weight,
    frame: bool,
    selected: bool,
    color: Option<Color32>,
}

impl IconButton {
    /// A new icon-only button.
    pub fn new(icon: Icon) -> Self {
        Self {
            icon,
            text: None,
            size: None,
            weight: Weight::Regular,
            frame: false,
            selected: false,
            color: None,
        }
    }

    /// Adds a text label after the icon.
    pub fn text(mut self, text: impl Into<WidgetText>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// Icon size in points. Default: the height of button text.
    pub fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }

    /// Stroke weight. Default: [`Weight::Regular`].
    pub fn weight(mut self, weight: impl Into<Weight>) -> Self {
        self.weight = weight.into();
        self
    }

    /// Always draw the button frame (otherwise only on hover).
    pub fn frame(mut self, frame: bool) -> Self {
        self.frame = frame;
        self
    }

    /// Draws the button as selected (for toggles and toolbars).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Overrides the icon and text colour.
    pub fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }
}

impl Widget for IconButton {
    fn ui(self, ui: &mut Ui) -> Response {
        let icon_size = self.size.unwrap_or_else(|| default_size(ui));
        let pad = ui.spacing().button_padding;
        let gap = (icon_size * 0.4).round();

        let galley = self.text.map(|t| {
            t.into_galley(
                ui,
                Some(egui::TextWrapMode::Extend),
                f32::INFINITY,
                TextStyle::Button,
            )
        });
        let text_w = galley.as_ref().map_or(0.0, |g| g.size().x + gap);

        let content = vec2(icon_size + text_w, icon_size);
        let mut desired = content + pad * 2.0;
        if galley.is_none() {
            // Icon-only buttons are square.
            let side = desired.x.max(desired.y).max(ui.spacing().interact_size.y);
            desired = Vec2::splat(side);
        } else {
            desired.y = desired.y.max(ui.spacing().interact_size.y);
        }

        let (rect, response) = ui.allocate_exact_size(desired, Sense::click());
        response.widget_info(|| {
            let label = galley
                .as_ref()
                .map(|g| g.text().to_owned())
                .unwrap_or_default();
            WidgetInfo::labeled(Role::Button, ui.is_enabled(), label)
        });

        if ui.is_rect_visible(rect) {
            let visuals = ui.style().interact_selectable(&response, self.selected);
            let painter = ui.painter();

            let show_frame =
                self.frame || self.selected || response.hovered() || response.has_focus();
            if show_frame {
                painter.rect_filled(rect, visuals.corner_radius, visuals.weak_bg_fill);
                if self.frame || response.has_focus() {
                    painter.rect_stroke(
                        rect,
                        visuals.corner_radius,
                        visuals.bg_stroke,
                        egui::StrokeKind::Inside,
                    );
                }
            }

            let color = tinted(ui, self.color.unwrap_or(visuals.fg_stroke.color));
            let content_rect = Rect::from_center_size(rect.center(), content);
            let icon_rect = Rect::from_min_size(content_rect.min, Vec2::splat(icon_size));
            self.icon
                .paint_weighted(painter, icon_rect, color, self.weight);
            if let Some(g) = galley {
                let pos = pos2(
                    icon_rect.max.x + gap,
                    content_rect.center().y - g.size().y / 2.0,
                );
                painter.galley(pos, g, color);
            }
        }
        response
    }
}

/// Convenience methods on [`egui::Ui`].
pub trait UiIconExt {
    /// Shows an icon in the current text colour at button-text height.
    fn icon(&mut self, icon: Icon) -> Response;
    /// Shows a ghost-style icon button.
    fn icon_button(&mut self, icon: Icon) -> Response;
    /// Shows an icon followed by a label, laid out inline.
    fn icon_label(&mut self, icon: Icon, text: impl Into<String>) -> Response;
}

impl UiIconExt for Ui {
    fn icon(&mut self, icon: Icon) -> Response {
        self.add(icon)
    }

    fn icon_button(&mut self, icon: Icon) -> Response {
        self.add(IconButton::new(icon))
    }

    fn icon_label(&mut self, icon: Icon, text: impl Into<String>) -> Response {
        self.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.add(icon);
            ui.label(text.into());
        })
        .response
    }
}
