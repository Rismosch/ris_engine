use std::cell::RefCell;
use std::f32::consts::FRAC_PI_2;
use std::rc::Rc;

use ris_math::affine;
use ris_math::color::MIN_NORM;
use ris_math::geometry::Distance;
use ris_math::geometry::Face;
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
    let ray = Ray::new(Vec3(1.0, 2.0, 3.0), Vec3(4.0, 5.0, 6.0));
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
    let f = Plane::from_normal(Vec3::ONE, Vec3::ONE.normalize());

    assert_vec3_feq!(f.n, Vec3::ONE.normalize());
    assert_feq!(f.d, -f32::sqrt(3.0));
}

#[test]
fn should_construct_plane_from_uv() {
    let u = Vec3(-f32::sqrt(0.5), -f32::sqrt(0.5), f32::sqrt(2.0));
    let v = Vec3(1.0, -1.0, 0.0);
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
    let a = Line::new(Vec3(1.0, 0.0, 0.0), Vec3(1.0, 1.0, 0.0));
    let b = Line::new(Vec3(0.0, 1.0, 0.0), Vec3(0.0, 1.0, 1.0));
    let c = Line::new(Vec3(0.0, 0.0, 1.0), Vec3(1.0, 0.0, 1.0));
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
    let l = Line::new(Vec3::ZERO, Vec3::ONE);
    let fx = Plane::new(Vec3::RIGHT, -2.0);
    let fy = Plane::new(Vec3::FORWARD, -2.0);
    let fz = Plane::new(Vec3::UP, -2.0);

    let intersection = fx.intersect_line(l).unwrap();
    assert_vec3_feq!(intersection, Vec3::new(2.0));
    let intersection = fy.intersect_line(l).unwrap();
    assert_vec3_feq!(intersection, Vec3::new(2.0));
    let intersection = fz.intersect_line(l).unwrap();
    assert_vec3_feq!(intersection, Vec3::new(2.0));
}

#[test]
fn should_not_intersect_parallel_plane_line() {
    let seed = Seed::new();
    println!("seed: {:?}", seed);
    let mut rng = Rng::new(seed);

    let mut p;
    let mut u;
    let mut v;
    loop {
        p = rng.next_pos_3();
        u = rng.next_dir_3();
        v = rng.next_dir_3();

        if u.dot(v).abs() < 0.999 {
            break;
        } else {
            continue;
        }
    }

    let f = Plane::from_uv(p, u, v);
    let l = Line::new(p + u + f.n, p + v + f.n);

    let intersection = f.intersect_line(l);
    assert!(intersection.is_none());
}

#[test]
fn should_not_intersect_parallel_plane_ray() {
    let seed = Seed::new();
    println!("seed: {:?}", seed);
    let mut rng = Rng::new(seed);

    let mut p;
    let mut u;
    let mut v;
    loop {
        p = rng.next_pos_3();
        u = rng.next_dir_3();
        v = rng.next_dir_3();

        if u.dot(v).abs() < 0.999 {
            break;
        } else {
            continue;
        }
    }

    let f = Plane::from_uv(p, u, v);
    let r = Line::new(p + u + f.n, p + v + f.n).into();

    let intersection = f.intersect_ray(r);
    assert!(intersection.is_none());
}

#[test]
fn should_not_intersect_plane_ray_in_wrong_direction() {
    let r1 = Ray::new(Vec3::ZERO, Vec3::DOWN);
    let r2 = Ray::new(Vec3::ONE, Vec3::UP);
    let f = Plane::from_normal(0.5.into(), Vec3::ONE);

    let intersection = f.intersect_ray(r1);
    assert!(intersection.is_none());
    let intersection = f.intersect_ray(r2);
    assert!(intersection.is_none());
}

#[test]
fn should_intersect_plane_ray_front() {
    let r = Ray::new(Vec3::ONE, -Vec3::ONE);
    let f = Plane::from_normal(0.5.into(), Vec3::ONE);

    let (p, intersects) = f.intersect_ray(r).unwrap();
    assert_vec3_feq!(p, Vec3::new(0.5));
    assert_eq!(intersects, Face::Front);
}

#[test]
fn should_intersect_plane_ray_back() {
    let r = Ray::new(Vec3::ZERO, Vec3::ONE);
    let f = Plane::from_normal(0.5.into(), Vec3::ONE);

    let (p, intersects) = f.intersect_ray(r).unwrap();
    assert_vec3_feq!(p, Vec3::new(0.5));
    assert_eq!(intersects, Face::Back);
}

#[test]
fn should_intersect_three_planes() {
    let x = Plane::new(Vec3::RIGHT, -1.0);
    let y = Plane::new(Vec3::FORWARD, -2.0);
    let z = Plane::new(Vec3::UP, -3.0);

    let intersection = Plane::intersect_three_planes(x, y, z).unwrap();
    assert_vec3_feq!(intersection, Vec3(1.0, 2.0, 3.0));
}

#[test]
fn should_not_intersect_three_parallel_planes_1() {
    let f1 = Plane::new(Vec3::ONE, f32::sqrt(3.0) * -1.0);
    let f2 = Plane::new(Vec3::ONE, f32::sqrt(3.0) * -2.0);
    let f3 = Plane::new(Vec3::ONE, f32::sqrt(3.0) * -3.0);

    let intersection = Plane::intersect_three_planes(f1, f2, f3);
    assert!(intersection.is_none());
}

#[test]
fn should_not_intersect_three_parallel_planes_2() {
    let f1 = Plane::new(Vec3::ONE, f32::sqrt(3.0) * -1.0);
    let f2 = Plane::new(Vec3::ONE, f32::sqrt(3.0) * -2.0);
    let f3 = Plane::new(Vec3::RIGHT, 0.0);

    let intersection = Plane::intersect_three_planes(f1, f2, f3);
    assert!(intersection.is_none());
}

#[test]
fn should_intersect_two_planes() {
    let x = Plane::new(Vec3::RIGHT, -1.0);
    let y = Plane::new(Vec3::FORWARD, -1.0);

    let intersection = Plane::intersect_two_planes(x, y).unwrap();
    let Line { p, q } = intersection;
    assert_feq!(p.x(), 1.0);
    assert_feq!(p.y(), 1.0);
    assert_feq!(q.x(), 1.0);
    assert_feq!(q.y(), 1.0);

    let Ray { o: _, d } = intersection.into();
    assert_vec3_feq!(d.normalize(), Vec3::UP);
}

#[test]
fn should_not_intersect_two_parallel_planes() {
    let f1 = Plane::new(Vec3::ONE, f32::sqrt(3.0) * -1.0);
    let f2 = Plane::new(Vec3::ONE, f32::sqrt(3.0) * -2.0);

    let intersection = Plane::intersect_two_planes(f1, f2);
    assert!(intersection.is_none());
}
