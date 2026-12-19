use lattice_chain_core::{
    composition::Continuity,
    geometry::Point,
    intent::GraphId,
    layout::{
        solve, Dependency, EdgeKind, Footprint, Layout, LayoutConfig, LayoutError, LayoutNode,
        MAX_NODES,
    },
    path::Segment,
};
fn id(s: &str) -> GraphId {
    GraphId::new(s).unwrap()
}
fn node(name: &str, parent: Option<&str>, order: i32) -> LayoutNode {
    LayoutNode {
        id: id(name),
        parent: parent.map(id),
        parent_continuity: Continuity::Solid,
        order,
        collapsed: false,
    }
}
fn dep(from: &str, to: &str, planned: bool) -> Dependency {
    Dependency {
        from: id(from),
        to: id(to),
        planned,
    }
}
fn cfg() -> LayoutConfig {
    LayoutConfig {
        footprint: Footprint {
            left: 36.,
            right: 234.,
            top: 42.,
            bottom: 64.,
        },
        lane_pitch: 310.,
        rank_pitch: 224.,
        clearance: 8.,
        route_stroke: 6.,
        fillet_radius: 13.6,
    }
}
fn forest() -> Vec<LayoutNode> {
    vec![
        node("root", None, 0),
        node("audit", Some("root"), 0),
        node("core", Some("root"), 1),
        node("import", Some("audit"), 0),
        node("database", Some("core"), 1),
        node("ready", Some("import"), 0),
        node("live", Some("ready"), 0),
    ]
}
fn plan(n: &[LayoutNode], d: &[Dependency], p: Option<&Layout>) -> Layout {
    solve(n, d, cfg(), p).unwrap()
}
fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-6, "{a} != {b}")
}
fn check(l: &Layout, c: LayoutConfig) {
    let positions: Vec<_> = l.placements().values().collect();
    for (i, a) in positions.iter().enumerate() {
        for b in positions.iter().skip(i + 1) {
            assert!(
                a.occupied.max().x < b.occupied.min().x
                    || a.occupied.min().x > b.occupied.max().x
                    || a.occupied.max().y < b.occupied.min().y
                    || a.occupied.min().y > b.occupied.max().y
            );
        }
    }
    for r in l.routes() {
        let a = &l.placements()[&r.from];
        let b = &l.placements()[&r.to];
        assert!(a.rank < b.rank && a.visible && b.visible);
        assert_eq!(r.waypoints[0], a.center);
        assert_eq!(*r.waypoints.last().unwrap(), b.center);
        let p0 = r.path.sample_fraction(0.).unwrap();
        let p1 = r.path.sample_fraction(1.).unwrap();
        near(p0.point.x, a.center.x);
        near(p0.point.y, a.center.y);
        near(p1.point.x, b.center.x);
        near(p1.point.y, b.center.y);
        for w in r.waypoints.windows(2) {
            let d = w[1] - w[0];
            assert!(d.y >= -1e-7);
            assert!(
                d.x.abs() < 1e-6 || d.y.abs() < 1e-6 || (d.x.abs() - d.y.abs()).abs() < 1e-6,
                "{w:?}"
            );
        }
        for segment in r.path.segments() {
            if let Segment::Arc { radius, .. } = segment {
                assert!(*radius <= c.fillet_radius + 1e-7)
            }
        }
        // Independently sample the analytic path, including all hidden slots.
        for i in 0..=150 {
            let point = r.path.sample_fraction(i as f64 / 150.).unwrap().point;
            for other in positions.iter().filter(|p| p.id != r.from && p.id != r.to) {
                let m = c.clearance + c.route_stroke / 2.;
                assert!(
                    point.x < other.occupied.min().x - m
                        || point.x > other.occupied.max().x + m
                        || point.y < other.occupied.min().y - m
                        || point.y > other.occupied.max().y + m
                );
            }
        }
    }
}
#[test]
fn empty_graph_is_valid() {
    let l = plan(&[], &[], None);
    assert!(l.placements().is_empty() && l.routes().is_empty() && l.bounds().is_none());
}
#[test]
fn roots_and_fanout_are_disjoint_and_ordered() {
    let l = plan(
        &[
            node("a", None, 0),
            node("b", None, 1),
            node("c", Some("a"), 0),
            node("d", Some("a"), 1),
            node("e", Some("a"), 2),
        ],
        &[],
        None,
    );
    assert_eq!(l.placements()[&id("a")].lane, 0);
    assert_eq!(l.placements()[&id("c")].lane, 0);
    assert_eq!(l.placements()[&id("d")].lane, 1);
    assert_eq!(l.placements()[&id("e")].lane, -1);
    check(&l, cfg());
}
#[test]
fn input_permutations_are_identical() {
    let mut n = forest();
    let mut d = vec![dep("database", "ready", false), dep("audit", "live", true)];
    let l = plan(&n, &d, None);
    n.reverse();
    d.reverse();
    assert_eq!(l, plan(&n, &d, None));
}
#[test]
fn joins_extend_rank_for_every_predecessor() {
    let mut n = forest();
    n.push(node("schema", Some("database"), 1));
    let l = plan(&n, &[dep("schema", "ready", false)], None);
    assert_eq!(l.placements()[&id("ready")].rank, 4);
    assert_eq!(l.placements()[&id("live")].rank, 5);
    check(&l, cfg());
}
#[test]
fn stable_lane_reservation_prevents_insertion_displacement() {
    let mut n = forest();
    let l = plan(&n, &[], None);
    n.push(node("new", Some("root"), -99));
    n.push(node("child", Some("new"), -99));
    let next = plan(&n, &[], Some(&l));
    let d = next.delta_from(&l);
    assert_eq!((d.added, d.moved, d.unchanged), (2, 0, 7));
    assert_eq!(next.placements()[&id("new")].lane, -1);
    check(&next, cfg());
}
#[test]
fn collapsed_descendants_keep_slots_and_cross_dependencies_do_not_reveal_them() {
    let mut n = forest();
    let d = vec![dep("database", "ready", false)];
    let before = plan(&n, &d, None);
    n.iter_mut().find(|n| n.id == id("core")).unwrap().collapsed = true;
    let after = plan(&n, &d, Some(&before));
    assert_eq!(after.delta_from(&before).visibility_changed, 1);
    assert_eq!(after.delta_from(&before).moved, 0);
    assert!(!after.placements()[&id("database")].visible);
    assert_eq!(after.placements()[&id("core")].hidden_descendants, 1);
    assert!(after.placements()[&id("ready")].visible);
    assert!(after
        .routes()
        .iter()
        .all(|r| r.from != id("database") && r.to != id("database")));
    n.iter_mut().find(|n| n.id == id("core")).unwrap().collapsed = false;
    assert_eq!(before, plan(&n, &d, Some(&after)));
}
#[test]
fn nested_collapse_counts_all_owned_descendants() {
    let mut n = forest();
    n[0].collapsed = true;
    n[2].collapsed = true;
    let l = plan(&n, &[], None);
    assert_eq!(l.placements()[&id("root")].hidden_descendants, 6);
    assert_eq!(l.placements().values().filter(|p| p.visible).count(), 1);
    assert!(l.routes().is_empty());
}
#[test]
fn same_lane_long_skip_uses_a_whitespace_channel() {
    let n = vec![
        node("a", None, 0),
        node("b", Some("a"), 0),
        node("c", Some("b"), 0),
        node("d", Some("c"), 0),
    ];
    let l = plan(&n, &[dep("a", "d", true)], None);
    let route = l
        .routes()
        .iter()
        .find(|r| r.kind == EdgeKind::Dependency)
        .unwrap();
    assert_eq!(route.continuity, Continuity::Planned);
    assert!(route.waypoints.iter().any(|p| p.x > cfg().footprint.right));
    check(&l, cfg());
}
#[test]
fn clear_same_lane_is_straight() {
    let n = vec![
        node("a", None, 0),
        node("b", None, 1),
        node("c", Some("b"), 0),
        node("d", Some("a"), 0),
    ];
    let l = plan(&n, &[dep("c", "d", false)], None);
    let r = l
        .routes()
        .iter()
        .find(|r| r.from == id("a") && r.to == id("d"))
        .unwrap();
    assert_eq!(r.waypoints.len(), 2);
    check(&l, cfg());
}
#[test]
fn dependency_rank_change_is_reported_not_hidden() {
    let n = forest();
    let before = plan(&n, &[], None);
    let after = plan(&n, &[dep("database", "import", false)], Some(&before));
    assert_eq!(after.placements()[&id("import")].rank, 3);
    assert_eq!(after.delta_from(&before).moved, 3);
    check(&after, cfg());
}
#[test]
fn deletion_releases_lane_and_reports_removal() {
    let mut n = forest();
    let before = plan(&n, &[], None);
    n.retain(|n| n.id != id("database"));
    let after = plan(&n, &[], Some(&before));
    assert_eq!(after.delta_from(&before).removed, 1);
    assert_eq!(after.delta_from(&before).moved, 0);
}
#[test]
fn invalid_graphs_are_not_silently_repaired() {
    let n = forest();
    assert!(matches!(
        solve(&n, &[dep("live", "audit", false)], cfg(), None),
        Err(LayoutError::Cycle)
    ));
    assert!(matches!(
        solve(&n, &[dep("missing", "audit", false)], cfg(), None),
        Err(LayoutError::MissingNode(_))
    ));
    assert!(matches!(
        solve(&n, &[dep("root", "audit", false)], cfg(), None),
        Err(LayoutError::DuplicateEdge(..))
    ));
    let mut duplicate = n.clone();
    duplicate.push(n[0].clone());
    assert!(matches!(
        solve(&duplicate, &[], cfg(), None),
        Err(LayoutError::DuplicateNode(_))
    ));
    assert!(matches!(
        solve(&[node("x", Some("missing"), 0)], &[], cfg(), None),
        Err(LayoutError::MissingNode(_))
    ));
    assert!(matches!(
        solve(&[node("x", Some("x"), 0)], &[], cfg(), None),
        Err(LayoutError::Cycle)
    ));
}
#[test]
fn impossible_or_nonfinite_tuning_fails_early() {
    for bad in [
        LayoutConfig {
            lane_pitch: 270.,
            ..cfg()
        },
        LayoutConfig {
            rank_pitch: 100.,
            ..cfg()
        },
        LayoutConfig {
            fillet_radius: f64::NAN,
            ..cfg()
        },
        LayoutConfig {
            clearance: -1.,
            ..cfg()
        },
    ] {
        assert_eq!(
            solve(&forest(), &[], bad, None),
            Err(LayoutError::InvalidConfig)
        );
    }
    let huge = vec![node("x", None, 0); MAX_NODES + 1];
    assert_eq!(
        solve(&huge, &[], cfg(), None),
        Err(LayoutError::LimitExceeded)
    );
}
#[test]
fn varied_dags_have_clearance_and_repeatability() {
    for seed in 1..=32_u64 {
        let mut state = seed;
        let mut next = || {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            state >> 32
        };
        let names: Vec<_> = (0..24).map(|i| format!("n{i:02}")).collect();
        let n: Vec<_> = names
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let parent = if i == 0 || next() % 5 == 0 {
                    None
                } else {
                    Some(names[next() as usize % i].as_str())
                };
                node(name, parent, (next() % 8) as i32)
            })
            .collect();
        let mut d = Vec::new();
        for i in 1..24 {
            for j in 0..i {
                if next() % 13 == 0 && n[i].parent.as_ref() != Some(&n[j].id) {
                    d.push(dep(&names[j], &names[i], next() % 2 == 0));
                }
            }
        }
        let l = plan(&n, &d, None);
        check(&l, cfg());
        assert_eq!(l, plan(&n, &d, Some(&l)));
    }
}
#[test]
fn bounds_include_route_and_visible_footprints() {
    let l = plan(&forest(), &[dep("root", "live", true)], None);
    let b = l.bounds().unwrap();
    for p in l.placements().values().filter(|p| p.visible) {
        assert!(b.contains(p.occupied.min()) && b.contains(p.occupied.max()));
    }
    for route in l.routes() {
        assert!(b.contains(route.path.bounds().min()) && b.contains(route.path.bounds().max()));
    }
    assert!(b.contains(Point::ORIGIN));
}

#[test]
fn checkpoint_hints_restore_and_validate_without_a_prior_scene() {
    use lattice_chain_core::layout::{solve_with_hints, LaneHint};
    let mut n = forest();
    let before = plan(&n, &[], None);
    n.push(node("new", Some("root"), -1));
    let hints = before.lane_hints();
    assert_eq!(
        solve_with_hints(&n, &[], cfg(), &hints).unwrap(),
        plan(&n, &[], Some(&before))
    );
    let mut invalid = hints;
    invalid.insert(
        id("root"),
        LaneHint {
            rank: 0,
            lane: i32::MIN,
        },
    );
    assert_eq!(
        solve_with_hints(&n, &[], cfg(), &invalid),
        Err(LayoutError::InvalidHint(id("root")))
    );
}
#[test]
fn planned_ownership_preserves_rank_and_changes_only_continuity() {
    let mut n = forest();
    let before = plan(&n, &[], None);
    n[1].parent_continuity = Continuity::Planned;
    let after = plan(&n, &[], Some(&before));
    assert_eq!(before.placements(), after.placements());
    let route = after.routes().iter().find(|r| r.to == id("audit")).unwrap();
    assert_eq!(route.kind, EdgeKind::Ownership);
    assert_eq!(route.continuity, Continuity::Planned);
}
