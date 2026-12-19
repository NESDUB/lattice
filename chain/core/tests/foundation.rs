use lattice_chain_core::{
    anchor::{Anchor, AnchorError},
    geometry::{Bounds, Point, Vector},
    parameters::{ParameterError, ScalarRange},
    path::{expand_octilinear, Path, PathError, Segment},
    primitive::{Geometry, Primitive, PrimitiveError},
    scene::{Node, Scene, SceneError},
    semantic::{Attention, CapabilityState, ColorRole, Rgba8, Status},
    transform::Transform,
};
use std::f64::consts::FRAC_PI_2;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y)
}
fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-8, "{a} versus {b}");
}
fn near_point(a: Point, b: Point) {
    near(a.x, b.x);
    near(a.y, b.y)
}

#[test]
fn bounds_follow_existing_inclusive_contract() {
    let b = Bounds::from_xywh(-2.0, 3.0, 8.0, 4.0).unwrap();
    assert!(b.contains(p(-2.0, 3.0)));
    assert!(b.contains(p(6.0, 7.0)));
    assert!(!b.contains(p(6.01, 7.0)));
    assert!(Bounds::from_xywh(1.0, 2.0, 0.0, 0.0)
        .unwrap()
        .contains(p(1.0, 2.0)));
}
#[test]
fn invalid_bounds_are_rejected() {
    assert!(Bounds::from_xywh(0.0, 0.0, -1.0, 2.0).is_none());
    assert!(Bounds::from_xywh(f64::NAN, 0.0, 1.0, 2.0).is_none());
    assert!(Bounds::from_xywh(f64::MAX, 0.0, f64::MAX, 2.0).is_none());
}
#[test]
fn transform_composition_and_inverse_round_trip() {
    for i in -15..15 {
        let input = p(i as f64, -(i as f64) * 0.25);
        let t = Transform::scale(2.0, 3.0)
            .then(Transform::rotation(i as f64 * 0.13))
            .then(Transform::translation(Vector::new(15.0, -7.0)));
        near_point(t.inverse().unwrap().point(t.point(input)), input);
    }
    let pivot = p(5.0, 7.0);
    let t = Transform::rotation(FRAC_PI_2).about(pivot);
    near_point(t.point(pivot), pivot);
    assert!(Transform::scale(0.0, 1.0).inverse().is_none());
}
#[test]
fn exact_fillet_length_and_tangency() {
    let path = Path::filleted(&[p(0.0, 0.0), p(100.0, 0.0), p(100.0, 100.0)], 10.0).unwrap();
    near(path.length(), 180.0 + FRAC_PI_2 * 10.0);
    assert_eq!(path.segments().len(), 3);
    let start = path.sample(90.0).unwrap();
    near_point(start.point, p(90.0, 0.0));
    near(start.tangent.x, 1.0);
    near(start.tangent.y, 0.0);
    let end = path.sample(90.0 + FRAC_PI_2 * 10.0).unwrap();
    near_point(end.point, p(100.0, 10.0));
    near(end.tangent.x, 0.0);
    near(end.tangent.y, 1.0);
}
#[test]
fn both_turn_directions_project_and_sample() {
    for sign in [-1.0, 1.0] {
        let path =
            Path::filleted(&[p(0.0, 0.0), p(100.0, 0.0), p(100.0, sign * 100.0)], 20.0).unwrap();
        for i in 0..=1000 {
            let sample = path.sample_fraction(i as f64 / 1000.0).unwrap();
            let projection = path.project(sample.point).unwrap();
            near(projection.separation, 0.0);
            near(projection.sample.distance, sample.distance);
            near(sample.tangent.length(), 1.0);
            // Floating-point evaluation at an extremum may differ by a few ulps.
            let b = path.bounds();
            assert!(sample.point.x >= b.min().x - 1e-8 && sample.point.x <= b.max().x + 1e-8);
            assert!(sample.point.y >= b.min().y - 1e-8 && sample.point.y <= b.max().y + 1e-8);
        }
    }
}
#[test]
fn octilinear_waypoints_and_radius_limit() {
    let waypoints = [p(0.0, 0.0), p(30.0, 70.0), p(-25.0, 100.0)];
    let route = expand_octilinear(&waypoints).unwrap();
    for xy in route.windows(2) {
        let delta = xy[1] - xy[0];
        assert!(delta.x == 0.0 || delta.y == 0.0 || delta.x.abs() == delta.y.abs());
    }
    assert!(waypoints.iter().all(|x| route.contains(x)));
    let path = Path::octilinear(&waypoints, 1000.0).unwrap();
    near_point(path.sample_fraction(0.0).unwrap().point, waypoints[0]);
    near_point(path.sample_fraction(1.0).unwrap().point, waypoints[2]);
    for segment in path.segments() {
        assert!(segment.length() > 0.0);
        if let Segment::Arc { radius, .. } = segment {
            assert!(*radius < 1000.0);
        }
    }
}
#[test]
fn backtracking_is_preserved_and_bad_input_rejected() {
    let path = Path::filleted(&[p(0.0, 0.0), p(5.0, 0.0), p(5.0, 0.0), p(0.0, 0.0)], 4.0).unwrap();
    near(path.length(), 10.0);
    near_point(path.sample(5.0).unwrap().point, p(5.0, 0.0));
    assert_eq!(
        Path::octilinear(&[p(0.0, 0.0)], 0.0),
        Err(PathError::TooFewPoints)
    );
    assert_eq!(
        Path::filleted(&[p(0.0, 0.0), p(1.0, 1.0)], -1.0),
        Err(PathError::InvalidRadius)
    );
    assert!(path.sample(f64::NAN).is_none());
    assert!(path.project(p(0.0, f64::INFINITY)).is_none());
}
#[test]
fn projection_at_endpoints_and_off_path() {
    let path = Path::filleted(&[p(0.0, 0.0), p(100.0, 0.0)], 0.0).unwrap();
    let q = path.project(p(25.0, 12.0)).unwrap();
    near(q.sample.distance, 25.0);
    near(q.separation, 12.0);
    near_point(path.sample(-1.0).unwrap().point, p(0.0, 0.0));
    near_point(path.sample(101.0).unwrap().point, p(100.0, 0.0));
}
#[test]
fn capsule_is_a_rounded_rectangle_and_invalid_radius_fails() {
    let b = Bounds::from_xywh(10.0, 20.0, 40.0, 12.0).unwrap();
    let capsule = Primitive::rounded_rect(b, 6.0).unwrap();
    assert_eq!(
        capsule.geometry(),
        &Geometry::RoundedRect {
            bounds: b,
            radius: 6.0
        }
    );
    assert_eq!(
        Primitive::rounded_rect(b, 7.0),
        Err(PrimitiveError::InvalidRadius)
    );
    assert_eq!(
        Primitive::circle(p(0.0, 0.0), f64::NAN),
        Err(PrimitiveError::InvalidRadius)
    );
}
#[test]
fn anchors_transform_as_points_and_vectors() {
    let a = Anchor::new("entry", p(1.0, 0.0), Some(Vector::new(2.0, 0.0))).unwrap();
    let t = Transform::rotation(FRAC_PI_2).then(Transform::translation(Vector::new(10.0, 0.0)));
    let result = a.transformed(t).unwrap();
    near_point(result.point(), p(10.0, 1.0));
    near(result.direction().unwrap().x, 0.0);
    near(result.direction().unwrap().y, 1.0);
    assert_eq!(
        Anchor::new("entry", p(0.0, 0.0), Some(Vector::default())),
        Err(AnchorError::InvalidDirection)
    );
}
fn node(id: &str, parent: Option<&str>, transform: Transform, z_index: i32) -> Node {
    Node {
        id: id.into(),
        parent: parent.map(str::to_owned),
        transform,
        z_index,
        primitive: Some(Primitive::circle(p(0.0, 0.0), 5.0).unwrap()),
        anchors: vec![Anchor::new("east", p(5.0, 0.0), None).unwrap()],
        status: None,
    }
}
#[test]
fn scene_transform_and_draw_order_are_deterministic() {
    let mut root = node(
        "root",
        None,
        Transform::translation(Vector::new(100.0, 0.0)),
        0,
    );
    root.primitive = None;
    let a = node(
        "a",
        Some("root"),
        Transform::translation(Vector::new(2.0, 1.0)),
        4,
    );
    let b = node(
        "b",
        Some("a"),
        Transform::translation(Vector::new(3.0, 7.0)),
        4,
    );
    let scene = Scene::new(vec![b.clone(), root.clone(), a.clone()]).unwrap();
    assert_eq!(scene, Scene::new(vec![a, b, root]).unwrap());
    near_point(
        scene.world_anchor("b", "east").unwrap().point(),
        p(110.0, 8.0),
    );
    near_point(
        scene.world_bounds("b").unwrap().unwrap().min(),
        p(100.0, 3.0),
    );
    assert_eq!(
        scene
            .draw_order()
            .iter()
            .map(|n| n.id.as_str())
            .collect::<Vec<_>>(),
        ["a", "b"]
    );
}
#[test]
fn scene_hierarchy_and_duplicate_anchors_are_checked() {
    let identity = Transform::IDENTITY;
    assert_eq!(
        Scene::new(vec![node("a", Some("missing"), identity, 0)]),
        Err(SceneError::MissingParent("missing".into()))
    );
    assert!(matches!(
        Scene::new(vec![
            node("a", Some("b"), identity, 0),
            node("b", Some("a"), identity, 0)
        ]),
        Err(SceneError::ParentCycle(_))
    ));
    assert!(matches!(
        Scene::new(vec![
            node("a", None, identity, 0),
            node("a", None, identity, 0)
        ]),
        Err(SceneError::DuplicateId(_))
    ));
    let mut duplicate = node("a", None, identity, 0);
    duplicate.anchors.push(duplicate.anchors[0].clone());
    assert!(matches!(
        Scene::new(vec![duplicate]),
        Err(SceneError::DuplicateAnchor { .. })
    ));
}
#[test]
fn tunable_numeric_values_are_checked() {
    let r = ScalarRange::new(2.0, 10.0, 4.0).unwrap();
    assert_eq!(r.default_value(), 4.0);
    assert_eq!(r.from_normalized(0.25), Ok(4.0));
    assert_eq!(r.validate(1.0), Err(ParameterError::OutsideRange));
    assert_eq!(r.from_normalized(f64::NAN), Err(ParameterError::NonFinite));
}
#[test]
fn semantic_attention_does_not_change_active_state() {
    let s = Status {
        state: CapabilityState::Active,
        decision: true,
        blocked: true,
        review: true,
        focused: true,
        paused: false,
    };
    assert_eq!(s.primary_attention(), Some(Attention::Blocked));
    assert_eq!(s.state.color_role(), ColorRole::Active);
    assert_eq!(ColorRole::Active.rgba(), Rgba8(0x79, 0xb9, 0xff, 255));
    assert_eq!(ColorRole::Decision.rgba(), Rgba8(0xff, 0xd0, 0x74, 255));
}
