use crate::vector::Vec2;
use crate::vector::Vec3;
use crate::vector::Vec4;

const MIN_NORM: f32 = 0.000_001f32;

//==============================================================================
// definition
//==============================================================================

// the first number in the type is the number of columns, the second is the
// number of rows. note that the vecs are columns, not rows!

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Mat2(pub Vec2, pub Vec2);

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Mat2x3(pub Vec3, pub Vec3);

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Mat2x4(pub Vec4, pub Vec4);

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Mat3x2(pub Vec2, pub Vec2, pub Vec2);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Mat3(pub Vec3, pub Vec3, pub Vec3);

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Mat3x4(pub Vec4, pub Vec4, pub Vec4);

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Mat4x2(pub Vec2, pub Vec2, pub Vec2, pub Vec2);

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Mat4x3(pub Vec3, pub Vec3, pub Vec3, pub Vec3);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Mat4(pub Vec4, pub Vec4, pub Vec4, pub Vec4);

//==============================================================================
// constructors
//==============================================================================

impl Default for Mat2 {
    #[inline]
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Default for Mat3 {
    #[inline]
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Default for Mat4 {
    #[inline]
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Mat2 {
    pub const IDENTITY: Self = Self::init(1.0);

    #[inline]
    pub const fn init(value: f32) -> Self {
        Self(Vec2(value, 0.0), Vec2(0.0, value))
    }
}

impl Mat3 {
    pub const IDENTITY: Self = Self::init(1.0);

    #[inline]
    pub const fn init(value: f32) -> Self {
        Self(
            Vec3(value, 0.0, 0.0),
            Vec3(0.0, value, 0.0),
            Vec3(0.0, 0.0, value),
        )
    }
}

impl Mat4 {
    pub const IDENTITY: Self = Self::init(1.0);

    #[inline]
    pub const fn init(value: f32) -> Self {
        Self(
            Vec4(value, 0.0, 0.0, 0.0),
            Vec4(0.0, value, 0.0, 0.0),
            Vec4(0.0, 0.0, value, 0.0),
            Vec4(0.0, 0.0, 0.0, value),
        )
    }
}

impl From<Mat2> for Mat3 {
    #[inline]
    fn from(value: Mat2) -> Self {
        let mut r = Self::init(1.0);

        r.0.0 = value.0.0;
        r.1.0 = value.1.0;

        r.0.1 = value.0.1;
        r.1.1 = value.1.1;

        r
    }
}

impl From<Mat3> for Mat2 {
    #[inline]
    fn from(value: Mat3) -> Self {
        let mut r = Self::init(1.0);

        r.0.0 = value.0.0;
        r.1.0 = value.1.0;

        r.0.1 = value.0.1;
        r.1.1 = value.1.1;

        r
    }
}

impl From<Mat2> for Mat4 {
    #[inline]
    fn from(value: Mat2) -> Self {
        let mut r = Self::init(1.0);

        r.0.0 = value.0.0;
        r.1.0 = value.1.0;

        r.0.1 = value.0.1;
        r.1.1 = value.1.1;

        r
    }
}

impl From<Mat4> for Mat2 {
    #[inline]
    fn from(value: Mat4) -> Self {
        let mut r = Self::init(1.0);

        r.0.0 = value.0.0;
        r.1.0 = value.1.0;

        r.0.1 = value.0.1;
        r.1.1 = value.1.1;

        r
    }
}

impl From<Mat3> for Mat4 {
    #[inline]
    fn from(value: Mat3) -> Self {
        let mut r = Self::init(1.0);

        r.0.0 = value.0.0;
        r.1.0 = value.1.0;
        r.2.0 = value.2.0;

        r.0.1 = value.0.1;
        r.1.1 = value.1.1;
        r.2.1 = value.2.1;

        r.0.2 = value.0.2;
        r.1.2 = value.1.2;
        r.2.2 = value.2.2;

        r
    }
}

impl From<Mat4> for Mat3 {
    #[inline]
    fn from(value: Mat4) -> Self {
        let mut r = Self::init(1.0);

        r.0.0 = value.0.0;
        r.1.0 = value.1.0;
        r.2.0 = value.2.0;

        r.0.1 = value.0.1;
        r.1.1 = value.1.1;
        r.2.1 = value.2.1;

        r.0.2 = value.0.2;
        r.1.2 = value.1.2;
        r.2.2 = value.2.2;

        r
    }
}

//==============================================================================
// components
//==============================================================================

impl std::ops::Index<usize> for Mat2 {
    type Output = Vec2;

    #[inline]
    fn index(&self, index: usize) -> &Self::Output {
        debug_assert!(index < 2);

        match index {
            0 => &self.0,
            1 => &self.1,
            _ => unreachable!(),
        }
    }
}

impl std::ops::IndexMut<usize> for Mat2 {
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        debug_assert!(index < 2);

        match index {
            0 => &mut self.0,
            1 => &mut self.1,
            _ => unreachable!(),
        }
    }
}

impl std::ops::Index<usize> for Mat2x3 {
    type Output = Vec3;

    #[inline]
    fn index(&self, index: usize) -> &Self::Output {
        debug_assert!(index < 2);

        match index {
            0 => &self.0,
            1 => &self.1,
            _ => unreachable!(),
        }
    }
}

impl std::ops::IndexMut<usize> for Mat2x3 {
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        debug_assert!(index < 2);

        match index {
            0 => &mut self.0,
            1 => &mut self.1,
            _ => unreachable!(),
        }
    }
}

impl std::ops::Index<usize> for Mat2x4 {
    type Output = Vec4;

    #[inline]
    fn index(&self, index: usize) -> &Self::Output {
        debug_assert!(index < 2);

        match index {
            0 => &self.0,
            1 => &self.1,
            _ => unreachable!(),
        }
    }
}

impl std::ops::IndexMut<usize> for Mat2x4 {
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        debug_assert!(index < 2);

        match index {
            0 => &mut self.0,
            1 => &mut self.1,
            _ => unreachable!(),
        }
    }
}

impl std::ops::Index<usize> for Mat3x2 {
    type Output = Vec2;

    #[inline]
    fn index(&self, index: usize) -> &Self::Output {
        debug_assert!(index < 3);

        match index {
            0 => &self.0,
            1 => &self.1,
            2 => &self.2,
            _ => unreachable!(),
        }
    }
}

impl std::ops::IndexMut<usize> for Mat3x2 {
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        debug_assert!(index < 3);

        match index {
            0 => &mut self.0,
            1 => &mut self.1,
            2 => &mut self.2,
            _ => unreachable!(),
        }
    }
}

impl std::ops::Index<usize> for Mat3 {
    type Output = Vec3;

    #[inline]
    fn index(&self, index: usize) -> &Self::Output {
        debug_assert!(index < 3);

        match index {
            0 => &self.0,
            1 => &self.1,
            2 => &self.2,
            _ => unreachable!(),
        }
    }
}

impl std::ops::IndexMut<usize> for Mat3 {
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        debug_assert!(index < 3);

        match index {
            0 => &mut self.0,
            1 => &mut self.1,
            2 => &mut self.2,
            _ => unreachable!(),
        }
    }
}

impl std::ops::Index<usize> for Mat3x4 {
    type Output = Vec4;

    #[inline]
    fn index(&self, index: usize) -> &Self::Output {
        debug_assert!(index < 3);

        match index {
            0 => &self.0,
            1 => &self.1,
            2 => &self.2,
            _ => unreachable!(),
        }
    }
}

impl std::ops::IndexMut<usize> for Mat3x4 {
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        debug_assert!(index < 3);

        match index {
            0 => &mut self.0,
            1 => &mut self.1,
            2 => &mut self.2,
            _ => unreachable!(),
        }
    }
}

impl std::ops::Index<usize> for Mat4x2 {
    type Output = Vec2;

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

impl std::ops::IndexMut<usize> for Mat4x2 {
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

impl std::ops::Index<usize> for Mat4x3 {
    type Output = Vec3;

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

impl std::ops::IndexMut<usize> for Mat4x3 {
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

impl std::ops::Index<usize> for Mat4 {
    type Output = Vec4;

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

impl std::ops::IndexMut<usize> for Mat4 {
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
// operations
//==============================================================================

impl std::ops::Mul<Mat2> for Vec2 {
    type Output = Vec2;

    #[inline]
    fn mul(self, rhs: Mat2) -> Self::Output {
        Mat2::mul_col(self, rhs)
    }
}

impl std::ops::Mul<Mat3> for Vec3 {
    type Output = Vec3;

    #[inline]
    fn mul(self, rhs: Mat3) -> Self::Output {
        Mat3::mul_col(self, rhs)
    }
}

impl std::ops::Mul<Mat4> for Vec4 {
    type Output = Vec4;

    #[inline]
    fn mul(self, rhs: Mat4) -> Self::Output {
        Mat4::mul_col(self, rhs)
    }
}

impl std::ops::Mul<Vec2> for Mat2 {
    type Output = Vec2;

    #[inline]
    fn mul(self, rhs: Vec2) -> Self::Output {
        Self::mul_row(self, rhs)
    }
}

impl std::ops::Mul<Vec3> for Mat3 {
    type Output = Vec3;

    #[inline]
    fn mul(self, rhs: Vec3) -> Self::Output {
        Self::mul_row(self, rhs)
    }
}

impl std::ops::Mul<Vec4> for Mat4 {
    type Output = Vec4;

    #[inline]
    fn mul(self, rhs: Vec4) -> Self::Output {
        Self::mul_row(self, rhs)
    }
}

impl std::ops::Mul<Mat2> for Mat2 {
    type Output = Mat2;

    #[inline]
    fn mul(self, rhs: Mat2) -> Self::Output {
        Self::mul_mat(self, rhs)
    }
}

impl std::ops::Mul<Mat3> for Mat3 {
    type Output = Mat3;

    #[inline]
    fn mul(self, rhs: Mat3) -> Self::Output {
        Self::mul_mat(self, rhs)
    }
}

impl std::ops::Mul<Mat4> for Mat4 {
    type Output = Mat4;

    #[inline]
    fn mul(self, rhs: Mat4) -> Self::Output {
        Self::mul_mat(self, rhs)
    }
}

//==============================================================================
// multiplication
//==============================================================================

impl Mat2 {
    /// treats the first parameter c as a column vector (matrix with one column)
    /// and the second parameter r as a row vector (matrix with one row) and
    /// does a linear algebraic matrix multiply c*r
    #[inline]
    pub fn outer_product(c: Vec2, r: Vec2) -> Self {
        let mut r_ = Self::default();

        r_.0.0 = c.0 * r.0;
        r_.1.0 = c.0 * r.1;

        r_.0.1 = c.1 * r.0;
        r_.1.1 = c.1 * r.1;

        r_
    }

    /// multiply matrix x by matrix y component-wise. i.e., result.i.j is the
    /// scalar product of x.i.j and y.i.j
    #[inline]
    pub fn mul_comp(x: Self, y: Self) -> Self {
        let mut r = Self::default();

        r.0.0 = x.0.0 * y.0.0;
        r.1.0 = x.1.0 * y.1.0;

        r.0.1 = x.0.1 * y.0.1;
        r.1.1 = x.1.1 * y.1.1;

        r
    }

    /// multiply matrix m by row vector v, i.e. m*v
    #[inline]
    pub fn mul_row(m: Self, v: Vec2) -> Vec2 {
        let mut u = Vec2::default();

        u.0 = m.0.0 * v.0 + m.1.0 * v.1;
        u.1 = m.0.1 * v.0 + m.1.1 * v.1;

        u
    }

    /// multiply matrix m by column vector v, i.e. v*m
    #[inline]
    pub fn mul_col(v: Vec2, m: Self) -> Vec2 {
        let mut u = Vec2::default();

        u.0 = Vec2::dot(v, m.0);
        u.1 = Vec2::dot(v, m.1);

        u
    }

    /// multiply matrix m by matrix n, i.e m*n
    #[inline]
    fn mul_mat(m: Self, n: Self) -> Self {
        let mut r = Mat2::default();

        r.0.0 = m.0.0 * n.0.0 + m.1.0 * n.0.1;
        r.1.0 = m.0.0 * n.1.0 + m.1.0 * n.1.1;

        r.0.1 = m.0.1 * n.0.0 + m.1.1 * n.0.1;
        r.1.1 = m.0.1 * n.1.0 + m.1.1 * n.1.1;

        r
    }
}

impl Mat2x3 {
    /// multiply matrix x by matrix y component-wise. i.e., result.i.j is the
    /// scalar product of x.i.j and y.i.j
    #[inline]
    pub fn mul_comp(x: Self, y: Self) -> Self {
        let mut r = Self::default();

        r.0.0 = x.0.0 * y.0.0;
        r.1.0 = x.1.0 * y.1.0;

        r.0.1 = x.0.1 * y.0.1;
        r.1.1 = x.1.1 * y.1.1;

        r.0.2 = x.0.2 * y.0.2;
        r.1.2 = x.1.2 * y.1.2;

        r
    }

    /// treats the first parameter c as a column vector (matrix with one column)
    /// and the second parameter r as a row vector (matrix with one row) and does
    /// a linear algebraic matrix multiply c*r
    #[inline]
    pub fn outer_product(c: Vec3, r: Vec2) -> Self {
        let mut r_ = Self::default();

        r_.0.0 = c.0 * r.0;
        r_.1.0 = c.0 * r.1;

        r_.0.1 = c.1 * r.0;
        r_.1.1 = c.1 * r.1;

        r_.0.2 = c.2 * r.0;
        r_.1.2 = c.2 * r.1;

        r_
    }
}

impl Mat2x4 {
    /// treats the first parameter c as a column vector (matrix with one column)
    /// and the second parameter r as a row vector (matrix with one row) and does
    /// a linear algebraic matrix multiply c*r
    #[inline]
    pub fn outer_product(c: Vec4, r: Vec2) -> Self {
        let mut r_ = Self::default();

        r_.0.0 = c.0 * r.0;
        r_.1.0 = c.0 * r.1;

        r_.0.1 = c.1 * r.0;
        r_.1.1 = c.1 * r.1;

        r_.0.2 = c.2 * r.0;
        r_.1.2 = c.2 * r.1;

        r_.0.3 = c.3 * r.0;
        r_.1.3 = c.3 * r.1;

        r_
    }

    /// multiply matrix x by y rhs component-wise. i.e., result.i.j is the
    /// scalar product of x.i.j and y.i.j
    #[inline]
    pub fn mul_comp(x: Self, y: Self) -> Self {
        let mut r = Self::default();

        r.0.0 = x.0.0 * y.0.0;
        r.1.0 = x.1.0 * y.1.0;

        r.0.1 = x.0.1 * y.0.1;
        r.1.1 = x.1.1 * y.1.1;

        r.0.2 = x.0.2 * y.0.2;
        r.1.2 = x.1.2 * y.1.2;

        r.0.3 = x.0.3 * y.0.3;
        r.1.3 = x.1.3 * y.1.3;

        r
    }
}

impl Mat3x2 {
    /// treats the first parameter c as a column vector (matrix with one column)
    /// and the second parameter r as a row vector (matrix with one row) and does
    /// a linear algebraic matrix multiply c*r
    #[inline]
    pub fn outer_product(c: Vec2, r: Vec3) -> Self {
        let mut r_ = Self::default();

        r_.0.0 = c.0 * r.0;
        r_.1.0 = c.0 * r.1;
        r_.2.0 = c.0 * r.2;

        r_.0.1 = c.1 * r.0;
        r_.1.1 = c.1 * r.1;
        r_.2.1 = c.1 * r.2;

        r_
    }

    /// multiply matrix x by matrix y component-wise. i.e., result.i.j is the
    /// scalar product of x.i.j and y.i.j
    #[inline]
    pub fn mul_comp(x: Self, y: Self) -> Self {
        let mut r = Self::default();

        r.0.0 = x.0.0 * y.0.0;
        r.1.0 = x.1.0 * y.1.0;
        r.2.0 = x.2.0 * y.2.0;

        r.0.1 = x.0.1 * y.0.1;
        r.1.1 = x.1.1 * y.1.1;
        r.2.1 = x.2.1 * y.2.1;

        r
    }
}

impl Mat3 {
    /// treats the first parameter c as a column vector (matrix with one column)
    /// and the second parameter r as a row vector (matrix with one row) and does
    /// a linear algebraic matrix multiply c*r
    #[inline]
    pub fn outer_product(c: Vec3, r: Vec3) -> Self {
        let mut r_ = Self::default();

        r_.0.0 = c.0 * r.0;
        r_.1.0 = c.0 * r.1;
        r_.2.0 = c.0 * r.2;

        r_.0.1 = c.1 * r.0;
        r_.1.1 = c.1 * r.1;
        r_.2.1 = c.1 * r.2;

        r_.0.2 = c.2 * r.0;
        r_.1.2 = c.2 * r.1;
        r_.2.2 = c.2 * r.2;

        r_
    }

    /// multiply matrix x by matrix y component-wise. i.e., result.i.j is the
    /// scalar product of x.i.j and y.i.j
    #[inline]
    pub fn mul_comp(x: Self, y: Self) -> Self {
        let mut r = Self::default();

        r.0.0 = x.0.0 * y.0.0;
        r.1.0 = x.1.0 * y.1.0;
        r.2.0 = x.2.0 * y.2.0;

        r.0.1 = x.0.1 * y.0.1;
        r.1.1 = x.1.1 * y.1.1;
        r.2.1 = x.2.1 * y.2.1;

        r.0.2 = x.0.2 * y.0.2;
        r.1.2 = x.1.2 * y.1.2;
        r.2.2 = x.2.2 * y.2.2;

        r
    }

    /// multiply matrix m by row vector v, i.e. m*v
    #[inline]
    pub fn mul_row(m: Self, v: Vec3) -> Vec3 {
        let mut u = Vec3::default();

        u.0 = m.0.0 * v.0 + m.1.0 * v.1 + m.2.0 * v.2;
        u.1 = m.0.1 * v.0 + m.1.1 * v.1 + m.2.1 * v.2;
        u.2 = m.0.2 * v.0 + m.1.2 * v.1 + m.2.2 * v.2;

        u
    }

    /// multiply matrix m by column vector v, i.e. v*m
    #[inline]
    pub fn mul_col(v: Vec3, m: Self) -> Vec3 {
        let mut u = Vec3::default();

        u.0 = Vec3::dot(v, m.0);
        u.1 = Vec3::dot(v, m.1);
        u.2 = Vec3::dot(v, m.2);

        u
    }

    /// multiply matrix m by matrix n, i.e m*n
    #[inline]
    pub fn mul_mat(m: Self, n: Self) -> Self {
        let mut r = Mat3::default();

        r.0.0 = m.0.0 * n.0.0 + m.1.0 * n.0.1 + m.2.0 * n.0.2;
        r.1.0 = m.0.0 * n.1.0 + m.1.0 * n.1.1 + m.2.0 * n.1.2;
        r.2.0 = m.0.0 * n.2.0 + m.1.0 * n.2.1 + m.2.0 * n.2.2;

        r.0.1 = m.0.1 * n.0.0 + m.1.1 * n.0.1 + m.2.1 * n.0.2;
        r.1.1 = m.0.1 * n.1.0 + m.1.1 * n.1.1 + m.2.1 * n.1.2;
        r.2.1 = m.0.1 * n.2.0 + m.1.1 * n.2.1 + m.2.1 * n.2.2;

        r.0.2 = m.0.2 * n.0.0 + m.1.2 * n.0.1 + m.2.2 * n.0.2;
        r.1.2 = m.0.2 * n.1.0 + m.1.2 * n.1.1 + m.2.2 * n.1.2;
        r.2.2 = m.0.2 * n.2.0 + m.1.2 * n.2.1 + m.2.2 * n.2.2;

        r
    }
}

impl Mat3x4 {
    /// multiply matrix x by matrix y component-wise. i.e., result.i.j is the
    /// scalar product of x.i.j and y.i.j
    #[inline]
    pub fn mul_comp(x: Self, y: Self) -> Self {
        let mut r = Self::default();

        r.0.0 = x.0.0 * y.0.0;
        r.1.0 = x.1.0 * y.1.0;
        r.2.0 = x.2.0 * y.2.0;

        r.0.1 = x.0.1 * y.0.1;
        r.1.1 = x.1.1 * y.1.1;
        r.2.1 = x.2.1 * y.2.1;

        r.0.2 = x.0.2 * y.0.2;
        r.1.2 = x.1.2 * y.1.2;
        r.2.2 = x.2.2 * y.2.2;

        r.0.3 = x.0.3 * y.0.3;
        r.1.3 = x.1.3 * y.1.3;
        r.2.3 = x.2.3 * y.2.3;

        r
    }

    /// treats the first parameter c as a column vector (matrix with one column)
    /// and the second parameter r as a row vector (matrix with one row) and does
    /// a linear algebraic matrix multiply c*r
    #[inline]
    pub fn outer_product(c: Vec4, r: Vec3) -> Self {
        let mut r_ = Self::default();

        r_.0.0 = c.0 * r.0;
        r_.1.0 = c.0 * r.1;
        r_.2.0 = c.0 * r.2;

        r_.0.1 = c.1 * r.0;
        r_.1.1 = c.1 * r.1;
        r_.2.1 = c.1 * r.2;

        r_.0.2 = c.2 * r.0;
        r_.1.2 = c.2 * r.1;
        r_.2.2 = c.2 * r.2;

        r_.0.3 = c.3 * r.0;
        r_.1.3 = c.3 * r.1;
        r_.2.3 = c.3 * r.2;

        r_
    }
}

impl Mat4x2 {
    /// treats the first parameter c as a column vector (matrix with one column)
    /// and the second parameter r as a row vector (matrix with one row) and does
    /// a linear algebraic matrix multiply c*r
    #[inline]
    pub fn outer_product(c: Vec2, r: Vec4) -> Self {
        let mut r_ = Self::default();

        r_.0.0 = c.0 * r.0;
        r_.1.0 = c.0 * r.1;
        r_.2.0 = c.0 * r.2;
        r_.3.0 = c.0 * r.3;

        r_.0.1 = c.1 * r.0;
        r_.1.1 = c.1 * r.1;
        r_.2.1 = c.1 * r.2;
        r_.3.1 = c.1 * r.3;

        r_
    }

    /// multiply matrix x by matrix y component-wise. i.e., result.i.j is the
    /// scalar product of x.i.j and y.i.j
    #[inline]
    pub fn mul_comp(x: Self, y: Self) -> Self {
        let mut r = Self::default();

        r.0.0 = x.0.0 * y.0.0;
        r.1.0 = x.1.0 * y.1.0;
        r.2.0 = x.2.0 * y.2.0;
        r.3.0 = x.3.0 * y.3.0;

        r.0.1 = x.0.1 * y.0.1;
        r.1.1 = x.1.1 * y.1.1;
        r.2.1 = x.2.1 * y.2.1;
        r.3.1 = x.3.1 * y.3.1;

        r
    }
}

impl Mat4x3 {
    /// treats the first parameter c as a column vector (matrix with one column)
    /// and the second parameter r as a row vector (matrix with one row) and does
    /// a linear algebraic matrix multiply c * r
    #[inline]
    pub fn outer_product(c: Vec3, r: Vec4) -> Self {
        let mut r_ = Self::default();

        r_.0.0 = c.0 * r.0;
        r_.1.0 = c.0 * r.1;
        r_.2.0 = c.0 * r.2;
        r_.3.0 = c.0 * r.3;

        r_.0.1 = c.1 * r.0;
        r_.1.1 = c.1 * r.1;
        r_.2.1 = c.1 * r.2;
        r_.3.1 = c.1 * r.3;

        r_.0.2 = c.2 * r.0;
        r_.1.2 = c.2 * r.1;
        r_.2.2 = c.2 * r.2;
        r_.3.2 = c.2 * r.3;

        r_
    }

    /// multiply matrix self by matrix rhs component-wise. i.e., result.i.j is
    /// the scalar product of self.i.j and rhs.i.j
    #[inline]
    pub fn mul_comp(self, rhs: Self) -> Self {
        let x = self;
        let y = rhs;
        let mut r = Self::default();

        r.0.0 = x.0.0 * y.0.0;
        r.1.0 = x.1.0 * y.1.0;
        r.2.0 = x.2.0 * y.2.0;
        r.3.0 = x.3.0 * y.3.0;

        r.0.1 = x.0.1 * y.0.1;
        r.1.1 = x.1.1 * y.1.1;
        r.2.1 = x.2.1 * y.2.1;
        r.3.1 = x.3.1 * y.3.1;

        r.0.2 = x.0.2 * y.0.2;
        r.1.2 = x.1.2 * y.1.2;
        r.2.2 = x.2.2 * y.2.2;
        r.3.2 = x.3.2 * y.3.2;

        r
    }
}

impl Mat4 {
    /// treats the first parameter c as a column vector (matrix with one column)
    /// and the second parameter r as a row vector (matrix with one row) and does
    /// a linear algebraic matrix multiply c*r
    #[inline]
    pub fn outer_product(c: Vec4, r: Vec4) -> Self {
        let mut r_ = Self::default();

        r_.0.0 = c.0 * r.0;
        r_.1.0 = c.0 * r.1;
        r_.2.0 = c.0 * r.2;
        r_.3.0 = c.0 * r.3;

        r_.0.1 = c.1 * r.0;
        r_.1.1 = c.1 * r.1;
        r_.2.1 = c.1 * r.2;
        r_.3.1 = c.1 * r.3;

        r_.0.2 = c.2 * r.0;
        r_.1.2 = c.2 * r.1;
        r_.2.2 = c.2 * r.2;
        r_.3.2 = c.2 * r.3;

        r_.0.3 = c.3 * r.0;
        r_.1.3 = c.3 * r.1;
        r_.2.3 = c.3 * r.2;
        r_.3.3 = c.3 * r.3;

        r_
    }

    /// multiply matrix x by matrix y component-wise. i.e., result.i.j is the
    /// scalar product of x.i.j and y.i.j
    #[inline]
    pub fn mul_comp(x: Self, y: Self) -> Self {
        let mut r = Self::default();

        r.0.0 = x.0.0 * y.0.0;
        r.1.0 = x.1.0 * y.1.0;
        r.2.0 = x.2.0 * y.2.0;
        r.3.0 = x.3.0 * y.3.0;

        r.0.1 = x.0.1 * y.0.1;
        r.1.1 = x.1.1 * y.1.1;
        r.2.1 = x.2.1 * y.2.1;
        r.3.1 = x.3.1 * y.3.1;

        r.0.2 = x.0.2 * y.0.2;
        r.1.2 = x.1.2 * y.1.2;
        r.2.2 = x.2.2 * y.2.2;
        r.3.2 = x.3.2 * y.3.2;

        r.0.3 = x.0.3 * y.0.3;
        r.1.3 = x.1.3 * y.1.3;
        r.2.3 = x.2.3 * y.2.3;
        r.3.3 = x.3.3 * y.3.3;

        r
    }

    /// multiply matrix m by row vector v, i.e. m*v
    #[inline]
    pub fn mul_row(m: Self, v: Vec4) -> Vec4 {
        let mut u = Vec4::default();

        u.0 = m.0.0 * v.0 + m.1.0 * v.1 + m.2.0 * v.2 + m.3.0 * v.3;
        u.1 = m.0.1 * v.0 + m.1.1 * v.1 + m.2.1 * v.2 + m.3.1 * v.3;
        u.2 = m.0.2 * v.0 + m.1.2 * v.1 + m.2.2 * v.2 + m.3.2 * v.3;
        u.3 = m.0.3 * v.0 + m.1.3 * v.1 + m.2.3 * v.2 + m.3.3 * v.3;

        u
    }

    /// multiply matrix m by column vector v, i.e. v*m
    #[inline]
    pub fn mul_col(v: Vec4, m: Self) -> Vec4 {
        let mut u = Vec4::default();

        u.0 = Vec4::dot(v, m.0);
        u.1 = Vec4::dot(v, m.1);
        u.2 = Vec4::dot(v, m.2);
        u.3 = Vec4::dot(v, m.3);

        u
    }

    /// multiply matrix m by matrix n, i.e m*n
    #[inline]
    pub fn mul_mat(m: Self, n: Self) -> Self {
        let mut r = Mat4::default();

        r.0.0 = m.0.0 * n.0.0 + m.1.0 * n.0.1 + m.2.0 * n.0.2 + m.3.0 * n.0.3;
        r.1.0 = m.0.0 * n.1.0 + m.1.0 * n.1.1 + m.2.0 * n.1.2 + m.3.0 * n.1.3;
        r.2.0 = m.0.0 * n.2.0 + m.1.0 * n.2.1 + m.2.0 * n.2.2 + m.3.0 * n.2.3;
        r.3.0 = m.0.0 * n.3.0 + m.1.0 * n.3.1 + m.2.0 * n.3.2 + m.3.0 * n.3.3;

        r.0.1 = m.0.1 * n.0.0 + m.1.1 * n.0.1 + m.2.1 * n.0.2 + m.3.1 * n.0.3;
        r.1.1 = m.0.1 * n.1.0 + m.1.1 * n.1.1 + m.2.1 * n.1.2 + m.3.1 * n.1.3;
        r.2.1 = m.0.1 * n.2.0 + m.1.1 * n.2.1 + m.2.1 * n.2.2 + m.3.1 * n.2.3;
        r.3.1 = m.0.1 * n.3.0 + m.1.1 * n.3.1 + m.2.1 * n.3.2 + m.3.1 * n.3.3;

        r.0.2 = m.0.2 * n.0.0 + m.1.2 * n.0.1 + m.2.2 * n.0.2 + m.3.2 * n.0.3;
        r.1.2 = m.0.2 * n.1.0 + m.1.2 * n.1.1 + m.2.2 * n.1.2 + m.3.2 * n.1.3;
        r.2.2 = m.0.2 * n.2.0 + m.1.2 * n.2.1 + m.2.2 * n.2.2 + m.3.2 * n.2.3;
        r.3.2 = m.0.2 * n.3.0 + m.1.2 * n.3.1 + m.2.2 * n.3.2 + m.3.2 * n.3.3;

        r.0.3 = m.0.3 * n.0.0 + m.1.3 * n.0.1 + m.2.3 * n.0.2 + m.3.3 * n.0.3;
        r.1.3 = m.0.3 * n.1.0 + m.1.3 * n.1.1 + m.2.3 * n.1.2 + m.3.3 * n.1.3;
        r.2.3 = m.0.3 * n.2.0 + m.1.3 * n.2.1 + m.2.3 * n.2.2 + m.3.3 * n.2.3;
        r.3.3 = m.0.3 * n.3.0 + m.1.3 * n.3.1 + m.2.3 * n.3.2 + m.3.3 * n.3.3;

        r
    }
}

//==============================================================================
// functions
//==============================================================================

impl Mat2 {
    /// returns a matrix that is the transpose of self
    #[inline]
    pub fn transpose(self) -> Self {
        let mut r = Self::default();

        r.0.0 = self.0.0;
        r.1.0 = self.0.1;

        r.0.1 = self.1.0;
        r.1.1 = self.1.1;

        r
    }

    /// returns the determinant of self
    #[inline]
    pub fn determinant(self) -> f32 {
        let Mat2(Vec2(a, b), Vec2(c, d)) = self;
        a * d - b * c
    }

    /// returns a matrix that is the inverse of self
    #[inline]
    pub fn inverse(self) -> Option<Self> {
        let det = self.determinant();
        if det < MIN_NORM {
            return None; // matrix is not invertible
        }

        let Mat2(Vec2(a, b), Vec2(c, d)) = self;

        // adjoint matrix
        let mut r = Mat2(Vec2(d, -b), Vec2(-c, a));

        // multiply by 1 / det
        r.0 /= det;
        r.1 /= det;

        Some(r)
    }
}

impl Mat2x3 {
    /// returns a matrix that is the transpose of self
    #[inline]
    pub fn transpose(self) -> Mat3x2 {
        let mut r = Mat3x2::default();

        r.0.0 = self.0.0;
        r.1.0 = self.0.1;
        r.2.0 = self.0.2;

        r.0.1 = self.1.0;
        r.1.1 = self.1.1;
        r.2.1 = self.1.2;

        r
    }
}

impl Mat2x4 {
    /// returns a matrix that is the transpose of self
    #[inline]
    pub fn transpose(self) -> Mat4x2 {
        let mut r = Mat4x2::default();

        r.0.0 = self.0.0;
        r.1.0 = self.0.1;
        r.2.0 = self.0.2;
        r.3.0 = self.0.3;

        r.0.1 = self.1.0;
        r.1.1 = self.1.1;
        r.2.1 = self.1.2;
        r.3.1 = self.1.3;

        r
    }
}

impl Mat3x2 {
    /// returns a matrix that is the transpose of self
    #[inline]
    pub fn transpose(self) -> Mat2x3 {
        let mut r = Mat2x3::default();

        r.0.0 = self.0.0;
        r.1.0 = self.0.1;

        r.0.1 = self.1.0;
        r.1.1 = self.1.1;

        r.0.2 = self.2.0;
        r.1.2 = self.2.1;

        r
    }
}

impl Mat3 {
    /// returns a matrix that is the transpose of self
    #[inline]
    pub fn transpose(self) -> Self {
        let mut r = Self::default();

        r.0.0 = self.0.0;
        r.1.0 = self.0.1;
        r.2.0 = self.0.2;

        r.0.1 = self.1.0;
        r.1.1 = self.1.1;
        r.2.1 = self.1.2;

        r.0.2 = self.2.0;
        r.1.2 = self.2.1;
        r.2.2 = self.2.2;

        r
    }

    /// returns the determinant of self
    #[inline]
    pub fn determinant(self) -> f32 {
        let Mat3(Vec3(a, b, c), Vec3(d, e, f), Vec3(g, h, i)) = self;
        let ma = Mat2(Vec2(e, f), Vec2(h, i));
        let md = Mat2(Vec2(b, c), Vec2(h, i));
        let mg = Mat2(Vec2(b, c), Vec2(e, f));

        a * ma.determinant() - d * md.determinant() + g * mg.determinant()
    }

    /// returns a matrix that is the inverse of self
    #[inline]
    pub fn inverse(self) -> Option<Self> {
        let a = self.0;
        let b = self.1;
        let c = self.2;

        let r0 = b.cross(c);
        let r1 = c.cross(a);
        let r2 = a.cross(b);

        let det = r2.dot(c);
        if det.abs() < MIN_NORM {
            return None;
        }

        Some(Self(
            Vec3(r0.0, r1.0, r2.0) / det,
            Vec3(r0.1, r1.1, r2.1) / det,
            Vec3(r0.2, r1.2, r2.2) / det,
        ))
    }
}

impl Mat3x4 {
    /// returns a matrix that is the transpose of self
    #[inline]
    pub fn transpose(self) -> Mat4x3 {
        let mut r = Mat4x3::default();

        r.0.0 = self.0.0;
        r.1.0 = self.0.1;
        r.2.0 = self.0.2;
        r.3.0 = self.0.3;

        r.0.1 = self.1.0;
        r.1.1 = self.1.1;
        r.2.1 = self.1.2;
        r.3.1 = self.1.3;

        r.0.2 = self.2.0;
        r.1.2 = self.2.1;
        r.2.2 = self.2.2;
        r.3.2 = self.2.3;

        r
    }
}

impl Mat4x2 {
    /// returns a matrix that is the transpose of self
    #[inline]
    pub fn transpose(self) -> Mat2x4 {
        let mut r = Mat2x4::default();

        r.0.0 = self.0.0;
        r.1.0 = self.0.1;

        r.0.1 = self.1.0;
        r.1.1 = self.1.1;

        r.0.2 = self.2.0;
        r.1.2 = self.2.1;

        r.0.3 = self.3.0;
        r.1.3 = self.3.1;

        r
    }
}

impl Mat4x3 {
    /// returns a matrix that is the transpose of self
    #[inline]
    pub fn transpose(self) -> Mat3x4 {
        let mut r = Mat3x4::default();

        r.0.0 = self.0.0;
        r.1.0 = self.0.1;
        r.2.0 = self.0.2;

        r.0.1 = self.1.0;
        r.1.1 = self.1.1;
        r.2.1 = self.1.2;

        r.0.2 = self.2.0;
        r.1.2 = self.2.1;
        r.2.2 = self.2.2;

        r.0.3 = self.3.0;
        r.1.3 = self.3.1;
        r.2.3 = self.3.2;

        r
    }
}

impl Mat4 {
    /// returns a matrix that is the transpose of self
    #[inline]
    pub fn transpose(self) -> Self {
        let mut r = Self::default();

        r.0.0 = self.0.0;
        r.1.0 = self.0.1;
        r.2.0 = self.0.2;
        r.3.0 = self.0.3;

        r.0.1 = self.1.0;
        r.1.1 = self.1.1;
        r.2.1 = self.1.2;
        r.3.1 = self.1.3;

        r.0.2 = self.2.0;
        r.1.2 = self.2.1;
        r.2.2 = self.2.2;
        r.3.2 = self.2.3;

        r.0.3 = self.3.0;
        r.1.3 = self.3.1;
        r.2.3 = self.3.2;
        r.3.3 = self.3.3;

        r
    }

    /// returns the determinant of self
    #[inline]
    pub fn determinant(self) -> f32 {
        let Mat4(Vec4(a, b, c, d), Vec4(e, f, g, h), Vec4(i, j, k, l), Vec4(m, n, o, p)) = self;
        let ma = Mat3(Vec3(f, g, h), Vec3(j, k, l), Vec3(n, o, p));
        let me = Mat3(Vec3(b, c, d), Vec3(j, k, l), Vec3(n, o, p));
        let mi = Mat3(Vec3(b, c, d), Vec3(f, g, h), Vec3(n, o, p));
        let mm = Mat3(Vec3(b, c, d), Vec3(f, g, h), Vec3(j, k, l));

        a * ma.determinant() - e * me.determinant() + i * mi.determinant() - m * mm.determinant()
    }

    /// returns a matrix that is the inverse of self
    #[inline]
    pub fn inverse(self) -> Option<Self> {
        let a = Vec3(self.0.0, self.1.0, self.2.0);
        let b = Vec3(self.0.1, self.1.1, self.2.1);
        let c = Vec3(self.0.2, self.1.2, self.2.2);
        let d = Vec3(self.0.3, self.1.3, self.2.3);

        let x = self.3.0;
        let y = self.3.1;
        let z = self.3.2;
        let w = self.3.3;

        let s = a.cross(b);
        let t = c.cross(d);
        let u = a * y - b * x;
        let v = c * w - d * z;

        let det = s.dot(v) + t.dot(u);
        if det.abs() < MIN_NORM {
            return None;
        }

        let s = s / det;
        let t = t / det;
        let u = u / det;
        let v = v / det;

        let r0 = b.cross(v) + t * y;
        let r1 = v.cross(a) - t * x;
        let r2 = d.cross(u) + s * w;
        let r3 = u.cross(c) - s * z;

        Some(Self(
            Vec4(r0.0, r0.1, r0.2, -b.dot(t)),
            Vec4(r1.0, r1.1, r1.2, a.dot(t)),
            Vec4(r2.0, r2.1, r2.2, -d.dot(s)),
            Vec4(r3.0, r3.1, r3.2, c.dot(s)),
        ))
    }
}
