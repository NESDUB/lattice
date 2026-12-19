//! Cross-renderer meter: numeric values are passed from the shared design specs.
use lattice_chain_core::{
    composition::{Station, StationMeasures},
    geometry::Vector,
    intent::GraphId,
    primitive::Geometry,
    semantic::{CapabilityState, Status},
};
fn main() {
    let a: Vec<f64> = std::env::args()
        .skip(1)
        .map(|s| s.parse().expect("numeric design measurement"))
        .collect();
    assert_eq!(a.len(), 10);
    let m = StationMeasures {
        ring_radius: a[0],
        ring_stroke: a[1],
        active_dot_radius: a[2],
        pulse_inner_radius: a[3],
        pulse_outer_radius: a[4],
        pulse_stroke: a[5],
        outer_opacity: a[6],
        focus_scale: a[7],
        label_offset: Vector::new(a[8], a[9]),
    };
    let s = Station::new(
        GraphId::new("fixture/price-mapping").unwrap(),
        "Price mapping",
        Some("LLM".into()),
        Status {
            state: CapabilityState::Active,
            decision: false,
            blocked: true,
            review: false,
            focused: true,
            paused: true,
        },
    )
    .unwrap();
    for part in s.visual(m).unwrap().parts {
        let Geometry::Circle { radius, .. } = part.primitive.geometry() else {
            panic!("expected circle");
        };
        println!(
            "{:?}\t{}\t{}\t{}",
            part.kind,
            2. * radius,
            part.stroke.map_or(0., |s| s.width),
            part.opacity
        );
    }
}
