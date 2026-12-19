use lattice_chain_core::{
    composition::{
        attach, ActionTreatment, BranchGate, CompositionError, Continuity, Coverage,
        DecisionOption, DecisionSwitch, RouteSection, Station, StationMeasures, StationPartKind,
    },
    geometry::{Point, Vector},
    intent::{ActionIntent, GraphId},
    path::Path,
    primitive::Geometry,
    semantic::{Attention, CapabilityState, ColorRole, Status},
};
fn id(s: &str) -> GraphId {
    GraphId::new(s).unwrap()
}
fn status(state: CapabilityState) -> Status {
    Status {
        state,
        decision: false,
        blocked: false,
        review: false,
        focused: false,
        paused: false,
    }
}
fn measures() -> StationMeasures {
    StationMeasures {
        ring_radius: 10.,
        ring_stroke: 3.,
        active_dot_radius: 3.,
        pulse_inner_radius: 14.,
        pulse_outer_radius: 19.,
        pulse_stroke: 2.,
        outer_opacity: 0.4,
        focus_scale: 1.6,
        label_offset: Vector::new(42., -18.),
    }
}
fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-8, "{a} != {b}");
}
fn point(a: Point, b: Point) {
    near(a.x, b.x);
    near(a.y, b.y);
}
fn radius(g: &Geometry) -> f64 {
    match g {
        Geometry::Circle { radius, .. } => *radius,
        _ => panic!("expected circle"),
    }
}
fn station(s: Status) -> Station {
    Station::new(id("cap-1"), "Catalog audit", Some("Human".into()), s).unwrap()
}
#[test]
fn stable_ids_not_labels_or_whitespace() {
    assert!(GraphId::new("").is_none());
    assert!(GraphId::new(" cap").is_none());
    assert!(GraphId::new("cap\n").is_none());
    assert_eq!(id("migration/catalog").as_str(), "migration/catalog");
    assert!(Station::new(id("x"), " ", None, status(CapabilityState::Active)).is_err());
}
#[test]
fn station_state_composes_existing_semantic_geometry() {
    let cases = [
        (CapabilityState::Uncommitted, 1, ColorRole::Uncommitted),
        (CapabilityState::Active, 2, ColorRole::Active),
        (CapabilityState::Settled, 1, ColorRole::Settled),
    ];
    for (state, count, role) in cases {
        let s = station(status(state));
        let p = s.visual(measures()).unwrap();
        assert_eq!(p.parts.len(), count);
        assert_eq!(p.parts[0].kind, StationPartKind::Marker);
        assert_eq!(p.parts[0].stroke.unwrap().role, role);
        assert_eq!(
            p.parts[0].fill,
            Some(if state == CapabilityState::Settled {
                role
            } else {
                ColorRole::Canvas
            })
        );
        near(radius(p.parts[0].primitive.geometry()), 10.);
        assert_eq!(s.status().state, state);
        assert_eq!(p.center_anchor.point(), Point::ORIGIN);
        assert_eq!(p.label_anchor.point(), Point::new(42., -18.));
    }
}
#[test]
fn each_attention_role_is_independent_of_state() {
    for (decision, blocked, review, expected) in [
        (true, false, false, Attention::Decision),
        (false, true, false, Attention::Blocked),
        (false, false, true, Attention::Review),
    ] {
        let s = station(Status {
            decision,
            blocked,
            review,
            ..status(CapabilityState::Settled)
        });
        let v = s.visual(measures()).unwrap();
        assert_eq!(v.primary_attention, Some(expected));
        assert_eq!(v.parts[0].stroke.unwrap().role, ColorRole::Settled);
        assert_eq!(v.parts[1].stroke.unwrap().role, expected.color_role());
        assert_eq!(v.parts[1].kind, StationPartKind::AttentionOuter);
        assert_eq!(s.status().state, CapabilityState::Settled);
    }
}
#[test]
fn attention_focus_pause_and_precedence_preserve_original_facts() {
    let s = station(Status {
        decision: true,
        blocked: true,
        review: true,
        focused: true,
        paused: true,
        ..status(CapabilityState::Active)
    });
    let v = s.visual(measures()).unwrap();
    assert_eq!(v.primary_attention, Some(Attention::Blocked));
    assert_eq!(v.parts.len(), 6);
    assert_eq!(v.parts[1].kind, StationPartKind::ActiveDot);
    assert_eq!(v.parts[2].stroke.unwrap().role, ColorRole::Blocked);
    assert_eq!(v.parts[4].stroke.unwrap().role, ColorRole::Focus);
    near(radius(v.parts[4].primitive.geometry()), 30.4);
    near(radius(v.parts[5].primitive.geometry()), 22.4);
    near(v.parts[4].stroke.unwrap().width, 3.2);
    near(v.parts[4].opacity, 0.4);
    assert!(s.status().decision && s.status().review && s.status().paused && s.status().focused);
}
#[test]
fn focus_alone_is_not_attention_or_optical_depth() {
    let s = station(Status {
        focused: true,
        ..status(CapabilityState::Uncommitted)
    });
    let v = s.visual(measures()).unwrap();
    assert_eq!(v.primary_attention, None);
    assert_eq!(v.parts.len(), 3);
    assert_eq!(v.parts[1].kind, StationPartKind::FocusOuter);
}
#[test]
fn invalid_station_tuning_rejects_nonfinite_and_overlapping_envelopes() {
    let s = station(status(CapabilityState::Active));
    assert_eq!(
        s.visual(StationMeasures {
            focus_scale: 1.1,
            ..measures()
        }),
        Err(CompositionError::InvalidTuning)
    );
    assert_eq!(
        s.visual(StationMeasures {
            outer_opacity: f64::NAN,
            ..measures()
        }),
        Err(CompositionError::InvalidTuning)
    );
    assert_eq!(
        s.visual(StationMeasures {
            active_dot_radius: 9.,
            ..measures()
        }),
        Err(CompositionError::InvalidTuning)
    );
}
#[test]
fn station_inspect_intent_is_non_mutating() {
    let s = station(status(CapabilityState::Active));
    assert_eq!(
        s.inspect(),
        ActionIntent::InspectCapability {
            capability: id("cap-1")
        }
    );
    assert_eq!(s.status().state, CapabilityState::Active);
}
#[test]
fn route_coverage_is_continuous_arc_length_not_node_state() {
    let path = Path::filleted(
        &[
            Point::new(0., 0.),
            Point::new(0., 80.),
            Point::new(80., 80.),
        ],
        13.6,
    )
    .unwrap();
    let route = RouteSection::new(
        path.clone(),
        Continuity::Solid,
        Some(Coverage::new(0.37).unwrap()),
    )
    .unwrap();
    near(route.coverage_length().unwrap(), 0.37 * path.length());
    let sample = route.coverage_end().unwrap();
    near(sample.distance, 0.37 * path.length());
    point(sample.point, path.sample_fraction(0.37).unwrap().point);
    assert_eq!(route.track_role(), ColorRole::Route);
    assert_eq!(route.coverage_role(), Some(ColorRole::Active));
    let anchors = route.anchors().unwrap();
    assert_eq!(anchors[0].id(), "in");
    assert_eq!(anchors[1].id(), "out");
    point(anchors[0].point(), Point::ORIGIN);
    point(anchors[1].point(), Point::new(80., 80.));
    near(anchors[0].direction().unwrap().y, 1.);
    near(anchors[1].direction().unwrap().x, 1.);
}
#[test]
fn planned_route_refuses_coverage_and_fractions_are_checked() {
    let p = Path::filleted(&[Point::ORIGIN, Point::new(5., 5.)], 0.).unwrap();
    for bad in [f64::NAN, f64::INFINITY, -0.01, 1.01] {
        assert!(Coverage::new(bad).is_err());
    }
    let planned = RouteSection::new(p.clone(), Continuity::Planned, None).unwrap();
    assert_eq!(planned.coverage_length(), None);
    assert_eq!(
        RouteSection::new(p, Continuity::Planned, Some(Coverage::new(0.).unwrap())),
        Err(CompositionError::PlannedCoverage)
    );
}
#[test]
fn native_capsule_caps_do_not_stretch_and_roles_are_semantic() {
    let action = ActionTreatment::Recommended;
    let p = action.capsule(78., 24., 10.).unwrap();
    assert_eq!(p.bounds().width(), 98.);
    assert_eq!(p.bounds().height(), 24.);
    assert!(matches!(p.geometry(),Geometry::RoundedRect{radius,..} if *radius==12.));
    assert_eq!(action.roles().fill, ColorRole::Canvas);
    assert_eq!(action.roles().stroke, ColorRole::Decision);
    assert_eq!(ActionTreatment::Selected.roles().text, ColorRole::Canvas);
    assert!(action.capsule(f64::NAN, 24., 10.).is_err());
}
#[test]
fn attach_places_named_anchors_at_target_with_clockwise_rotation() {
    let m = attach(
        Point::new(8., 24.),
        Point::new(114., 100.),
        90_f64.to_radians(),
        1.,
    )
    .unwrap();
    point(m.point(Point::new(8., 24.)), Point::new(114., 100.));
    point(m.point(Point::new(120., 24.)), Point::new(114., 212.));
    let focus = attach(Point::new(64., 44.), Point::new(36., 42.), 0., 1.6).unwrap();
    point(focus.point(Point::new(64., 44.)), Point::new(36., 42.));
    assert!(attach(Point::ORIGIN, Point::ORIGIN, 0., -1.).is_err());
}
#[test]
fn branch_gate_counts_and_explicit_toggle_intent() {
    let b = BranchGate::new(id("branch-1"), false, 12);
    assert_eq!(b.hidden_count(), 12);
    assert_eq!(
        b.request_toggle(),
        Some(ActionIntent::SetBranchExpanded {
            branch: id("branch-1"),
            expanded: true
        })
    );
    assert!(!b.expanded());
    let open = BranchGate::new(id("branch-1"), true, 12);
    assert_eq!(open.hidden_count(), 0);
    assert_eq!(
        open.request_toggle(),
        Some(ActionIntent::SetBranchExpanded {
            branch: id("branch-1"),
            expanded: false
        })
    );
    assert_eq!(BranchGate::new(id("none"), false, 0).request_toggle(), None);
}
fn options() -> Vec<DecisionOption> {
    vec![
        DecisionOption::new(id("pilot"), "Pilot 10 signs").unwrap(),
        DecisionOption::new(id("full"), "Full catalog").unwrap(),
    ]
}
fn choice(selected: Option<GraphId>) -> DecisionSwitch {
    DecisionSwitch::new(
        id("import"),
        "Validate catalog import",
        options(),
        Some(id("pilot")),
        selected,
    )
    .unwrap()
}
#[test]
fn decision_recommendation_does_not_preselect_or_execute() {
    let d = choice(None);
    assert_eq!(
        d.treatment(&id("pilot")).unwrap(),
        ActionTreatment::Recommended
    );
    assert_eq!(d.treatment(&id("full")).unwrap(), ActionTreatment::Neutral);
    assert_eq!(d.selected(), None);
    assert_eq!(
        d.request_select(&id("pilot")).unwrap(),
        Some(ActionIntent::SelectDecisionOption {
            decision: id("import"),
            option: id("pilot")
        })
    );
    assert_eq!(d.selected(), None);
    assert_eq!(d.request_clear(), None);
}
#[test]
fn selecting_alternative_and_clearing_are_explicit_requests() {
    let d = choice(Some(id("full")));
    assert_eq!(
        d.treatment(&id("pilot")).unwrap(),
        ActionTreatment::Recommended
    );
    assert_eq!(d.treatment(&id("full")).unwrap(), ActionTreatment::Selected);
    assert_eq!(d.request_select(&id("full")).unwrap(), None);
    assert_eq!(
        d.request_clear(),
        Some(ActionIntent::ClearDecisionSelection {
            decision: id("import")
        })
    );
    assert_eq!(
        d.request_select(&id("pilot")).unwrap(),
        Some(ActionIntent::SelectDecisionOption {
            decision: id("import"),
            option: id("pilot")
        })
    );
    assert_eq!(d.selected(), Some(&id("full")));
    assert_eq!(
        d.request_select(&id("other")),
        Err(CompositionError::UnknownOption)
    );
}
#[test]
fn decision_rejects_duplicate_or_unknown_options() {
    let a = DecisionOption::new(id("pilot"), "Pilot").unwrap();
    assert_eq!(
        DecisionSwitch::new(id("d"), "Choose", vec![a.clone()], None, None),
        Err(CompositionError::TooFewOptions)
    );
    assert_eq!(
        DecisionSwitch::new(id("d"), "Choose", vec![a.clone(), a], None, None),
        Err(CompositionError::DuplicateOption)
    );
    assert_eq!(
        DecisionSwitch::new(id("d"), "Choose", options(), Some(id("missing")), None),
        Err(CompositionError::UnknownOption)
    );
    assert_eq!(
        DecisionSwitch::new(id("d"), "Choose", options(), None, Some(id("missing"))),
        Err(CompositionError::UnknownOption)
    );
}
