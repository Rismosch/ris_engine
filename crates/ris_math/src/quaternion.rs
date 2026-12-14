use crate::affine;
use crate::vector::Vec3;
use crate::vector::Vec4;

//==============================================================================
// definition
//==============================================================================

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Quat(pub f32, pub f32, pub f32, pub f32);

pub type AngleAxis = (f32, Vec3);

//==============================================================================
// constructors
//==============================================================================

impl Quat {
    pub const IDENTITY: Self = Self(0., 0., 0., 1.);

    #[inline]
    pub fn from_angle_axis(angle: f32, axis: Vec3) -> Self {
        (angle, axis).into()
    }

    #[inline]
    pub fn angle_axis(self) -> AngleAxis {
        self.into()
    }

    #[inline]
    pub fn look_at(direction: Vec3, up: Vec3) -> Self {
        let m = affine::look_at(direction, up);
        affine::get_rotation(m)
    }
}

impl Default for Quat {
    #[inline]
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl From<[f32; 4]> for Quat {
    #[inline]
    fn from(value: [f32; 4]) -> Self {
        Quat(value[0], value[1], value[2], value[3])
    }
}

impl From<Quat> for [f32; 4] {
    #[inline]
    fn from(value: Quat) -> Self {
        [value.0, value.1, value.2, value.3]
    }
}

impl From<Vec4> for Quat {
    #[inline]
    fn from(value: Vec4) -> Self {
        Self(value.0, value.1, value.2, value.3)
    }
}

impl From<Quat> for Vec4 {
    #[inline]
    fn from(value: Quat) -> Self {
        Self(value.0, value.1, value.2, value.3)
    }
}

impl From<AngleAxis> for Quat {
    #[inline]
    fn from(value: AngleAxis) -> Self {
        let angle = value.0;
        let axis = value.1;

        let n = axis.normalize();
        let t = angle * 0.5;
        let re = f32::cos(t);
        let im = f32::sin(t);

        Self(n.0 * im, n.1 * im, n.2 * im, re)
    }
}

impl From<Quat> for AngleAxis {
    #[inline]
    fn from(value: Quat) -> Self {
        let mut q = value;

        // if w>1 acos and sqrt will produce errors, this cant happen if quaternion is normalized
        if q.3.abs() > 1. {
            q = q.normalize();
        }

        let t = 2. * f32::acos(q.3);
        let s = f32::sqrt(1. - q.3 * q.3);

        let n = if s < 0.001 {
            Vec3(1., 0., 0.)
        } else {
            Vec3(q.0 / s, q.1 / s, q.2 / s)
        };

        (t, n)
    }
}

//==============================================================================
// Components
//==============================================================================

impl Quat {
    #[inline]
    pub fn x(self) -> f32 {
        self.0
    }

    #[inline]
    pub fn y(self) -> f32 {
        self.1
    }

    #[inline]
    pub fn z(self) -> f32 {
        self.2
    }

    #[inline]
    pub fn w(self) -> f32 {
        self.3
    }

    #[inline]
    pub fn i(self) -> f32 {
        self.0
    }

    #[inline]
    pub fn j(self) -> f32 {
        self.1
    }

    #[inline]
    pub fn k(self) -> f32 {
        self.2
    }

    #[inline]
    pub fn re(self) -> f32 {
        self.3
    }

    #[inline]
    pub fn x_mut(&mut self) -> &mut f32 {
        &mut self.0
    }

    #[inline]
    pub fn y_mut(&mut self) -> &mut f32 {
        &mut self.1
    }

    #[inline]
    pub fn z_mut(&mut self) -> &mut f32 {
        &mut self.2
    }

    #[inline]
    pub fn w_mut(&mut self) -> &mut f32 {
        &mut self.3
    }

    #[inline]
    pub fn i_mut(&mut self) -> &mut f32 {
        &mut self.0
    }

    #[inline]
    pub fn j_mut(&mut self) -> &mut f32 {
        &mut self.1
    }

    #[inline]
    pub fn k_mut(&mut self) -> &mut f32 {
        &mut self.2
    }

    #[inline]
    pub fn re_mut(&mut self) -> &mut f32 {
        &mut self.3
    }
}

impl std::ops::Index<usize> for Quat {
    type Output = f32;

    #[inline]
    fn index(&self, index: usize) -> &Self::Output {
        debug_assert!(index < 4);

        match index {
            0 => &self.0,
            1 => &self.1,
            2 => &self.2,
            3 => &self.3,
            _ => unreachable!(),
        }
    }
}

impl std::ops::IndexMut<usize> for Quat {
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        debug_assert!(index < 4);

        match index {
            0 => &mut self.0,
            1 => &mut self.1,
            2 => &mut self.2,
            3 => &mut self.3,
            _ => unreachable!(),
        }
    }
}

//==============================================================================
// functions
//==============================================================================

impl Quat {
    // utility
    #[inline]
    pub fn conjugate(self) -> Self {
        Self(-self.0, -self.1, -self.2, self.3)
    }

    #[inline]
    pub fn normalize(self) -> Self {
        let q_ = Vec4::from(self);
        Quat::from(q_.normalize())
    }

    #[inline]
    pub fn length_squared(self) -> f32 {
        let q_ = Vec4::from(self);
        q_.length_squared()
    }

    #[inline]
    pub fn length(self) -> f32 {
        let q_ = Vec4::from(self);
        q_.length()
    }

    // 3d functions
    #[inline]
    pub fn rotate(self, p: Vec3) -> Vec3 {
        let r = self;
        let r_ = self.conjugate();
        let p = Quat(p.0, p.1, p.2, 0.);

        let p_ = r * p * r_;

        Vec3(p_.0, p_.1, p_.2)
    }
}

// Hamilton Product: https://en.wikipedia.org/wiki/Quaternion#Hamilton_product
impl std::ops::Mul<Quat> for Quat {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Self) -> Self {
        let Quat(b1, c1, d1, a1) = self;
        let Quat(b2, c2, d2, a2) = rhs;

        let re = a1 * a2 - b1 * b2 - c1 * c2 - d1 * d2;
        let i = a1 * b2 + b1 * a2 + c1 * d2 - d1 * c2;
        let j = a1 * c2 - b1 * d2 + c1 * a2 + d1 * b2;
        let k = a1 * d2 + b1 * c2 - c1 * b2 + d1 * a2;

        Self(i, j, k, re)
    }
}

impl std::cmp::PartialEq for Quat {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        let Quat(x1, y1, z1, w1) = *self;
        let Quat(x2, y2, z2, w2) = *other;

        x1 == x2 && y1 == y2 && z1 == z2 && w1 == w2
    }
}

impl std::cmp::Eq for Quat {}
