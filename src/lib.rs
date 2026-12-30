//! # ferricons
//!
//! A tiny, crisp icon set for [egui](https://github.com/emilk/egui).
//!
//! * **Vector, not bitmap.** Icons are painted with egui's own tessellator, so
//!   they are sharp at any size and follow your theme colours.
//! * **No runtime cost you can measure.** No images, no fonts, no textures, no
//!   SVG parser. Every icon is a `const` array of 7-byte path segments
//!   (usually 40 to 120 bytes per icon). Icons you do not use are not linked.
//! * **One dependency.** `egui` itself, nothing else.
//! * **One visual language.** 24 × 24 grid, 1.5 stroke, round caps and joins,
//!   2 unit corner radius, 2 unit safe margin.
//!
//! ```no_run
//! use ferricons::{icons, UiIconExt};
//!
//! fn ui(ui: &mut egui::Ui) {
//!     // Inline, follows the text colour
//!     ui.icon(icons::SETTINGS);
//!
//!     // Customised
//!     ui.add(icons::HEART.size(24.0).color(egui::Color32::LIGHT_RED));
//!
//!     // Buttons
//!     if ui.icon_button(icons::TRASH).on_hover_text("Delete").clicked() {
//!         // ...
//!     }
//!     if ui.add(ferricons::IconButton::new(icons::SAVE).text("Save")).clicked() {
//!         // ...
//!     }
//! }
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[cfg(feature = "egui")]
mod egui_impl;
#[rustfmt::skip]
pub mod icons;

#[cfg(feature = "egui")]
pub use egui_impl::{IconButton, IconWidget, UiIconExt};

/// The side length of the design grid. All coordinates live on a 24 × 24 canvas.
pub const GRID: f32 = 24.0;

/// One path segment. Coordinates are stored as a single byte each, in tenths
/// of a grid unit (`10` is one unit, `240` is the far edge of the canvas).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seg {
    /// Start a new sub-path.
    M(u8, u8),
    /// Straight line to.
    L(u8, u8),
    /// Cubic Bézier curve to (two control points, then the end point).
    C(u8, u8, u8, u8, u8, u8),
    /// Close the current sub-path.
    Z,
    /// Stroked circle: centre x, centre y, radius.
    Circle(u8, u8, u8),
    /// Stroked rounded rectangle: x, y, width, height, corner radius.
    Rect(u8, u8, u8, u8, u8),
    /// Small filled dot: centre x, centre y.
    Dot(u8, u8),
}

/// Stroke weight, in units of the 24 × 24 grid. The stroke scales with the icon.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Weight {
    /// 1.25: delicate, good for large icons.
    Light,
    /// 1.5: the default. Crisp at 16 to 20 px.
    #[default]
    Regular,
    /// 2.0: strong, good for small icons or low contrast backgrounds.
    Bold,
    /// Any grid-unit weight.
    Custom(f32),
}

impl Weight {
    /// The stroke width in grid units.
    pub const fn units(self) -> f32 {
        match self {
            Weight::Light => 1.25,
            Weight::Regular => 1.5,
            Weight::Bold => 2.0,
            Weight::Custom(w) => w,
        }
    }
}

impl From<f32> for Weight {
    fn from(w: f32) -> Self {
        Weight::Custom(w)
    }
}

/// A drawable shape handed out by [`Icon::walk`], in grid units.
#[derive(Debug)]
pub enum Prim<'a> {
    /// A polyline, already flattened from curves.
    Path {
        /// The vertices.
        points: &'a [[f32; 2]],
        /// Whether the last vertex connects back to the first.
        closed: bool,
    },
    /// A stroked circle.
    Circle {
        /// Centre.
        center: [f32; 2],
        /// Radius.
        radius: f32,
    },
    /// A filled dot (its radius depends on the stroke weight).
    Dot {
        /// Centre.
        center: [f32; 2],
    },
}

/// An icon: a `'static` slice of path segments. Cheap to copy (16 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Icon(&'static [Seg]);

impl Icon {
    /// Builds an icon from raw segments. Mostly useful for your own icons.
    pub const fn new(segs: &'static [Seg]) -> Self {
        Icon(segs)
    }

    /// The raw segments.
    pub const fn segments(&self) -> &'static [Seg] {
        self.0
    }

    /// Flattens the icon into polylines, circles and dots in grid units.
    ///
    /// `scale` is the number of output pixels per grid unit; it only decides
    /// how finely curves are subdivided.
    pub fn walk(&self, scale: f32, mut f: impl FnMut(Prim<'_>)) {
        use Seg::*;
        const T: f32 = 0.1;
        let pt = |x: u8, y: u8| [x as f32 * T, y as f32 * T];

        let mut buf: Vec<[f32; 2]> = Vec::with_capacity(48);
        let mut start = [0.0f32; 2];

        fn flush(buf: &mut Vec<[f32; 2]>, closed: bool, f: &mut impl FnMut(Prim<'_>)) {
            // Zero-length segments (for example the straight parts of a pill-shaped
            // rect) have no direction, so strokes would get undefined normals.
            buf.dedup_by(|b, a| dist(*a, *b) < 1e-3);
            if closed && buf.len() > 1 && dist(buf[0], buf[buf.len() - 1]) < 1e-3 {
                buf.pop();
            }
            if buf.len() > 1 {
                f(Prim::Path {
                    points: buf,
                    closed,
                });
            }
            buf.clear();
        }

        for seg in self.0 {
            match *seg {
                M(x, y) => {
                    flush(&mut buf, false, &mut f);
                    start = pt(x, y);
                    buf.push(start);
                }
                L(x, y) => {
                    if buf.is_empty() {
                        buf.push(start);
                    }
                    buf.push(pt(x, y));
                }
                C(x1, y1, x2, y2, x, y) => {
                    if buf.is_empty() {
                        buf.push(start);
                    }
                    let p0 = *buf.last().unwrap();
                    let (p1, p2, p3) = (pt(x1, y1), pt(x2, y2), pt(x, y));
                    let len = dist(p0, p1) + dist(p1, p2) + dist(p2, p3);
                    let n = ((len * scale / 2.5).ceil() as usize).clamp(4, 40);
                    for i in 1..=n {
                        let t = i as f32 / n as f32;
                        let u = 1.0 - t;
                        let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                        buf.push([
                            a * p0[0] + b * p1[0] + c * p2[0] + d * p3[0],
                            a * p0[1] + b * p1[1] + c * p2[1] + d * p3[1],
                        ]);
                    }
                }
                Z => flush(&mut buf, true, &mut f),
                Circle(x, y, r) => {
                    flush(&mut buf, false, &mut f);
                    f(Prim::Circle {
                        center: pt(x, y),
                        radius: r as f32 * T,
                    });
                }
                Rect(x, y, w, h, r) => {
                    flush(&mut buf, false, &mut f);
                    rounded_rect(
                        &mut buf,
                        pt(x, y),
                        w as f32 * T,
                        h as f32 * T,
                        r as f32 * T,
                        scale,
                    );
                    flush(&mut buf, true, &mut f);
                }
                Dot(x, y) => {
                    flush(&mut buf, false, &mut f);
                    f(Prim::Dot { center: pt(x, y) });
                }
            }
        }
        flush(&mut buf, false, &mut f);
    }

    /// Exports the icon as a standalone SVG string (`currentColor` stroke).
    #[cfg(feature = "svg")]
    pub fn to_svg(&self, size: f32, weight: Weight) -> String {
        use core::fmt::Write;
        let w = weight.units();
        let mut body = String::new();
        let mut d = String::new();
        for seg in self.0 {
            let v = |n: u8| n as f32 / 10.0;
            match *seg {
                Seg::M(x, y) => write!(d, "M{} {}", v(x), v(y)),
                Seg::L(x, y) => write!(d, "L{} {}", v(x), v(y)),
                Seg::C(a, b, c, e, x, y) => {
                    write!(d, "C{} {} {} {} {} {}", v(a), v(b), v(c), v(e), v(x), v(y))
                }
                Seg::Z => write!(d, "Z"),
                Seg::Circle(x, y, r) => {
                    write!(
                        body,
                        r#"<circle cx="{}" cy="{}" r="{}"/>"#,
                        v(x),
                        v(y),
                        v(r)
                    )
                }
                Seg::Rect(x, y, ww, h, r) => write!(
                    body,
                    r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{}"/>"#,
                    v(x),
                    v(y),
                    v(ww),
                    v(h),
                    v(r)
                ),
                Seg::Dot(x, y) => write!(
                    body,
                    r#"<circle cx="{}" cy="{}" r="{}" fill="currentColor" stroke="none"/>"#,
                    v(x),
                    v(y),
                    w * DOT_RADIUS
                ),
            }
            .ok();
        }
        if !d.is_empty() {
            write!(body, r#"<path d="{d}"/>"#).ok();
        }
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="{size}" height="{size}" fill="none" stroke="currentColor" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round">{body}</svg>"#
        )
    }
}

/// A dot's radius as a fraction of the stroke width. Slightly fatter than a
/// plain round cap so that dots stay readable at small sizes.
pub const DOT_RADIUS: f32 = 0.7;

fn dist(a: [f32; 2], b: [f32; 2]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

fn rounded_rect(buf: &mut Vec<[f32; 2]>, min: [f32; 2], w: f32, h: f32, r: f32, scale: f32) {
    let r = r.min(w / 2.0).min(h / 2.0);
    let (x0, y0, x1, y1) = (min[0], min[1], min[0] + w, min[1] + h);
    if r <= 0.0 {
        buf.extend_from_slice(&[[x0, y0], [x1, y0], [x1, y1], [x0, y1]]);
        return;
    }
    let n = ((r * scale / 1.5).ceil() as usize).clamp(3, 12);
    // Corners clockwise from the top-left: centre and start angle (in quarter turns).
    let corners = [
        ([x0 + r, y0 + r], 2.0),
        ([x1 - r, y0 + r], 3.0),
        ([x1 - r, y1 - r], 0.0),
        ([x0 + r, y1 - r], 1.0),
    ];
    for (c, q) in corners {
        for i in 0..=n {
            let a = (q + i as f32 / n as f32) * core::f32::consts::FRAC_PI_2;
            buf.push([c[0] + r * a.cos(), c[1] + r * a.sin()]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Design rule: every icon stays inside the 2 unit safe margin.
    #[test]
    fn icons_respect_the_safe_margin() {
        for (name, icon) in icons::ALL {
            let (mut lo, mut hi) = (f32::MAX, f32::MIN);
            let mut grow = |x: f32| {
                lo = lo.min(x);
                hi = hi.max(x);
            };
            icon.walk(8.0, |p| match p {
                Prim::Path { points, .. } => points.iter().flatten().for_each(|&v| grow(v)),
                Prim::Circle { center, radius } => {
                    for c in center {
                        grow(c - radius);
                        grow(c + radius);
                    }
                }
                Prim::Dot { center } => center.iter().for_each(|&v| grow(v)),
            });
            assert!(
                lo >= 1.95 && hi <= 22.05,
                "{name} leaves the live area: {lo}..{hi}"
            );
        }
    }

    /// Zero-length segments give strokes undefined normals, so `walk` never emits them.
    #[test]
    fn paths_have_no_degenerate_segments() {
        for (name, icon) in icons::ALL {
            icon.walk(8.0, |p| {
                if let Prim::Path { points, closed } = p {
                    let n = points.len();
                    for i in 0..n {
                        let j = (i + 1) % n;
                        if j == 0 && !closed {
                            continue;
                        }
                        assert!(
                            dist(points[i], points[j]) > 1e-3,
                            "{name}: duplicate point {i}"
                        );
                    }
                }
            });
        }
    }

    #[test]
    fn names_are_unique() {
        let mut names: Vec<_> = icons::ALL.iter().map(|(n, _)| *n).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), icons::ALL.len());
    }

    #[test]
    fn segment_is_seven_bytes() {
        assert_eq!(core::mem::size_of::<Seg>(), 7);
    }
}
