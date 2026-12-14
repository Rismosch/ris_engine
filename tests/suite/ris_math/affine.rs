use core::f32::consts::FRAC_PI_4;
use std::cell::RefCell;
use std::rc::Rc;

use ris_math::affine;
use ris_math::geometry::Plane;
use ris_math::quaternion::Quat;
use ris_math::vector::Vec3;
use ris_math::vector::Vec4;
use ris_rng::rng::Rng;
use ris_rng::rng::Seed;
use ris_util::assert_feq;
use ris_util::assert_quat_feq;
use ris_util::assert_vec3_feq;
use ris_util::testing;
use ris_util::testing::miri_choose;

#[test]
fn should_convert_translation() {
    let seed = Seed::new();
    println!("seed: {:?}", seed);
    let rng = Rc::new(RefCell::new(Rng::new(seed)));

    testing::repeat(miri_choose(1_000_000, 100), move |_| {
        let mut rng = rng.borrow_mut();

        let t = rng.next_pos_3();

        let m = affine::translation(t);
        let t_ = affine::get_translation(m);

        assert_vec3_feq!(t, t_);
    });
}

#[test]
fn should_convert_rotation() {
    let seed = Seed::new();
    println!("seed: {:?}", seed);
    let rng = Rc::new(RefCell::new(Rng::new(seed)));

    testing::repeat(miri_choose(1_000_000, 100), move |_| {
        let mut rng = rng.borrow_mut();

        let r = rng.next_rot();

        let m = affine::rotation(r);
        let r_ = affine::get_rotation(m);

        assert_quat_feq!(r, r_);
    });
}

#[test]
fn should_convert_scale() {
    let seed = Seed::new();
    println!("seed: {:?}", seed);
    let rng = Rc::new(RefCell::new(Rng::new(seed)));

    testing::repeat(miri_choose(1_000_000, 100), move |_| {
        let mut rng = rng.borrow_mut();

        let s = rng.next_pos_3();

        let m = affine::scale(s);
        let s_ = affine::get_scale(m);

        assert_vec3_feq!(s, s_);
    });
}

#[test]
fn should_scale_along() {
    let p = Vec3(1.0, 2.0, 3.0);

    let sx = affine::scale_along(2.0, Vec3::RIGHT);
    let sy = affine::scale_along(2.0, Vec3::FORWARD);
    let sz = affine::scale_along(2.0, Vec3::UP);
    let sp = affine::scale_along(-2.0, p.normalize());

    let p_ = sx * p;
    assert_vec3_feq!(p_, Vec3(2.0, 2.0, 3.0));
    let p_ = sy * p;
    assert_vec3_feq!(p_, Vec3(1.0, 4.0, 3.0));
    let p_ = sz * p;
    assert_vec3_feq!(p_, Vec3(1.0, 2.0, 6.0));
    let p_ = sp * p;
    assert_vec3_feq!(p_, Vec3(-2.0, -4.0, -6.0));
}

#[test]
fn should_reflect_vector() {
    let p = Vec3(1.0, 2.0, 3.0);

    let rx = affine::reflection_vector(Vec3::RIGHT);
    let ry = affine::reflection_vector(Vec3::FORWARD);
    let rz = affine::reflection_vector(Vec3::UP);
    let rp = affine::reflection_vector(p.normalize());

    let p_ = rx * p;
    assert_vec3_feq!(p_, Vec3(-1.0, 2.0, 3.0));
    let p_ = ry * p;
    assert_vec3_feq!(p_, Vec3(1.0, -2.0, 3.0));
    let p_ = rz * p;
    assert_vec3_feq!(p_, Vec3(1.0, 2.0, -3.0));
    let p_ = rp * p;
    assert_vec3_feq!(p_, Vec3(-1.0, -2.0, -3.0));
}

#[test]
fn should_reflect_plane() {
    let p = Vec3::ZERO;

    let f = affine::reflection_plane(Plane::new(Vec3::ONE.normalize(), f32::sqrt(3.0) * -0.5));
    let x = affine::reflection_plane(Plane::new(Vec3::RIGHT, -1.0));
    let y = affine::reflection_plane(Plane::new(Vec3::FORWARD, -2.0));
    let z = affine::reflection_plane(Plane::new(Vec3::UP, -3.0));

    let q = affine::transform_pos(p, f);
    assert_vec3_feq!(q, Vec3::ONE);
    let q = affine::transform_pos(p, x);
    assert_vec3_feq!(q, Vec3(2.0, 0.0, 0.0));
    let q = affine::transform_pos(p, y);
    assert_vec3_feq!(q, Vec3(0.0, 4.0, 0.0));
    let q = affine::transform_pos(p, z);
    assert_vec3_feq!(q, Vec3(0.0, 0.0, 6.0));
}

#[test]
fn should_involute() {
    let p = Vec3(1.0, 2.0, 3.0);

    let ix = affine::involution(Vec3::RIGHT);
    let iy = affine::involution(Vec3::FORWARD);
    let iz = affine::involution(Vec3::UP);
    let ip = affine::involution(p.normalize());

    let p_ = ix * p;
    assert_vec3_feq!(p_, Vec3(1.0, -2.0, -3.0));
    let p_ = iy * p;
    assert_vec3_feq!(p_, Vec3(-1.0, 2.0, -3.0));
    let p_ = iz * p;
    assert_vec3_feq!(p_, Vec3(-1.0, -2.0, 3.0));
    let p_ = ip * p;
    assert_vec3_feq!(p_, p);
}

#[test]
fn should_skew() {
    let p = Vec3(1.0, 2.0, 3.0);

    let sx = affine::skew(FRAC_PI_4, Vec3::RIGHT, Vec3::UP);
    let sy = affine::skew(FRAC_PI_4, Vec3::FORWARD, Vec3::UP);
    let sz = affine::skew(FRAC_PI_4, Vec3::UP, Vec3::BACKWARD);

    let p_ = sx * p;
    assert_vec3_feq!(p_, Vec3(4.0, 2.0, 3.0));
    let p_ = sy * p;
    assert_vec3_feq!(p_, Vec3(1.0, 5.0, 3.0));
    let p_ = sz * p;
    assert_vec3_feq!(p_, Vec3(1.0, 2.0, 1.0));
}

#[test]
fn should_convert_trs() {
    let seed = Seed::new();
    //let seed = Seed(189219585137655393239067829489766350996);
    println!("seed: {:?}", seed);
    let rng = Rc::new(RefCell::new(Rng::new(seed)));

    testing::repeat(miri_choose(500_000, 50), move |_| {
        let mut rng = rng.borrow_mut();

        let t = rng.next_pos_3();
        let r = rng.next_rot();
        let s = rng.next_pos_3();

        let m = affine::trs(t, r, s);
        let affine::DecomposedTrs {
            translation: t_,
            rotation: r_,
            scale: s_,
            skew: _,
        } = affine::decompose_trs(m);
        let m_ = affine::trs(t_, r_, s_);

        // a negative scale might flip the coordinate system, because of
        // that we might get different trs values out of decomposition
        // that we got in. this is fine however, as different
        // transformation may lead to the same results. thus this test
        // only tests if the decomposed trs produces the same
        // transformation, not if it has the same values
        for _ in 0..2 {
            let p = rng.next_pos_3();
            let p = Vec4(p.0, p.1, p.2, 0.0);

            let q = m * p;
            let q_ = m_ * p;

            let q = Vec3(q.0, q.1, q.2);
            let q_ = Vec3(q_.0, q_.1, q_.2);

            // any scale coordinate being 0 leads to a division by 0
            // internally. this is a special edgecase which was not
            // handled for simplicity reasons
            let has_zero_scale = s.equal(Vec3::new(0.0)).any();
            if has_zero_scale {
                assert!(q_.is_nan().all());
            } else {
                assert_vec3_feq!(q, q_,);
            }
        }
    });
}

#[test]
fn should_transform_point() {
    let seed = Seed::new();
    println!("seed: {:?}", seed);
    let rng = Rc::new(RefCell::new(Rng::new(seed)));

    testing::repeat(miri_choose(500_000, 50), move |_| {
        let mut rng = rng.borrow_mut();
        let p = rng.next_pos_3();

        let translation = rng.next_pos_3();
        let rotation = rng.next_rot();
        let scale = rng.next_pos_3();
        let t = affine::translation(translation);
        let r = affine::rotation(rotation);
        let s = affine::scale(scale);

        let p_ = affine::transform_pos(p, t);
        assert_vec3_feq!(p_, p + translation);
        let p_ = affine::transform_pos(p, r.into());
        assert_vec3_feq!(p_, rotation.rotate(p));
        let p_ = affine::transform_pos(p, s.into());
        assert_vec3_feq!(p_, scale * p);
    });
}

#[test]
fn should_transform_direction() {
    let seed = Seed::new();
    println!("seed: {:?}", seed);
    let rng = Rc::new(RefCell::new(Rng::new(seed)));

    testing::repeat(miri_choose(500_000, 50), move |_| {
        let mut rng = rng.borrow_mut();
        let d = rng.next_dir_3();

        let translation = rng.next_pos_3();
        let rotation = rng.next_rot();
        let scale = rng.next_pos_3();
        let t = affine::translation(translation);
        let r = affine::rotation(rotation);
        let s = affine::scale(scale);

        let d_ = affine::transform_dir(d, t);
        assert_vec3_feq!(d_, d);
        let d_ = affine::transform_dir(d, r.into());
        assert_vec3_feq!(d_, rotation.rotate(d));
        let d_ = affine::transform_dir(d, s.into());
        assert_vec3_feq!(d_, scale * d);
    });
}

#[test]
fn should_transform_normal() {
    let seed = Seed::new();
    //let seed = Seed(44267088145161195115585628926367380726);
    println!("seed: {:?}", seed);
    let rng = Rc::new(RefCell::new(Rng::new(seed)));

    testing::repeat(miri_choose(500_000, 50), move |_| {
        let mut rng = rng.borrow_mut();
        let n = rng.next_dir_3();

        let translation = rng.next_pos_3();
        let rotation = rng.next_rot();
        let scale = Vec3(
            rng.next_f32_between(0.1, 10.0),
            rng.next_f32_between(0.1, 10.0),
            rng.next_f32_between(0.1, 10.0),
        );
        let t = affine::translation(translation);
        let r = affine::rotation(rotation);
        let s = affine::scale(scale);

        let n_ = affine::transform_normal(n, t);
        assert_vec3_feq!(n_, n);
        let n_ = affine::transform_normal(n, r.into());
        assert_vec3_feq!(n_, rotation.rotate(n));
        let n_ = affine::transform_normal(n, s.into());
        assert_vec3_feq!(n_, s.inverse() * n);
    });
}

#[test]
fn should_transform_plane() {
    let f = Plane::new(Vec3::RIGHT, -1.0);

    let trs = affine::trs(
        Vec3::RIGHT * -f32::sqrt(8.0),
        Quat::from_angle_axis(FRAC_PI_4, Vec3::FORWARD),
        Vec3::new(2.0),
    );

    let f_ = affine::transform_plane(f, trs).normalize();
    assert_vec3_feq!(f_.n, Vec3(f32::sqrt(0.5), 0.0, -f32::sqrt(0.5)));
    assert_feq!(f_.d, 0.0);
}
