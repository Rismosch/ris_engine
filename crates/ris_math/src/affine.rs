use crate::geometry::Plane;
use crate::matrix::Mat3;
use crate::matrix::Mat4;
use crate::quaternion::Quat;
use crate::vector::Vec3;

//==============================================================================
// translation
//==============================================================================

/// returns a matrix, which represents a translation by a vector t in 4D
/// homogeneous coordinate space
#[inline]
pub fn translation(t: Vec3) -> Mat4 {
    let Vec3(x, y, z) = t;

    let mut m = Mat4::new(1.0);
    m.3.0 = x;
    m.3.1 = y;
    m.3.2 = z;

    m
}

/// assumes a pure translation matrix to extract a translation vector
#[inline]
pub fn get_translation(m: Mat4) -> Vec3 {
    let x = m.3.0;
    let y = m.3.1;
    let z = m.3.2;

    Vec3(x, y, z)
}

//==============================================================================
// rotation
//==============================================================================

/// returns a matrix, which represents a rotation by a quaternion r, which is
/// assumed to have unit length
#[inline]
pub fn rotation(r: Quat) -> Mat3 {
    let Quat(x, y, z, w) = r;

    let x2 = x + x;
    let y2 = y + y;
    let z2 = z + z;
    let xx = x * x2;
    let xy = x * y2;
    let xz = x * z2;
    let yy = y * y2;
    let yz = y * z2;
    let zz = z * z2;
    let wx = w * x2;
    let wy = w * y2;
    let wz = w * z2;

    let mut m = Mat3::new(1.0);

    m.0.0 = 1. - (yy + zz);
    m.1.0 = xy - wz;
    m.2.0 = xz + wy;

    m.0.1 = xy + wz;
    m.1.1 = 1. - (xx + zz);
    m.2.1 = yz - wx;

    m.0.2 = xz - wy;
    m.1.2 = yz + wx;
    m.2.2 = 1. - (xx + yy);

    m
}

/// assumes a pure rotation matrix to extract a rotation quaternion
#[inline]
pub fn get_rotation(m: Mat3) -> Quat {
    let tr = m.0.0 + m.1.1 + m.2.2;
    if tr > 0.0 {
        let s = f32::sqrt(tr + 1.0);
        let w = s / 2.0;
        let s = 0.5 / s;
        let x = (m.1.2 - m.2.1) * s;
        let y = (m.2.0 - m.0.2) * s;
        let z = (m.0.1 - m.1.0) * s;
        Quat(x, y, z, w)
    } else {
        let nxt = [1, 2, 0];

        let mut i = 0;
        if m.1.1 > m.0.0 {
            i = 1;
        }
        if m.2.2 > m[i][i] {
            i = 2;
        }
        let j = nxt[i];
        let k = nxt[j];

        let mut s = f32::sqrt(m[i][i] - m[j][j] - m[k][k] + 1.0);

        let mut q = Quat::default();
        q[i] = s * 0.5;

        if s != 0.0 {
            s = 0.5 / s;
        }

        q.3 = (m[j][k] - m[k][j]) * s;
        q[j] = (m[j][i] + m[i][j]) * s;
        q[k] = (m[k][i] + m[i][k]) * s;

        q
    }
}

/// returns a matrix, which represents an orientation, given by the vectors up
/// and down, which are assumed to have unit length
#[inline]
pub fn look_at(direction: Vec3, up: Vec3) -> Mat3 {
    let m2 = up;
    let right = direction.cross(m2);
    let m0 = right / f32::sqrt(f32::max(0.000_01, right.length_squared()));
    let m1 = m2.cross(m0);

    Mat3(m0, m1, m2)
}

//==============================================================================
// scale
//==============================================================================

/// returns a matrix, which represents an scale, given by the vector s
#[inline]
pub fn scale(s: Vec3) -> Mat3 {
    let Vec3(x, y, z) = s;

    let mut m = Mat3::new(1.0);
    m.0.0 = x;
    m.1.1 = y;
    m.2.2 = z;

    m
}

/// assumes a pure scale matrix to extract a scale vector
#[inline]
pub fn get_scale(m: Mat3) -> Vec3 {
    let x = m.0.0;
    let y = m.1.1;
    let z = m.2.2;

    Vec3(x, y, z)
}

/// returns a scale matrix, which represents a scale by a factor s along the
/// vector a, which is assumed to have unit length
#[inline]
pub fn scale_along(s: f32, a: Vec3) -> Mat3 {
    let Vec3(ax, ay, az) = a;

    let s = s - 1.0;
    let x = ax * s;
    let y = ay * s;
    let z = az * s;
    let axay = x * ay;
    let axaz = x * az;
    let ayaz = y * az;

    let mut m = Mat3::new(1.0);
    m.0.0 = x * ax + 1.0;
    m.0.1 = axay;
    m.0.2 = axaz;
    m.1.0 = axay;
    m.1.1 = y * ay + 1.0;
    m.1.2 = ayaz;
    m.2.0 = axaz;
    m.2.1 = ayaz;
    m.2.2 = z * az + 1.0;

    m
}

//==============================================================================
// reflection
//==============================================================================

/// returns a reflection matrix, which represents a reflection through the plane
/// perpendicular to vector a, which is assumed to have unit length
#[inline]
pub fn reflection_vector(a: Vec3) -> Mat3 {
    let Vec3(ax, ay, az) = a;

    let x = ax * -2.0;
    let y = ay * -2.0;
    let z = az * -2.0;
    let axay = x * ay;
    let axaz = x * az;
    let ayaz = y * az;

    let mut m = Mat3::new(1.0);
    m.0.0 = x * ax + 1.0;
    m.0.1 = axay;
    m.0.2 = axaz;
    m.1.0 = axay;
    m.1.1 = y * ay + 1.0;
    m.1.2 = ayaz;
    m.2.0 = axaz;
    m.2.1 = ayaz;
    m.2.2 = z * az + 1.0;

    m
}

/// returns an involution matrix, which represents an involution through the
/// vector a, which is assumed to have unit length
#[inline]
pub fn involution(a: Vec3) -> Mat3 {
    let Vec3(ax, ay, az) = a;

    let x = ax * 2.0;
    let y = ay * 2.0;
    let z = az * 2.0;
    let axay = x * ay;
    let axaz = x * az;
    let ayaz = y * az;

    let mut m = Mat3::new(1.0);
    m.0.0 = x * ax - 1.0;
    m.0.1 = axay;
    m.0.2 = axaz;
    m.1.0 = axay;
    m.1.1 = y * ay - 1.0;
    m.1.2 = ayaz;
    m.2.0 = axaz;
    m.2.1 = ayaz;
    m.2.2 = z * az - 1.0;

    m
}

/// returns a reflection matrix, which represents a reflection through the plane
/// f, which is assumed to have unit length
#[inline]
pub fn reflection_plane(f: Plane) -> Mat4 {
    let Plane {
        n: Vec3(fx, fy, fz),
        d: fw,
    } = f.normalize();

    let x = fx * -2.0;
    let y = fy * -2.0;
    let z = fz * -2.0;
    let nxny = x * fy;
    let nxnz = x * fz;
    let nynz = y * fz;

    let mut m = Mat4::new(1.0);
    m.0.0 = x * fx + 1.0;
    m.0.1 = nxny;
    m.0.2 = nxnz;
    m.1.0 = nxny;
    m.1.1 = y * fy + 1.0;
    m.1.2 = nynz;
    m.2.0 = nxnz;
    m.2.1 = nynz;
    m.2.2 = z * fz + 1.0;
    m.3.0 = x * fw;
    m.3.1 = y * fw;
    m.3.2 = z * fw;

    m
}

//==============================================================================
// skew
//==============================================================================

/// returns a matrix, which represents a skew by angle t along direction a
/// based on the projected length along the direction b. a and b are
/// assumed to have unit length
#[inline]
pub fn skew(t: f32, a: Vec3, b: Vec3) -> Mat3 {
    let Vec3(ax, ay, az) = a;
    let Vec3(bx, by, bz) = b;

    let t = f32::tan(t);
    let x = ax * t;
    let y = ay * t;
    let z = az * t;

    let mut m = Mat3::new(1.0);
    m.0.0 = x * bx + 1.0;
    m.0.1 = y * bx;
    m.0.2 = z * bx;
    m.1.0 = x * by;
    m.1.1 = y * by + 1.0;
    m.1.2 = z * by;
    m.2.0 = x * bz;
    m.2.1 = y * bz;
    m.2.2 = z * bz + 1.0;

    m
}

//==============================================================================
// TRS
//==============================================================================

/// returns a translation-rotation-scale matrix
#[inline]
pub fn trs(t: Vec3, r: Quat, s: Vec3) -> Mat4 {
    let t = translation(t);
    let r = Mat4::from(rotation(r));
    let s = Mat4::from(scale(s));

    t * r * s
}

pub struct DecomposedTrs {
    pub translation: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
    pub skew: Vec3,
}

/// decomposes a trs matrix
#[inline]
pub fn decompose_trs(m: Mat4) -> DecomposedTrs {
    let m = m.into();

    // compute translation
    let translation = get_translation(m);

    // for the next steps we only care about the top left 3x3 matrix
    let mut m = Mat3::from(m);

    // compute scale x and normalize 1st column
    let sx = m.0.length();
    m.0 = m.0.normalize();

    // compute shear xy and make 2nd column orthogonal to 1st
    let mut sxy = m.0.dot(m.1);
    m.1 -= sxy * m.0;

    // compute scale y and normalize 2nd column
    let sy = m.1.length();
    m.1 = m.1.normalize();
    sxy /= sy;

    // compute shear xz and yz, and make 3rd column orthogonal to the 1st and 2nd
    let mut sxz = m.0.dot(m.2);
    m.2 -= sxz * m.0;
    let mut syz = m.1.dot(m.2);
    m.2 -= syz * m.1;

    // compute scale z and normalize 3rd column
    let sz = m.2.length();
    m.2 = m.2.normalize();
    sxz /= sz;
    syz /= sz;

    // construct scale
    let skew = Vec3(syz, sxz, sxy);
    let mut scale = Vec3(sx, sy, sz);

    // at this point m is a pure rotation matrix
    // check for coordinate system flip. if the
    // determinant is -1, then negate the matrix
    // and the scaling factors
    let d = m.0.dot(m.1.cross(m.2));
    if d < 0.0 {
        scale *= -1.0;
        m.0 *= -1.0;
        m.1 *= -1.0;
        m.2 *= -1.0;
    }

    // compute rotation
    let rotation = get_rotation(m);

    // return
    DecomposedTrs {
        translation,
        rotation,
        scale,
        skew,
    }
}

//==============================================================================
// transformation
//==============================================================================

/// transforms a point p by matrix m
#[inline]
pub fn transform_pos(p: Vec3, m: Mat4) -> Vec3 {
    let q = m * p.point();
    Vec3::from(q) / q.w()
}

/// transforms a direction d by matrix m
#[inline]
pub fn transform_dir(d: Vec3, m: Mat4) -> Vec3 {
    (m * d.direction()).into()
}

/// transforms a surface normal n by matrix m
#[inline]
pub fn transform_normal(n: Vec3, m: Mat4) -> Vec3 {
    let h: Mat3 = m.inverse().transpose().into();

    h * n
}

/// transforms a plane f by matrix m
#[inline]
pub fn transform_plane(f: Plane, m: Mat4) -> Plane {
    let Plane {
        n: Vec3(fx, fy, fz),
        d: fw,
    } = f;
    let h = m.inverse().transpose();

    let x = fx * h.0.0 + fy * h.1.0 + fz * h.2.0;
    let y = fx * h.0.1 + fy * h.1.1 + fz * h.2.1;
    let z = fx * h.0.2 + fy * h.1.2 + fz * h.2.2;
    let w = fx * h.0.3 + fy * h.1.3 + fz * h.2.3 + fw;

    Plane {
        n: Vec3(x, y, z),
        d: w,
    }
}
