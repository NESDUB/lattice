//! Small stdin/stdout fixture adapter, deliberately independent of serialization
//! crates. Python supplies the JSON preset and specimen records; Rust computes
//! every position, analytic path, SVG path command and delta.
use lattice_chain_core::{
    composition::Continuity,
    intent::GraphId,
    layout::{solve, Dependency, EdgeKind, Footprint, Layout, LayoutConfig, LayoutNode},
    path::Segment,
};
use std::io::{self, BufRead};
fn id(s: &str) -> GraphId {
    GraphId::new(s).expect("valid fixture ID")
}
fn main() {
    let values: Vec<f64> = std::env::args()
        .skip(1)
        .map(|s| s.parse().expect("number"))
        .collect();
    assert_eq!(values.len(), 9);
    let c = LayoutConfig {
        footprint: Footprint {
            left: values[0],
            right: values[1],
            top: values[2],
            bottom: values[3],
        },
        lane_pitch: values[4],
        rank_pitch: values[5],
        clearance: values[6],
        route_stroke: values[7],
        fillet_radius: values[8],
    };
    let mut previous: Option<Layout> = None;
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    for line in io::stdin().lock().lines() {
        let line = line.expect("fixture input");
        let cols: Vec<_> = line.split('\t').collect();
        match cols.as_slice() {
            ["N", name, parent, order, collapsed, planned] => nodes.push(LayoutNode {
                id: id(name),
                parent: if *parent == "-" {
                    None
                } else {
                    Some(id(parent))
                },
                parent_continuity: if *planned == "1" {
                    Continuity::Planned
                } else {
                    Continuity::Solid
                },
                order: order.parse().expect("order"),
                collapsed: *collapsed == "1",
            }),
            ["E", from, to, planned] => edges.push(Dependency {
                from: id(from),
                to: id(to),
                planned: *planned == "1",
            }),
            ["CASE", name] => {
                let plan = solve(&nodes, &edges, c, previous.as_ref()).expect("valid layout");
                println!("CASE\t{name}");
                if let Some(old) = &previous {
                    let d = plan.delta_from(old);
                    println!(
                        "DELTA\t{}\t{}\t{}\t{}\t{}",
                        d.added, d.removed, d.moved, d.unchanged, d.visibility_changed
                    );
                }
                if let Some(b) = plan.bounds() {
                    println!(
                        "BOUNDS\t{}\t{}\t{}\t{}",
                        b.min().x,
                        b.min().y,
                        b.max().x,
                        b.max().y
                    );
                }
                for p in plan.placements().values() {
                    println!(
                        "NODE\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                        p.id.as_str(),
                        p.rank,
                        p.lane,
                        p.center.x,
                        p.center.y,
                        u8::from(p.visible),
                        p.hidden_descendants
                    );
                }
                for r in plan.routes() {
                    let start = r.path.sample_fraction(0.).unwrap().point;
                    let mut svg = format!("M {:.9} {:.9}", start.x, start.y);
                    for seg in r.path.segments() {
                        match *seg {
                            Segment::Line { end, .. } => {
                                svg.push_str(&format!(" L {:.9} {:.9}", end.x, end.y))
                            }
                            Segment::Arc {
                                center,
                                radius,
                                start_angle,
                                sweep,
                            } => {
                                let end = start_angle + sweep;
                                let x = center.x + radius * end.cos();
                                let y = center.y + radius * end.sin();
                                svg.push_str(&format!(
                                    " A {:.9} {:.9} 0 {} {} {:.9} {:.9}",
                                    radius,
                                    radius,
                                    u8::from(sweep.abs() > std::f64::consts::PI),
                                    u8::from(sweep > 0.),
                                    x,
                                    y
                                ));
                            }
                        }
                    }
                    let b = r.path.bounds();
                    println!(
                        "ROUTE\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                        r.from.as_str(),
                        r.to.as_str(),
                        if r.kind == EdgeKind::Ownership {
                            "ownership"
                        } else {
                            "dependency"
                        },
                        if r.continuity == Continuity::Planned {
                            "planned"
                        } else {
                            "solid"
                        },
                        b.min().x,
                        b.min().y,
                        b.max().x,
                        b.max().y,
                        r.path.length(),
                        svg
                    );
                }
                previous = Some(plan);
                nodes.clear();
                edges.clear();
            }
            _ => panic!("invalid fixture line: {line}"),
        }
    }
    assert!(nodes.is_empty() && edges.is_empty());
}
