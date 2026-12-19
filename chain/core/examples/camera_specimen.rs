//! Development fixture: project named specimen points through the actual
//! camera and compute focus blur. Arguments are supplied by the Python recipe
//! from the JSON preset; input is tab-separated name, x, y, z.
use lattice_chain_core::{
    camera::{Camera, Clip, Projection},
    focus::Focus,
    spatial::{Orientation, Point3},
    viewport::Viewport,
};
use std::io::{self, BufRead};

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    assert_eq!(args.len(), 22, "see generate-fixture.py");
    let n = |i: usize| args[i].parse::<f64>().expect("numeric parameter");
    let projection = match args[0].as_str() {
        "orthographic" => Projection::Orthographic,
        "perspective" => Projection::Perspective,
        _ => panic!("invalid projection"),
    };
    let viewport = Viewport::new(n(1), n(2), n(3)).expect("valid viewport");
    let clip = Clip::new(n(9), n(10)).expect("valid clip");
    let camera = Camera::new(
        Point3::new(n(4), n(5), n(6)),
        Orientation::new(n(11).to_radians(), n(12).to_radians(), n(13).to_radians())
            .expect("valid orientation"),
        projection,
        n(7),
        n(8),
        clip,
    )
    .expect("valid camera");
    let enabled = args[14].parse::<bool>().expect("focus enabled");
    let focus = Focus::new(enabled, camera.distance(), n(18), n(19), n(20))
        .expect("valid focus")
        .at_point(camera, Point3::new(n(15), n(16), n(17)))
        .expect("visible focus point");
    let plane_z = n(21);
    assert!(plane_z.is_finite());
    for line in io::stdin().lock().lines() {
        let line = line.expect("read input");
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 4);
        let p = Point3::new(
            fields[1].parse().expect("x"),
            fields[2].parse().expect("y"),
            fields[3].parse().expect("z"),
        );
        let q = camera
            .project(viewport, p)
            .expect("specimen must be within clip depth");
        let picked = camera
            .screen_to_plane(viewport, q.screen, plane_z)
            .expect("specimen ray intersects plane");
        let blur = focus.blur_at_depth(q.depth).expect("valid depth");
        println!(
            "{}\t{:.9}\t{:.9}\t{:.9}\t{:.9}\t{:.6}\t{:.9}\t{:.9}",
            fields[0], q.screen.x, q.screen.y, q.depth, q.scale, blur, picked.x, picked.y
        );
    }
}
