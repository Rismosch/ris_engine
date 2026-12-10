use std::f32::consts::FRAC_PI_2;
use std::cell::RefCell;
use std::rc::Rc;

use ris_math::affine;
use ris_math::color::MIN_NORM;
use ris_math::geometry::Distance;
use ris_math::geometry::Intersects;
use ris_math::geometry::Line;
use ris_math::geometry::Plane;
use ris_math::geometry::Ray;
use ris_math::matrix::Mat4;
use ris_math::quaternion::Quat;
use ris_math::vector::Vec3;
use ris_rng::rng::Rng;
use ris_rng::rng::Seed;
use ris_util::assert_feq;
use ris_util::assert_nfeq;
use ris_util::assert_vec3_feq;
use ris_util::testing;
use ris_util::testing::miri_choose;

#[test]
fn should_convert_between_ray_to_line() {
    let ray = Ray::new(Vec3(1.0, 2.0, 3.0), Vec3(4.0,5.0,6.0));
    let line: Line = ray.into();

    assert_vec3_feq!(line.p, Vec3(1.0, 2.0, 3.0));
    assert_vec3_feq!(line.q, Vec3(5.0, 7.0, 9.0));
}

#[test]
fn should_convert_between_line_to_ray() {
    let line = Line::new(Vec3(1.0, 2.0, 3.0), Vec3(4.0, 5.0, 6.0));
    let ray: Ray = line.into();

    assert_vec3_feq!(ray.o, Vec3(1.0, 2.0, 3.0));
    assert_vec3_feq!(ray.d, Vec3::ONE.normalize());
}

#[test]
fn should_construct_plane_from_point() {
    let f = Plane::from_point(Vec3::ONE.normalize(), Vec3::ONE);

    assert_vec3_feq!(f.n, Vec3::ONE.normalize());
    assert_feq!(f.d, -f32::sqrt(3.0));
}

#[test]
fn should_construct_plane_from_uv() {
    let u = Vec3(-f32::sqrt(0.5), -f32::sqrt(0.5), f32::sqrt(2.0));
    let v = Vec3(1.0,-1.0,0.0);
    let f = Plane::from_uv(Vec3::ONE, u, v);

    assert_vec3_feq!(f.n, Vec3::ONE.normalize());
    assert_feq!(f.d, -f32::sqrt(3.0));
}

#[test]
fn should_normalize_plane() {
    let f = Plane::new(Vec3(1.0, 2.0, 3.0), 4.0);
    
    assert_nfeq!(f.n.length(), 1.0);
    let f_ = f.normalize();
    assert_feq!(f_.n.length(), 1.0);
}

#[test]
fn should_compute_distance_between_line_and_point() {
    let x = Line::new(Vec3::ZERO, Vec3::RIGHT);
    let y = Line::new(Vec3::ZERO, Vec3::FORWARD);
    let z = Line::new(Vec3::ZERO, Vec3::UP);
    assert_feq!(x.distance(Vec3(1.0, 2.0, 0.0)), 2.0);
    assert_feq!(y.distance(Vec3(0.0, 2.0, 3.0)), 3.0);
    assert_feq!(z.distance(Vec3(1.0, 0.0, 3.0)), 1.0);
}

#[test]
fn should_compute_distance_between_line_and_line() {
    let a = Line::new(Vec3(1.0,0.0,0.0), Vec3(1.0,1.0,0.0));
    let b = Line::new(Vec3(0.0,1.0,0.0), Vec3(0.0,1.0,1.0));
    let c = Line::new(Vec3(0.0,0.0,1.0), Vec3(1.0,0.0,1.0));
    let d = Line::new(Vec3::ZERO, Vec3::ONE);

    assert_feq!(a.distance(b), 1.0);
    assert_feq!(a.distance(c), 1.0);
    assert_feq!(a.distance(d), f32::sqrt(3.0) / 2.0);
    assert_feq!(b.distance(a), 1.0);
    assert_feq!(b.distance(c), 1.0);
    assert_feq!(b.distance(d), f32::sqrt(3.0) / 2.0);
    assert_feq!(c.distance(a), 1.0);
    assert_feq!(c.distance(b), 1.0);
    assert_feq!(c.distance(d), f32::sqrt(3.0) / 2.0);
    assert_feq!(d.distance(a), f32::sqrt(3.0) / 2.0);
    assert_feq!(d.distance(b), f32::sqrt(3.0) / 2.0);
    assert_feq!(d.distance(c), f32::sqrt(3.0) / 2.0);
}

#[test]
fn should_compute_distance_between_parallel_lines() {
    let seed = Seed::new();
    println!("seed: {:?}", seed);
    let mut rng = Rng::new(seed);

    let expected = rng.next_f32();

    let p = rng.next_pos_3();
    let v = rng.next_dir_3();

    let n;
    loop {
        let t = rng.next_dir_3();
        if t.dot(p).abs() < MIN_NORM {
            continue;
        }

        n = v.cross(t).normalize() * expected;
        break;
    }

    let a = Line::from(Ray::new(p, v));
    let b = Line::from(Ray::new(p + n, v));

    assert_feq!(a.distance(b), expected);
    assert_feq!(b.distance(a), expected);
}

#[test]
fn should_compute_distance_between_plane_and_point() {
    let p = Vec3(1.0, 2.0, 3.0);
    let x = Plane::new(Vec3::RIGHT, 4.0);
    let y = Plane::new(Vec3::FORWARD, 5.0);
    let z = Plane::new(Vec3::UP, 6.0);
    
    assert_feq!(x.distance(p), 5.0);
    assert_feq!(y.distance(p), 7.0);
    assert_feq!(z.distance(p), 9.0);
}

#[test]
fn should_intersect_plane_line() {
    panic!();
}

#[test]
fn should_intersect_plane_ray() {
    panic!();
}

#[test]
fn should_intersect_three_plane() {
    panic!();
}

#[test]
fn should_intersect_two_plane() {
    panic!();
}

#[test]
fn should_project_point_onto_line() {
    panic!();
}

#[test]
fn should_project_point_onto_plane() {
    panic!();
}

#[test]
fn should_project_line_onto_plane() {
    panic!();
}
