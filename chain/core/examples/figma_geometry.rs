//! Export foundational path specimens and semantic colors for Phase 2.
//! This is a development fixture, not a Figma or WebGL renderer.
use lattice_chain_core::{
    geometry::Point,
    path::{Path, Segment},
    semantic::{ColorRole, Rgba8},
};
use std::fmt::Write;

fn svg_path(points: &[(f64, f64)], radius: f64) -> String {
    let points: Vec<_> = points.iter().map(|&(x, y)| Point::new(x, y)).collect();
    let path = Path::octilinear(&points, radius).unwrap();
    let mut svg = format!("M {} {}", points[0].x, points[0].y);
    for segment in path.segments() {
        match *segment {
            Segment::Line { end, .. } => write!(svg, " L {:.9} {:.9}", end.x, end.y).unwrap(),
            Segment::Arc {
                center,
                radius,
                start_angle,
                sweep,
            } => {
                let angle = start_angle + sweep;
                let end = Point::new(
                    center.x + radius * angle.cos(),
                    center.y + radius * angle.sin(),
                );
                write!(
                    svg,
                    " A {:.9} {:.9} 0 0 {} {:.9} {:.9}",
                    radius,
                    radius,
                    u8::from(sweep > 0.0),
                    end.x,
                    end.y
                )
                .unwrap();
            }
        }
    }
    svg
}

fn main() {
    let colors = [
        ("canvas", ColorRole::Canvas),
        ("text", ColorRole::Text),
        ("route", ColorRole::Route),
        ("uncommitted", ColorRole::Uncommitted),
        ("active", ColorRole::Active),
        ("settled", ColorRole::Settled),
        ("decision", ColorRole::Decision),
        ("blocked", ColorRole::Blocked),
        ("review", ColorRole::Review),
        ("focus", ColorRole::Focus),
    ];
    let palette = colors
        .iter()
        .map(|(name, role)| {
            let Rgba8(r, g, b, _) = role.rgba();
            format!("\"{name}\": \"#{r:02X}{g:02X}{b:02X}\"")
        })
        .collect::<Vec<_>>()
        .join(", ");
    // Provisional 40-unit design grid and 0.34G radius.
    let radius: f64 = std::env::args()
        .nth(1)
        .expect("pass geometryDefaults.fillet-radius from primitives.json")
        .parse()
        .expect("valid numeric fillet radius");
    let specimens: [(&str, &[(f64, f64)]); 5] = [
        ("straight", &[(8., 44.), (120., 44.)]),
        ("bend45", &[(32., 8.), (32., 40.), (72., 80.)]),
        ("bend90", &[(32., 8.), (32., 64.), (112., 64.)]),
        (
            "branchRight",
            &[(64., 8.), (64., 28.), (104., 68.), (104., 80.)],
        ),
        (
            "branchLeft",
            &[(64., 8.), (64., 28.), (24., 68.), (24., 80.)],
        ),
    ];
    let paths = specimens
        .iter()
        .map(|(name, points)| format!("\"{name}\": \"{}\"", svg_path(points, radius)))
        .collect::<Vec<_>>()
        .join(",\n    ");
    println!("{{\n  \"palette\": {{{palette}}},\n  \"paths\": {{\n    {paths}\n  }}\n}}");
}
