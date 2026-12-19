use lattice_chain_core::{
    camera::{Camera, Clip, Projection},
    focus::Focus,
    geometry::{Bounds, Point},
    grid::{Grid, GridError},
    spatial::{Orientation, Point3, Vector3},
    viewport::Viewport,
};
fn approx(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-8, "{a} != {b}");
}
fn same(a: Point, b: Point) {
    approx(a.x, b.x);
    approx(a.y, b.y);
}
fn world(a: Point3, b: Point3) {
    approx(a.x, b.x);
    approx(a.y, b.y);
    approx(a.z, b.z);
}
fn viewport() -> Viewport {
    Viewport::new(448., 560., 1.).unwrap()
}
fn cam(projection: Projection) -> Camera {
    Camera::new(
        Point3::ORIGIN,
        Orientation::IDENTITY,
        projection,
        760.,
        1.,
        Clip::new(1., 100000.).unwrap(),
    )
    .unwrap()
}
#[test]
fn viewport_rejects_invalid_dimensions_and_separates_dpr() {
    assert!(Viewport::new(0., 100., 1.).is_none());
    assert!(Viewport::new(1., 100., 0.).is_none());
    assert!(Viewport::new(f64::MAX, 100., 2.).is_none());
    assert!(Viewport::new(100., 100., f64::NAN).is_none());
    let retina = Viewport::new(448., 560., 2.).unwrap();
    assert_eq!(retina.physical_size(), (896., 1120.));
    let c = cam(Projection::Perspective);
    let p = Point3::new(22., 33., 0.);
    same(
        c.project(viewport(), p).unwrap().screen,
        c.project(retina, p).unwrap().screen,
    );
    same(
        retina.physical_point(Point::new(20., 30.)).unwrap(),
        Point::new(40., 60.),
    );
}
#[test]
fn rotation_order_and_inverse_are_rigid() {
    let o = Orientation::new(0.4, -0.3, 0.9).unwrap();
    let v = Vector3::new(2., -3., 5.);
    let q = o.rotate(v);
    let back = o.inverse_rotate(q);
    approx(back.x, v.x);
    approx(back.y, v.y);
    approx(back.z, v.z);
    approx(q.x * q.x + q.y * q.y + q.z * q.z, 38.);
    let x = Orientation::new(std::f64::consts::FRAC_PI_4, 0., 0.)
        .unwrap()
        .rotate(Vector3::new(0., 1., 0.));
    assert!(x.z > 0.);
    approx(x.y, x.z);
    assert!(Orientation::new(std::f64::consts::FRAC_PI_2, 0., 0.).is_none());
    assert!(Orientation::new(0., 0., f64::NAN).is_none());
}
#[test]
fn flat_projection_at_target_plane_matches_between_modes() {
    let p = Point3::new(45., -62., 0.);
    let a = cam(Projection::Orthographic)
        .project(viewport(), p)
        .unwrap();
    let b = cam(Projection::Perspective).project(viewport(), p).unwrap();
    same(a.screen, Point::new(269., 218.));
    same(a.screen, b.screen);
    approx(a.depth, b.depth);
    approx(a.scale, b.scale);
}
#[test]
fn positive_z_is_near_and_perspective_scales_it() {
    let c = cam(Projection::Perspective);
    let close = c.project(viewport(), Point3::new(40., 0., 200.)).unwrap();
    let far = c.project(viewport(), Point3::new(40., 0., -200.)).unwrap();
    assert!(close.depth < far.depth && close.scale > 1. && far.scale < 1.);
    assert!(close.screen.x > far.screen.x);
    let ortho = cam(Projection::Orthographic);
    same(
        ortho
            .project(viewport(), Point3::new(40., 0., 200.))
            .unwrap()
            .screen,
        ortho
            .project(viewport(), Point3::new(40., 0., -200.))
            .unwrap()
            .screen,
    );
}
#[test]
fn perspective_tilt_recedes_top_edge() {
    let c = cam(Projection::Perspective)
        .with_orientation(Orientation::new(48_f64.to_radians(), 0., 0.).unwrap());
    let top = c.project(viewport(), Point3::new(0., -160., 0.)).unwrap();
    let bottom = c.project(viewport(), Point3::new(0., 160., 0.)).unwrap();
    assert!(top.depth > 760. && bottom.depth < 760. && top.scale < bottom.scale);
    assert!(top.screen.y < 280. && bottom.screen.y > 280.);
}
#[test]
fn clip_is_distinct_from_viewport_containment() {
    let c = cam(Projection::Perspective);
    let outside = c.project(viewport(), Point3::new(1000., 0., 0.)).unwrap();
    assert!(!viewport().bounds().contains(outside.screen));
    assert!(c.project(viewport(), Point3::new(0., 0., 760.)).is_none());
    assert!(c.project(viewport(), Point3::new(0., 0., 761.)).is_none());
    assert!(c
        .project(viewport(), Point3::new(0., 0., -100000.))
        .is_none());
    assert!(c.project(viewport(), Point3::new(0., 0., 759.)).is_some());
    assert!(Clip::new(0., 100.).is_none());
    assert!(Clip::new(10., 10.).is_none());
}
#[test]
fn camera_rejects_nonfinite_and_invalid_optics() {
    assert!(cam(Projection::Perspective).with_distance(0.).is_none());
    assert!(cam(Projection::Perspective).with_zoom(0.).is_none());
    assert!(cam(Projection::Perspective).with_zoom(f64::MAX).is_none());
    assert!(cam(Projection::Perspective)
        .with_target(Point3::new(f64::NAN, 0., 0.))
        .is_none());
    assert!(cam(Projection::Perspective)
        .project(viewport(), Point3::new(f64::INFINITY, 0., 0.))
        .is_none());
}
#[test]
fn projected_point_picks_back_onto_its_plane_in_both_modes() {
    let orientation = Orientation::new(0.47, -0.29, 0.16).unwrap();
    for projection in [Projection::Orthographic, Projection::Perspective] {
        let c = cam(projection)
            .with_orientation(orientation)
            .with_target(Point3::new(90., -20., 14.))
            .unwrap()
            .with_zoom(1.45)
            .unwrap();
        for p in [
            Point3::new(-112., 78., -20.),
            Point3::new(130., -85., -20.),
            Point3::new(42., -74., 45.),
        ] {
            let q = c.project(viewport(), p).unwrap();
            world(c.screen_to_plane(viewport(), q.screen, p.z).unwrap(), p);
        }
    }
}
#[test]
fn rays_behind_the_eye_or_beyond_clip_are_not_picked() {
    let c = cam(Projection::Perspective);
    assert!(c
        .screen_to_plane(viewport(), viewport().center(), 800.)
        .is_none());
    assert!(c
        .screen_to_plane(viewport(), viewport().center(), -100000.)
        .is_none());
    assert!(c
        .screen_to_plane(viewport(), Point::new(f64::NAN, 0.), 0.)
        .is_none());
}
#[test]
fn zoom_about_cursor_preserves_world_anchor_and_target_z() {
    for projection in [Projection::Orthographic, Projection::Perspective] {
        let c = cam(projection).with_orientation(Orientation::new(0.6, 0.18, 0.1).unwrap());
        let cursor = Point::new(118., 430.);
        let anchor = c.screen_to_plane(viewport(), cursor, 0.).unwrap();
        let next = c.zoom_about(viewport(), cursor, 2.7, 0.).unwrap();
        same(next.project(viewport(), anchor).unwrap().screen, cursor);
        approx(next.zoom(), 2.7);
        approx(next.target().z, c.target().z);
        assert_ne!(next.target(), c.target());
    }
}
#[test]
fn panning_preserves_grabbed_world_point() {
    let c =
        cam(Projection::Perspective).with_orientation(Orientation::new(0.55, 0.25, -0.12).unwrap());
    let from = Point::new(102., 190.);
    let to = Point::new(190., 254.);
    let anchor = c.screen_to_plane(viewport(), from, 0.).unwrap();
    let next = c.pan_by(viewport(), from, to, 0.).unwrap();
    same(next.project(viewport(), anchor).unwrap().screen, to);
    approx(next.zoom(), c.zoom());
    assert_eq!(next.orientation(), c.orientation());
}
#[test]
fn fitting_plan_bounds_preserves_padding_and_handles_points() {
    let c = cam(Projection::Perspective).with_orientation(Orientation::new(0.6, 0.18, 0.).unwrap());
    let bounds = Bounds::from_xywh(-90., -60., 180., 120.).unwrap();
    let fit = c.fit_plan(viewport(), bounds, 0., 20.).unwrap();
    assert_eq!(fit.projection(), Projection::Orthographic);
    assert_eq!(fit.orientation(), Orientation::IDENTITY);
    let min = fit
        .project(viewport(), Point3::new(-90., -60., 0.))
        .unwrap()
        .screen;
    let max = fit
        .project(viewport(), Point3::new(90., 60., 0.))
        .unwrap()
        .screen;
    approx(min.x, 20.);
    approx(max.x, 428.);
    assert!(min.y >= 20. && max.y <= 540.);
    let point = Bounds::from_xywh(5., 7., 0., 0.).unwrap();
    let f = c.fit_plan(viewport(), point, 0., 10.).unwrap();
    approx(f.zoom(), c.zoom());
    world(f.target(), Point3::new(5., 7., 0.));
    assert!(c.fit_plan(viewport(), bounds, 0., 224.).is_none());
}
#[test]
fn visible_world_bounds_follow_camera_and_reject_horizon() {
    let c = cam(Projection::Orthographic);
    let b = c.visible_plane_bounds(viewport(), 0.).unwrap();
    same(b.min(), Point::new(-224., -280.));
    same(b.max(), Point::new(224., 280.));
    let tilted = cam(Projection::Perspective)
        .with_orientation(Orientation::new(75_f64.to_radians(), 0., 0.).unwrap());
    assert!(tilted.visible_plane_bounds(viewport(), 0.).is_none());
    let zoomed = c
        .with_zoom(2.)
        .unwrap()
        .visible_plane_bounds(viewport(), 0.)
        .unwrap();
    approx(zoomed.width(), 224.);
    approx(zoomed.height(), 280.);
}
#[test]
fn grid_stays_world_aligned_and_is_bounded() {
    let grid = Grid::new(40.).unwrap();
    let a = grid
        .sample(Bounds::from_xywh(-45., -45., 100., 100.).unwrap(), 100)
        .unwrap();
    assert_eq!(a.points.len(), 9);
    assert!(a.points.contains(&Point::ORIGIN));
    let b = grid
        .sample(Bounds::from_xywh(-25., -25., 100., 100.).unwrap(), 100)
        .unwrap();
    for p in b.points {
        assert_eq!(p.x % 40., 0.);
        assert_eq!(p.y % 40., 0.);
    }
    let big = grid
        .sample(Bounds::from_xywh(-1e6, -1e6, 2e6, 2e6).unwrap(), 200)
        .unwrap();
    assert!(big.step > 40. && big.points.len() <= 200 && !big.points.is_empty());
    assert_eq!(
        grid.sample(Bounds::from_xywh(0., 0., 10., 10.).unwrap(), 0),
        Err(GridError::InvalidBudget)
    );
    assert!(Grid::new(0.).is_err());
}
#[test]
fn optical_focus_has_sharp_slab_symmetric_falloff_and_cap() {
    let f = Focus::new(true, 760., 35., 145., 4.).unwrap();
    approx(f.blur_at_depth(760.).unwrap(), 0.);
    approx(f.blur_at_depth(795.).unwrap(), 0.);
    approx(f.blur_at_depth(760. + 35. + 72.5).unwrap(), 2.);
    approx(f.blur_at_depth(760. - 35. - 72.5).unwrap(), 2.);
    approx(f.blur_at_depth(940.).unwrap(), 4.);
    assert_eq!(f.blur_at_depth(0.), None);
    let off = Focus::new(false, 760., 35., 145., 4.).unwrap();
    approx(off.blur_at_depth(10000.).unwrap(), 0.);
    assert!(Focus::new(true, 760., 35., 0., 4.).is_none());
}
#[test]
fn focusing_on_point_uses_camera_depth_not_world_z() {
    let c = cam(Projection::Perspective).with_orientation(Orientation::new(0.7, 0.2, 0.).unwrap());
    let p = Point3::new(45., -80., 0.);
    let f = Focus::new(true, 760., 30., 145., 4.)
        .unwrap()
        .at_point(c, p)
        .unwrap();
    approx(f.depth(), c.project(viewport(), p).unwrap().depth);
    approx(f.blur_at_depth(c.depth(p).unwrap()).unwrap(), 0.);
    assert!(f.at_point(c, Point3::new(0., 0., 3000.)).is_none());
}
