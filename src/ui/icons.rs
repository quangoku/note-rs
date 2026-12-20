//! Stroke icons drawn with the painter, on a 24×24 grid like the design's
//! SVG icons. No image assets needed.

use std::f32::consts::{FRAC_PI_2, TAU};

use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Plus,
    Close,
    Eye,
    EyeOff,
    Grid,
    Pin,
    Power,
}

/// Paints `icon` centred in `rect`. `width` is the stroke width on the
/// 24-unit grid; it scales with the icon.
pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32, width: f32) {
    let scale = rect.width().min(rect.height()) / 24.0;
    let origin = rect.center() - vec2(12.0, 12.0) * scale;
    let at = |x: f32, y: f32| origin + vec2(x, y) * scale;
    let stroke = Stroke::new(width * scale, color);
    let line = |points: Vec<Pos2>| Shape::line(points, stroke);
    let segment =
        |a: (f32, f32), b: (f32, f32)| Shape::line_segment([at(a.0, a.1), at(b.0, b.1)], stroke);

    const GAP: f32 = 35.0 * TAU / 360.0;

    let shapes: Vec<Shape> = match icon {
        Icon::Plus => vec![
            segment((12.0, 5.0), (12.0, 19.0)),
            segment((5.0, 12.0), (19.0, 12.0)),
        ],
        Icon::Close => vec![
            segment((6.0, 6.0), (18.0, 18.0)),
            segment((18.0, 6.0), (6.0, 18.0)),
        ],
        Icon::Eye => eye(&at, stroke, scale),
        Icon::EyeOff => {
            let mut shapes = eye(&at, stroke, scale);
            shapes.push(segment((3.0, 3.0), (21.0, 21.0)));
            shapes
        }
        Icon::Grid => [(3.0, 3.0), (14.0, 3.0), (3.0, 14.0), (14.0, 14.0)]
            .into_iter()
            .map(|(x, y)| {
                Shape::rect_stroke(
                    Rect::from_min_max(at(x, y), at(x + 7.0, y + 7.0)),
                    1.5 * scale,
                    stroke,
                    egui::StrokeKind::Middle,
                )
            })
            .collect(),
        Icon::Pin => vec![
            Shape::closed_line(
                [
                    (9.0, 3.0),
                    (15.0, 3.0),
                    (14.0, 9.0),
                    (18.0, 13.0),
                    (18.0, 15.0),
                    (6.0, 15.0),
                    (6.0, 13.0),
                    (10.0, 9.0),
                ]
                .into_iter()
                .map(|(x, y)| at(x, y))
                .collect(),
                stroke,
            ),
            segment((12.0, 15.0), (12.0, 21.0)),
        ],
        // A ring open at the top (gap of ±35° around straight up), plus the stem.
        Icon::Power => vec![
            line(arc(
                at(12.0, 13.0),
                8.0 * scale,
                -FRAC_PI_2 + GAP,
                -FRAC_PI_2 - GAP + TAU,
            )),
            segment((12.0, 3.0), (12.0, 12.0)),
        ],
    };
    painter.extend(shapes);
}

/// An almond outline with a pupil.
fn eye(at: &impl Fn(f32, f32) -> Pos2, stroke: Stroke, scale: f32) -> Vec<Shape> {
    let bezier = |from: Pos2, control: Pos2, to: Pos2| -> Vec<Pos2> {
        (0..=16)
            .map(|i| {
                let t = i as f32 / 16.0;
                let u = 1.0 - t;
                pos2(
                    u * u * from.x + 2.0 * u * t * control.x + t * t * to.x,
                    u * u * from.y + 2.0 * u * t * control.y + t * t * to.y,
                )
            })
            .collect()
    };
    let (left, right) = (at(2.5, 12.0), at(21.5, 12.0));
    vec![
        Shape::line(bezier(left, at(12.0, 2.0), right), stroke),
        Shape::line(bezier(left, at(12.0, 22.0), right), stroke),
        Shape::circle_stroke(at(12.0, 12.0), 3.0 * scale, stroke),
    ]
}

/// Points along a circular arc from `start` to `end` (radians; 0 points
/// right and angles grow clockwise, since screen y points down).
fn arc(center: Pos2, radius: f32, start: f32, end: f32) -> Vec<Pos2> {
    const STEPS: usize = 32;
    (0..=STEPS)
        .map(|i| {
            let angle = start + (end - start) * i as f32 / STEPS as f32;
            center + vec2(angle.cos(), angle.sin()) * radius
        })
        .collect()
}
