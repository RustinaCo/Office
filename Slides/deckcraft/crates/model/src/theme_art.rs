//! Backgrounds and decorative shapes of the illustrated built-in themes: a full-colour scene for
//! the Title Slide and Section Header layouts, and a quieter one on the master for content slides.
//! They are ordinary shapes and fills, so they save to `.pptx` and look the same in PowerPoint.

use deckcraft_color::{ColorTransform, SchemeSlot};
use deckcraft_geom::{Size, Xfrm};

use crate::style::{ColorRef, Fill, Gradient, GradientShape, GradientStop, Line};
use crate::{Background, Geom, Layout, LayoutType, Master, Shape, ShapeId};
use SchemeSlot::{Accent1, Accent2, Accent3, Accent4, Accent5, Accent6, Dk1, Lt1, Lt2};

/// One decorative shape, placed in fractions of the slide.
pub struct Piece {
    /// Preset geometry name.
    pub geom: &'static str,
    pub at: [f64; 4],
    /// Degrees clockwise.
    pub rot: f64,
    pub slot: SchemeSlot,
    /// Opacity in percent.
    pub alpha: i32,
}

/// A slide's scenery. In a `light_text` scene the colour map swaps the light and dark colours, so
/// its `Dk1` paints with the theme's light colour, as its text does.
#[derive(Default)]
pub struct Scene {
    /// The background gradient's colours; none keeps the theme's plain background.
    pub sky: Vec<SchemeSlot>,
    pub angle: f64,
    pub pieces: Vec<Piece>,
    pub light_text: bool,
}

fn p(geom: &'static str, at: [f64; 4], rot: f64, slot: SchemeSlot, alpha: i32) -> Piece {
    Piece { geom, at, rot, slot, alpha }
}

/// A shape as tall as it is wide on a 16:9 slide, by its top left corner.
fn sq(geom: &'static str, x: f64, y: f64, d: f64, rot: f64, slot: SchemeSlot, alpha: i32) -> Piece {
    p(geom, [x, y, d, d * 16.0 / 9.0], rot, slot, alpha)
}

fn rect(at: [f64; 4], slot: SchemeSlot, alpha: i32) -> Piece {
    p("rect", at, 0.0, slot, alpha)
}

/// The illustrated themes, in gallery order.
pub const NAMES: [&str; 14] = [
    "Midnight Aurora",
    "Sunset Ridge",
    "Prism",
    "Bauhaus Blocks",
    "Ocean Layers",
    "Persian Tile",
    "Crimson Stage",
    "Neon Hive",
    "Boardroom",
    "Confetti",
    "Botanica",
    "Citrus Pop",
    "Blueprint",
    "Gallery Wall",
];

/// The scene of `theme`'s title slides, if it is an illustrated one.
pub fn title_scene(theme: &str) -> Option<Scene> {
    let accents = [Accent1, Accent2, Accent3, Accent4, Accent5, Accent6];
    Some(match theme {
        "Midnight Aurora" => Scene {
            sky: vec![Lt1, Lt2, Accent1],
            angle: 70.0,
            pieces: vec![
                sq("ellipse", 0.72, -0.18, 0.30, 0.0, Accent3, 55),
                sq("ellipse", 0.80, -0.04, 0.14, 0.0, Accent4, 90),
                p("wave", [-0.05, 0.60, 1.10, 0.42], 0.0, Accent5, 40),
                p("wave", [-0.05, 0.69, 1.10, 0.42], 0.0, Accent2, 50),
                p("wave", [-0.05, 0.79, 1.10, 0.42], 0.0, Accent3, 55),
                sq("star4", 0.10, 0.10, 0.030, 0.0, Dk1, 90),
                sq("star4", 0.26, 0.20, 0.018, 0.0, Dk1, 75),
                sq("star4", 0.52, 0.07, 0.022, 0.0, Dk1, 80),
                sq("star4", 0.06, 0.40, 0.016, 0.0, Dk1, 70),
            ],
            light_text: false,
        },
        "Sunset Ridge" => Scene {
            sky: vec![Accent3, Accent1, Accent2],
            angle: 90.0,
            pieces: vec![
                sq("ellipse", 0.77, 0.30, 0.15, 0.0, Accent4, 95),
                sq("ellipse", 0.74, 0.247, 0.21, 0.0, Accent4, 25),
                p("triangle", [0.48, 0.60, 0.44, 0.44], 0.0, Accent3, 70),
                p("triangle", [0.74, 0.66, 0.42, 0.38], 0.0, Accent3, 85),
                p("triangle", [-0.14, 0.58, 0.50, 0.46], 0.0, Accent3, 85),
                p("triangle", [0.12, 0.70, 0.46, 0.34], 0.0, Accent6, 100),
                rect([0.0, 0.94, 1.0, 0.06], Accent6, 100),
            ],
            light_text: true,
        },
        "Prism" => Scene {
            sky: vec![Accent1, Accent3],
            angle: 35.0,
            pieces: vec![
                p("triangle", [0.52, 0.32, 0.72, 0.90], 0.0, Accent2, 60),
                p("triangle", [0.74, 0.00, 0.46, 1.10], 0.0, Accent4, 50),
                p("triangle", [0.62, -0.30, 0.46, 0.62], 180.0, Accent6, 55),
                p("rtTriangle", [0.0, 0.0, 0.30, 1.0], 0.0, Dk1, 14),
                p("rtTriangle", [0.0, 0.52, 0.56, 0.48], 0.0, Accent2, 45),
                p("rtTriangle", [0.0, 0.74, 0.34, 0.26], 0.0, Accent4, 80),
            ],
            light_text: true,
        },
        "Bauhaus Blocks" => {
            // Two columns of tiles down each side, every tile a colour and a figure in another.
            let figures = ["ellipse", "pie", "rtTriangle", "donut", "triangle", "diamond"];
            let mut pieces = Vec::new();
            for row in 0..9usize {
                for (col, x) in [0.0, 0.0625, 0.875, 0.9375].into_iter().enumerate() {
                    let k = row * 5 + col * 7;
                    let y = row as f64 / 9.0;
                    pieces.push(rect([x, y, 0.0625, 1.0 / 9.0], accents[k % 6], 100));
                    pieces.push(sq(figures[(k / 2 + col) % 6], x + 0.008, y + 0.014, 0.0465, 90.0 * (k % 4) as f64, accents[(k + 3) % 6], 100));
                }
            }
            Scene { pieces, ..Default::default() }
        }
        "Ocean Layers" => Scene {
            sky: vec![Accent1, Accent2],
            angle: 90.0,
            pieces: vec![
                sq("ellipse", 0.08, 0.08, 0.12, 0.0, Accent4, 90),
                p("wave", [-0.05, 0.56, 1.10, 0.30], 0.0, Accent3, 55),
                p("wave", [-0.10, 0.65, 1.20, 0.30], 0.0, Accent5, 70),
                p("wave", [-0.03, 0.75, 1.10, 0.30], 0.0, Accent6, 85),
                p("wave", [-0.08, 0.86, 1.20, 0.28], 0.0, Dk1, 95),
            ],
            light_text: true,
        },
        "Persian Tile" => {
            // Bands of eight-pointed stars, as on a glazed frieze.
            let mut pieces = vec![rect([0.0, 0.0, 1.0, 0.150], Accent5, 100), rect([0.0, 0.850, 1.0, 0.150], Accent5, 100)];
            for (y, line) in [(0.0, 0.150), (0.850, 0.836)] {
                pieces.push(rect([0.0, line, 1.0, 0.014], Accent2, 100));
                for k in 0..14usize {
                    let x = k as f64 * 0.0735 - 0.012;
                    pieces.push(sq("star8", x, y + 0.012, 0.070, 0.0, [Accent2, Accent3, Accent4][k % 3], 100));
                    pieces.push(sq("star8", x + 0.0195, y + 0.0467, 0.031, 22.5, Dk1, 95));
                }
            }
            pieces.push(sq("star8", -0.10, 0.20, 0.34, 0.0, Dk1, 8));
            pieces.push(sq("star8", 0.76, 0.20, 0.34, 0.0, Dk1, 8));
            Scene { sky: vec![Accent1, Accent6], angle: 90.0, pieces, light_text: true }
        }
        "Crimson Stage" => Scene {
            sky: vec![Lt1, Lt2],
            angle: 90.0,
            pieces: vec![
                rect([0.0, 0.26, 1.0, 0.50], Accent1, 100),
                p("parallelogram", [-0.10, 0.26, 0.17, 0.50], 0.0, Accent2, 100),
                p("parallelogram", [-0.16, 0.26, 0.17, 0.50], 0.0, Accent3, 100),
                p("parallelogram", [0.90, 0.26, 0.17, 0.50], 0.0, Accent2, 100),
                p("parallelogram", [0.96, 0.26, 0.17, 0.50], 0.0, Accent3, 100),
                rect([0.0, 0.775, 1.0, 0.010], Accent3, 100),
                rect([0.0, 0.235, 1.0, 0.010], Accent2, 100),
            ],
            light_text: false,
        },
        "Neon Hive" => {
            let mut pieces = Vec::new();
            for (k, (x, y)) in [
                (0.80, -0.12), (0.92, 0.00), (0.80, 0.13), (0.92, 0.25), (0.92, 0.50), (0.80, 0.63), (0.92, 0.75), (0.68, 0.75), (0.80, 0.88),
                (-0.05, 0.62), (0.07, 0.74), (-0.05, 0.87), (0.19, 0.87), (-0.05, -0.12), (0.07, -0.02),
            ]
            .into_iter()
            .enumerate()
            {
                pieces.push(p("hexagon", [x, y, 0.145, 0.225], 0.0, accents[k % 6], [90, 55, 75, 35][k % 4]));
            }
            Scene { sky: vec![Lt1, Lt2], angle: 45.0, pieces, light_text: false }
        }
        "Boardroom" => Scene {
            sky: vec![Accent5, Accent1],
            angle: 0.0,
            pieces: vec![
                p("parallelogram", [0.62, -0.02, 0.24, 1.04], 0.0, Dk1, 8),
                p("parallelogram", [0.74, -0.02, 0.24, 1.04], 0.0, Accent3, 45),
                p("parallelogram", [0.88, -0.02, 0.24, 1.04], 0.0, Accent2, 100),
                p("parallelogram", [0.955, -0.02, 0.24, 1.04], 0.0, Accent4, 100),
                rect([0.0, 0.0, 0.018, 1.0], Accent2, 100),
                rect([0.0, 0.965, 1.0, 0.035], Accent2, 100),
            ],
            light_text: true,
        },
        "Confetti" => {
            let figures = ["ellipse", "triangle", "star5", "rect", "plus", "donut", "heart"];
            // Round the edges, off the middle where the title stands.
            let spots = [
                (0.02, 0.05), (0.10, 0.02), (0.18, 0.09), (0.27, 0.03), (0.36, 0.08), (0.46, 0.02), (0.55, 0.08), (0.64, 0.03), (0.73, 0.09),
                (0.82, 0.02), (0.90, 0.08), (0.96, 0.17), (0.03, 0.20), (0.08, 0.33), (0.02, 0.47), (0.07, 0.62), (0.02, 0.76), (0.92, 0.31),
                (0.95, 0.46), (0.91, 0.60), (0.95, 0.74), (0.05, 0.90), (0.14, 0.84), (0.23, 0.92), (0.33, 0.86), (0.43, 0.92), (0.53, 0.86),
                (0.62, 0.92), (0.72, 0.85), (0.81, 0.91), (0.89, 0.86),
            ];
            let pieces = spots
                .into_iter()
                .enumerate()
                .map(|(k, (x, y))| {
                    let d = [0.046, 0.030, 0.038][k % 3];
                    sq(figures[k * 3 % 7], x, y, d, (k * 37 % 90) as f64 - 45.0, accents[(k * 5 + k / 6) % 6], 100)
                })
                .collect();
            Scene { sky: vec![Lt1, Lt2], angle: 90.0, pieces, light_text: false }
        }
        "Botanica" => {
            let mut pieces = Vec::new();
            for (k, (x, y, d, rot)) in [
                (0.86, -0.12, 0.17, 200.0), (0.78, -0.13, 0.13, 170.0), (0.92, 0.10, 0.13, 235.0), (0.72, -0.10, 0.09, 150.0), (0.94, 0.29, 0.09, 250.0),
                (-0.04, 0.80, 0.17, 20.0), (0.08, 0.88, 0.13, -10.0), (-0.05, 0.62, 0.13, 55.0), (0.18, 0.92, 0.09, -30.0), (-0.04, 0.50, 0.08, 70.0),
            ]
            .into_iter()
            .enumerate()
            {
                pieces.push(sq("teardrop", x, y, d, rot, accents[k % 5], 90));
            }
            Scene { sky: vec![Lt1, Lt2], angle: 45.0, pieces, light_text: false }
        }
        "Citrus Pop" => {
            let mut pieces = Vec::new();
            for (x, y, d, outer, inner) in [
                (-0.10, -0.22, 0.34, Accent1, Accent2), (0.80, 0.52, 0.36, Accent2, Accent1), (0.86, -0.12, 0.17, Accent3, Accent4),
                (0.02, 0.76, 0.15, Accent4, Accent2),
            ] {
                pieces.push(sq("ellipse", x, y, d, 0.0, outer, 100));
                pieces.push(sq("ellipse", x + d * 0.09, y + d * 0.16, d * 0.82, 0.0, Lt1, 100));
                pieces.push(sq("ellipse", x + d * 0.13, y + d * 0.231, d * 0.74, 0.0, inner, 100));
                for turn in 0..4 {
                    pieces.push(p("rect", [x + d * 0.12, y + d * 0.875, d * 0.76, d * 0.028], f64::from(turn) * 45.0, Lt1, 100));
                }
            }
            Scene { sky: vec![Lt1, Lt2], angle: 90.0, pieces, light_text: false }
        }
        "Blueprint" => {
            let mut pieces: Vec<Piece> = (1..16).map(|k| rect([f64::from(k) / 16.0, 0.0, 0.0011, 1.0], Accent1, 26)).collect();
            pieces.extend((1..9).map(|k| rect([0.0, f64::from(k) / 9.0, 1.0, 0.0019], Accent1, 26)));
            pieces.extend([
                sq("donut", 0.72, -0.22, 0.42, 0.0, Accent1, 30),
                sq("donut", -0.10, 0.58, 0.30, 0.0, Accent2, 60),
                sq("donut", 0.86, 0.68, 0.18, 0.0, Accent3, 60),
                p("frame", [0.02, 0.035, 0.96, 0.93], 0.0, Accent1, 0),
                rect([0.0, 0.93, 0.36, 0.07], Accent2, 100),
                rect([0.36, 0.93, 0.18, 0.07], Accent4, 100),
                rect([0.54, 0.93, 0.10, 0.07], Accent3, 100),
            ]);
            pieces.retain(|piece| piece.alpha > 0);
            Scene { sky: vec![Lt1, Lt2], angle: 135.0, pieces, light_text: false }
        }
        "Gallery Wall" => Scene {
            sky: vec![Accent1, Accent5],
            angle: 90.0,
            pieces: vec![
                rect([0.0, 0.88, 1.0, 0.12], Accent4, 100),
                rect([0.0, 0.875, 1.0, 0.008], Accent2, 100),
                rect([0.090, 0.125, 0.84, 0.74], Accent5, 70),
                rect([0.075, 0.095, 0.85, 0.75], Accent4, 100),
                rect([0.085, 0.113, 0.83, 0.714], Lt1, 100),
                rect([0.110, 0.157, 0.78, 0.008], Accent2, 100),
                rect([0.110, 0.775, 0.78, 0.008], Accent3, 100),
            ],
            light_text: false,
        },
        _ => return None,
    })
}

/// The scene behind content slides: the title's figures again, kept to the margins.
fn content_scene(theme: &str) -> Option<Scene> {
    let accents = [Accent1, Accent2, Accent3, Accent4, Accent5, Accent6];
    let band = |y: f64, h: f64, slots: &[SchemeSlot]| -> Vec<Piece> {
        let w = 1.0 / slots.len() as f64;
        slots.iter().enumerate().map(|(k, slot)| rect([k as f64 * w, y, w, h], *slot, 100)).collect()
    };
    let (sky, angle, pieces) = match theme {
        "Midnight Aurora" => (
            vec![Lt1, Lt2],
            60.0,
            vec![
                p("wave", [-0.05, 0.90, 1.10, 0.16], 0.0, Accent2, 45),
                p("wave", [-0.05, 0.93, 1.10, 0.16], 0.0, Accent3, 60),
                sq("ellipse", 0.91, -0.10, 0.14, 0.0, Accent1, 70),
            ],
        ),
        "Sunset Ridge" => (
            vec![],
            0.0,
            vec![
                rect([0.0, 0.0, 1.0, 0.035], Accent1, 100),
                rect([0.0, 0.035, 1.0, 0.012], Accent2, 100),
                p("triangle", [0.80, 0.90, 0.16, 0.12], 0.0, Accent1, 100),
                p("triangle", [0.88, 0.87, 0.18, 0.15], 0.0, Accent3, 100),
            ],
        ),
        "Prism" => (
            vec![],
            0.0,
            vec![
                p("rtTriangle", [0.0, 0.0, 0.05, 1.0], 0.0, Accent1, 100),
                p("rtTriangle", [0.0, 0.50, 0.075, 0.50], 0.0, Accent2, 80),
                p("triangle", [0.93, 0.84, 0.14, 0.18], 0.0, Accent4, 90),
                p("triangle", [0.89, 0.90, 0.12, 0.12], 0.0, Accent3, 85),
            ],
        ),
        "Bauhaus Blocks" => {
            let mut pieces = band(0.965, 0.035, &accents);
            pieces.extend([rect([0.955, 0.0, 0.045, 0.08], Accent1, 100), rect([0.910, 0.0, 0.045, 0.08], Accent2, 100)]);
            pieces.push(sq("ellipse", 0.9625, 0.013, 0.030, 0.0, Accent4, 100));
            (vec![], 0.0, pieces)
        }
        "Ocean Layers" => (
            vec![],
            0.0,
            vec![
                p("wave", [-0.05, 0.89, 1.10, 0.14], 0.0, Accent5, 60),
                p("wave", [-0.08, 0.92, 1.16, 0.14], 0.0, Accent2, 80),
                p("wave", [-0.03, 0.95, 1.10, 0.14], 0.0, Accent1, 100),
            ],
        ),
        "Persian Tile" => {
            let mut pieces = vec![rect([0.0, 0.0, 0.045, 1.0], Accent5, 100), rect([0.045, 0.0, 0.005, 1.0], Accent2, 100)];
            pieces.extend((0..13usize).map(|k| sq("star8", 0.0045, k as f64 * 0.078, 0.036, 0.0, [Accent2, Accent3, Accent4][k % 3], 100)));
            (vec![], 0.0, pieces)
        }
        "Crimson Stage" => {
            (vec![Lt1, Lt2], 90.0, vec![rect([0.0, 0.0, 1.0, 0.022], Accent1, 100), p("parallelogram", [0.88, 0.0, 0.10, 0.06], 0.0, Accent2, 100), p("parallelogram", [0.94, 0.0, 0.10, 0.06], 0.0, Accent3, 100)])
        }
        "Neon Hive" => (
            vec![Lt1, Lt2],
            45.0,
            [(0.95, -0.03), (0.905, 0.02), (0.95, 0.09), (-0.03, 0.91), (0.015, 0.96)]
                .into_iter()
                .enumerate()
                .map(|(k, (x, y))| p("hexagon", [x, y, 0.055, 0.085], 0.0, accents[k], 85))
                .collect(),
        ),
        "Boardroom" => (vec![], 0.0, vec![rect([0.0, 0.0, 0.022, 1.0], Accent1, 100), rect([0.022, 0.0, 0.006, 1.0], Accent2, 100), rect([0.0, 0.975, 1.0, 0.025], Accent1, 100)]),
        "Confetti" => {
            let mut pieces = band(0.0, 0.022, &accents);
            for (k, (figure, x)) in [("ellipse", 0.03), ("star5", 0.065), ("triangle", 0.10), ("heart", 0.90), ("plus", 0.935), ("donut", 0.965)].into_iter().enumerate() {
                pieces.push(sq(figure, x, 0.94, 0.022, 0.0, accents[k], 100));
            }
            (vec![], 0.0, pieces)
        }
        "Botanica" => (
            vec![],
            0.0,
            vec![
                sq("teardrop", 0.93, -0.06, 0.10, 200.0, Accent1, 90),
                sq("teardrop", 0.88, -0.07, 0.08, 170.0, Accent2, 85),
                sq("teardrop", -0.03, 0.89, 0.09, 20.0, Accent3, 90),
                sq("teardrop", 0.03, 0.94, 0.07, -10.0, Accent4, 85),
            ],
        ),
        "Citrus Pop" => {
            (vec![], 0.0, vec![sq("ellipse", -0.05, -0.09, 0.11, 0.0, Accent1, 100), sq("ellipse", 0.92, 0.86, 0.15, 0.0, Accent2, 100), sq("ellipse", 0.885, 0.93, 0.05, 0.0, Accent3, 100), sq("ellipse", 0.05, -0.03, 0.03, 0.0, Accent4, 100)])
        }
        "Blueprint" => {
            let mut pieces: Vec<Piece> = (1..16).map(|k| rect([f64::from(k) / 16.0, 0.0, 0.0008, 1.0], Accent1, 13)).collect();
            pieces.extend((1..9).map(|k| rect([0.0, f64::from(k) / 9.0, 1.0, 0.0014], Accent1, 13)));
            pieces.extend([rect([0.0, 0.97, 0.36, 0.03], Accent2, 100), rect([0.36, 0.97, 0.18, 0.03], Accent4, 100), rect([0.54, 0.97, 0.10, 0.03], Accent3, 100)]);
            (vec![Lt1, Lt2], 135.0, pieces)
        }
        "Gallery Wall" => (vec![], 0.0, vec![rect([0.0, 0.0, 1.0, 0.030], Accent1, 100), rect([0.0, 0.030, 1.0, 0.007], Accent4, 100), rect([0.0, 0.955, 1.0, 0.045], Accent1, 100)]),
        _ => return None,
    };
    Some(Scene { sky, angle, pieces, light_text: false })
}

fn gradient(sky: &[SchemeSlot], angle: f64) -> Option<Fill> {
    let last = sky.len().checked_sub(1).filter(|last| *last > 0)?;
    Some(Fill::Gradient(Gradient {
        tile: [0.0; 4],
        stops: sky.iter().enumerate().map(|(k, slot)| GradientStop { pos: k as f64 / last as f64, color: ColorRef::scheme(*slot) }).collect(),
        shape: GradientShape::Linear { angle, scaled: false },
        rotate_with_shape: true,
        flip: None,
    }))
}

/// The first background fill of a theme's format scheme: a gradient where its content slides have one.
pub(crate) fn background(theme: &str) -> Option<Fill> {
    let scene = content_scene(theme)?;
    gradient(&scene.sky, scene.angle)
}

const NAME: &str = "Theme Art";

fn shapes(scene: &Scene, size: Size, alloc: &mut impl FnMut() -> Option<u32>) -> Vec<Shape> {
    scene
        .pieces
        .iter()
        .enumerate()
        .map_while(|(k, piece)| {
            let [x, y, w, h] = piece.at;
            Some(Shape {
                id: ShapeId(alloc()?),
                name: format!("{NAME} {}", k + 1),
                xfrm: Some(Xfrm {
                    x: x * size.width,
                    y: y * size.height,
                    w: w * size.width,
                    h: h * size.height,
                    rot: piece.rot,
                    ..Default::default()
                }),
                geom: Geom::preset(piece.geom),
                fill: Some(Fill::solid(ColorRef::scheme(piece.slot).with(ColorTransform::Alpha(piece.alpha * 1000)))),
                line: Some(Line::none()),
                decorative: true,
                ..Default::default()
            })
        })
        .collect()
}

fn is_art(shape: &Shape) -> bool {
    shape.name.starts_with(NAME)
}

fn has_title_scene(layout: &Layout) -> bool {
    matches!(layout.kind, LayoutType::Title | LayoutType::SectionHeader)
}

/// How many shape ids [`dress`] takes for `master` with the theme it has.
pub fn ids_needed(master: &Master) -> usize {
    let name = &master.theme.name;
    let titles = master.layouts.iter().filter(|layout| has_title_scene(layout)).count();
    content_scene(name).map_or(0, |scene| scene.pieces.len()) + titles * title_scene(name).map_or(0, |scene| scene.pieces.len())
}

/// Replaces the art on `master` and its title layouts with its theme's. `alloc` gives fresh shape
/// ids; when they run out the rest goes undecorated rather than sharing an id.
pub fn dress(master: &mut Master, size: Size, mut alloc: impl FnMut() -> Option<u32>) {
    let name = master.theme.name.clone();
    master.shapes.retain(|shape| !is_art(shape));
    if let Some(scene) = content_scene(&name) {
        // Behind the placeholders.
        master.shapes.splice(0..0, shapes(&scene, size, &mut alloc));
    }
    for layout in master.layouts.iter_mut().filter(|layout| has_title_scene(layout)) {
        if layout.shapes.iter().any(is_art) {
            layout.shapes.retain(|shape| !is_art(shape));
            layout.background = None;
            layout.show_master_shapes = true;
            layout.color_map = None;
        }
        if let Some(scene) = title_scene(&name) {
            layout.shapes.splice(0..0, shapes(&scene, size, &mut alloc));
            layout.background = gradient(&scene.sky, scene.angle).map(|fill| Background::Fill { fill });
            layout.show_master_shapes = false;
            layout.color_map = scene
                .light_text
                .then(|| [("bg1", "dk1"), ("tx1", "lt1"), ("bg2", "dk2"), ("tx2", "lt2")].map(|(a, b)| (a.to_owned(), b.to_owned())).to_vec());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{defaults, theme};

    fn named(name: &str) -> crate::Theme {
        theme::builtin_themes().into_iter().find(|t| t.name == name).unwrap_or_else(|| panic!("no theme {name}"))
    }

    #[test]
    fn every_illustrated_theme_has_both_scenes_and_unique_ids() {
        for name in NAMES {
            let doc = defaults::blank_presentation(defaults::WIDE, named(name), true);
            let master = &doc.masters[0];
            assert!(master.shapes.iter().any(is_art), "{name}");
            assert_eq!(master.layouts.iter().filter(|l| l.shapes.iter().any(is_art)).count(), 2, "{name}");
            let mut ids: Vec<_> = master.shapes.iter().chain(master.layouts.iter().flat_map(|l| &l.shapes)).map(|s| s.id.0).collect();
            let all = ids.len();
            ids.sort_unstable();
            ids.dedup();
            assert_eq!(ids.len(), all, "{name}: shape ids must stay unique");
            assert!(ids.last().is_some_and(|id| *id < doc.next_id || *id <= doc.next_id), "{name}: ids past next_id");
        }
    }

    #[test]
    fn another_theme_takes_the_art_away() {
        let doc = defaults::blank_presentation(defaults::WIDE, named("Sunset Ridge"), true);
        let mut master = (*doc.masters[0]).clone();
        master.theme = named("Paper");
        dress(&mut master, defaults::WIDE, || None);
        let plain = defaults::blank_presentation(defaults::WIDE, named("Paper"), true);
        assert!(!master.shapes.iter().any(is_art));
        for (layout, fresh) in master.layouts.iter().zip(&plain.masters[0].layouts) {
            assert_eq!((&layout.background, layout.show_master_shapes, &layout.color_map), (&fresh.background, fresh.show_master_shapes, &fresh.color_map));
        }
    }
}
