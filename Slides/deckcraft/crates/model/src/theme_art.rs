//! Backgrounds and decorative shapes of the illustrated built-in themes. They live on the slide
//! master as ordinary shapes, so they save to `.pptx` and look the same in PowerPoint.

use deckcraft_color::{ColorTransform, SchemeSlot};
use deckcraft_geom::Size;

use crate::style::{ColorRef, Fill, Gradient, GradientShape, GradientStop, Line};
use crate::{Geom, Master, Shape, ShapeId, Xfrm};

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

const fn p(geom: &'static str, at: [f64; 4], rot: f64, slot: SchemeSlot, alpha: i32) -> Piece {
    Piece { geom, at, rot, slot, alpha }
}

use SchemeSlot::{Accent1, Accent2, Accent3, Accent4};

/// Themes with art: name, where the background gradient ends (none: plain) and its angle, shapes.
/// The art keeps to the edges: titles and text of every layout sit between 5% and 95%.
type Art = (&'static str, Option<(SchemeSlot, f64)>, &'static [Piece]);
const ART: &[Art] = &[
    (
        "Prism",
        None,
        &[
            p("rtTriangle", [0.0, 0.0, 0.05, 1.0], 0.0, Accent1, 100),
            p("rtTriangle", [0.0, 0.45, 0.10, 0.55], 0.0, Accent2, 70),
            p("rect", [0.0, 0.975, 1.0, 0.025], 0.0, Accent1, 100),
        ],
    ),
    (
        "Boardroom",
        None,
        &[p("rect", [0.0, 0.0, 0.03, 1.0], 0.0, Accent1, 100), p("rect", [0.03, 0.0, 0.007, 1.0], 0.0, Accent2, 100)],
    ),
    (
        "Midnight Aurora",
        Some((SchemeSlot::Lt2, 45.0)),
        &[
            p("ellipse", [0.80, -0.35, 0.40, 0.71], 0.0, Accent1, 22),
            p("ellipse", [0.90, -0.12, 0.26, 0.46], 0.0, Accent2, 28),
            p("ellipse", [-0.14, 0.76, 0.30, 0.53], 0.0, Accent3, 16),
        ],
    ),
    (
        "Crimson Stage",
        Some((SchemeSlot::Lt2, 90.0)),
        &[p("rect", [0.0, 0.0, 1.0, 0.022], 0.0, Accent1, 100), p("parallelogram", [0.90, 0.0, 0.16, 0.07], 0.0, Accent1, 100)],
    ),
    (
        "Blueprint",
        Some((SchemeSlot::Lt2, 135.0)),
        &[
            p("frame", [0.012, 0.021, 0.976, 0.958], 0.0, Accent1, 35),
            p("rect", [0.0, 0.955, 0.30, 0.045], 0.0, Accent2, 100),
        ],
    ),
    (
        "Botanica",
        None,
        &[
            p("teardrop", [0.93, -0.06, 0.12, 0.21], 180.0, Accent1, 85),
            p("teardrop", [0.88, -0.09, 0.09, 0.16], 200.0, Accent2, 70),
            p("teardrop", [-0.04, 0.88, 0.10, 0.18], 0.0, Accent3, 80),
        ],
    ),
    (
        "Citrus Pop",
        None,
        &[
            p("ellipse", [-0.06, -0.10, 0.13, 0.23], 0.0, Accent1, 100),
            p("ellipse", [0.93, 0.84, 0.14, 0.25], 0.0, Accent2, 100),
            p("ellipse", [0.89, 0.93, 0.05, 0.09], 0.0, Accent4, 100),
        ],
    ),
    (
        "Gallery Wall",
        Some((SchemeSlot::Lt2, 90.0)),
        &[p("rect", [0.0, 0.0, 1.0, 0.012], 0.0, Accent2, 100), p("rect", [0.0, 0.94, 1.0, 0.06], 0.0, Accent1, 100)],
    ),
];

fn art(theme: &str) -> Option<&'static Art> {
    ART.iter().find(|(name, ..)| *name == theme)
}

/// The decorative shapes of a built-in theme, for its gallery tile.
pub fn pieces(theme: &str) -> &'static [Piece] {
    art(theme).map_or(&[], |(.., pieces)| pieces)
}

/// The first background fill of a theme's format scheme: a gradient where the art asks for one.
pub(crate) fn background(theme: &str) -> Option<Fill> {
    let (_, gradient, _) = art(theme)?;
    let (slot, angle) = (*gradient)?;
    Some(Fill::Gradient(Gradient {
        tile: [0.0; 4],
        stops: vec![
            GradientStop { pos: 0.0, color: ColorRef::scheme(SchemeSlot::Lt1) },
            GradientStop { pos: 1.0, color: ColorRef::scheme(slot) },
        ],
        shape: GradientShape::Linear { angle, scaled: false },
        rotate_with_shape: true,
        flip: None,
    }))
}

const NAME: &str = "Theme Art";

/// Replaces the art on `master` with its theme's. `alloc` gives fresh shape ids; without one the
/// theme goes undecorated rather than sharing an id.
pub fn dress(master: &mut Master, size: Size, mut alloc: impl FnMut() -> Option<u32>) {
    master.shapes.retain(|shape| !shape.name.starts_with(NAME));
    let shapes: Vec<Shape> = pieces(&master.theme.name)
        .iter()
        .enumerate()
        .map_while(|(k, piece)| {
            let [x, y, w, h] = piece.at;
            Some(Shape {
                id: ShapeId(alloc()?),
                name: format!("{NAME} {}", k + 1),
                xfrm: Some(Xfrm { x: x * size.width, y: y * size.height, w: w * size.width, h: h * size.height, rot: piece.rot, ..Default::default() }),
                geom: Geom::preset(piece.geom),
                fill: Some(Fill::solid(ColorRef::scheme(piece.slot).with(ColorTransform::Alpha(piece.alpha * 1000)))),
                line: Some(Line::none()),
                decorative: true,
                ..Default::default()
            })
        })
        .collect();
    // Behind the placeholders.
    master.shapes.splice(0..0, shapes);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{defaults, theme};

    #[test]
    fn art_belongs_to_real_themes_and_leaves_with_them() {
        for (name, ..) in ART {
            assert!(theme::builtin_themes().iter().any(|t| t.name == *name), "{name}");
        }
        let named = |name: &str| theme::builtin_themes().into_iter().find(|t| t.name == name).unwrap();
        let doc = defaults::blank_presentation(defaults::WIDE, named("Midnight Aurora"), true);
        let mut master = (*doc.masters[0]).clone();
        let count = |m: &Master| m.shapes.iter().filter(|s| s.name.starts_with(NAME)).count();
        assert_eq!(count(&master), 3);
        let mut ids: Vec<_> = master.shapes.iter().chain(master.layouts.iter().flat_map(|l| &l.shapes)).map(|s| s.id.0).collect();
        let all = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), all, "shape ids must stay unique");
        master.theme = named("Paper");
        dress(&mut master, defaults::WIDE, || None);
        assert_eq!(count(&master), 0);
    }
}
