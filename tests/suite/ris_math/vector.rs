use ris_math::vector::Vec2;
use ris_math::vector::Vec3;
use ris_math::vector::Vec4;
use ris_util::assert_vec2_feq;
use ris_util::assert_vec3_feq;
use ris_util::assert_vec4_feq;

#[test]
fn should_project_and_reject_2d() {
    let a = Vec2::new(1.0).normalize();
    let b = Vec2(1.0, 0.0);

    let proj = a.project(b);
    let rej = a.reject(b);

    assert_vec2_feq!(proj, Vec2(f32::sqrt(1.0 / 2.0), 0.0));
    assert_vec2_feq!(rej, Vec2(0.0, f32::sqrt(1.0 / 2.0)));
}

#[test]
fn should_project_and_reject_3d() {
    let a = Vec3::ONE.normalize();
    let b = Vec3::RIGHT;

    let proj = a.project(b);
    let rej = a.reject(b);

    assert_vec3_feq!(proj, Vec3(f32::sqrt(1.0 / 3.0), 0.0, 0.0));
    assert_vec3_feq!(rej, Vec3(0.0, f32::sqrt(1.0 / 3.0), f32::sqrt(1.0 / 3.0)));
}

#[test]
fn should_project_and_reject_4d() {
    let a = Vec4::new(1.0).normalize();
    let b = Vec4(1.0, 0.0, 0.0, 0.0);

    let proj = a.project(b);
    let rej = a.reject(b);

    assert_vec4_feq!(proj, Vec4(f32::sqrt(1.0 / 4.0), 0.0, 0.0, 0.0));
    assert_vec4_feq!(
        rej,
        Vec4(
            0.0,
            f32::sqrt(1.0 / 4.0),
            f32::sqrt(1.0 / 4.0),
            f32::sqrt(1.0 / 4.0),
        )
    );
}
