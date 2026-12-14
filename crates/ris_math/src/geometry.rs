use core::f32;

use crate::vector::Vec3;

const MIN_NORM: f32 = 0.000_001f32;

//==============================================================================
// definition
//==============================================================================

/// represents a line that goes through the two points p and q
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct Line {
    pub p: Vec3,
    pub q: Vec3,
}

/// represents a ray that starts at o and points in direction d
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct Ray {
    /// origin
    pub o: Vec3,
    /// direction
    pub d: Vec3,
}

/// represents a plane given by normal n and distance from origin d. note that
/// with positive d, n is pointing towards the origin
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct Plane {
    /// normal
    pub n: Vec3,
    /// distance to origin
    pub d: f32,
}

//==============================================================================
// constructor
//==============================================================================
impl From<Ray> for Line {
    #[inline]
    fn from(value: Ray) -> Self {
        let Ray { o, d } = value;
        Self::new(o, o + d)
    }
}

impl From<Line> for Ray {
    #[inline]
    fn from(value: Line) -> Self {
        let Line { p, q } = value;
        Self::new(p, (q - p).normalize())
    }
}

impl Line {
    #[inline]
    pub fn new(p: Vec3, q: Vec3) -> Self {
        Self { p, q }
    }
}

impl Ray {
    #[inline]
    pub fn new(o: Vec3, d: Vec3) -> Self {
        Self { o, d }
    }
}

impl Plane {
    #[inline]
    pub fn new(n: Vec3, d: f32) -> Self {
        Plane { n, d }
    }

    #[inline]
    pub fn from_normal(p: Vec3, n: Vec3) -> Self {
        let f = Plane {
            n: n.normalize(),
            d: 0.0,
        };
        let m = crate::affine::translation(p);
        crate::affine::transform_plane(f, m)
    }

    #[inline]
    pub fn from_uv(p: Vec3, u: Vec3, v: Vec3) -> Self {
        let n = u.cross(v).normalize();
        Self::from_normal(p, n)
    }
}

//==============================================================================
// distance
//==============================================================================

pub trait Distance<T> {
    fn distance(self, rhs: T) -> f32;
}

impl Distance<Vec3> for Line {
    /// returns the distance between the plane self and the point rhs
    #[inline]
    fn distance(self, rhs: Vec3) -> f32 {
        let Ray { o: p, d: v } = self.into();
        let q = rhs;

        let a = (q - p).cross(v);
        f32::sqrt(a.dot(a) / v.dot(v))
    }
}

impl Distance<Line> for Line {
    /// returns the minimum distance between the two lines self and rhs
    #[inline]
    fn distance(self, rhs: Line) -> f32 {
        let Ray { o: p1, d: v1 } = self.into();
        let Ray { o: p2, d: v2 } = rhs.into();

        let dp = p2 - p1;
        let v12 = v1.dot(v1);
        let v22 = v2.dot(v2);
        let v1v2 = v1.dot(v2);

        let det = v1v2 * v1v2 - v12 * v22;
        if det.abs() < MIN_NORM {
            // lines are nearly parallel
            let a = dp.cross(v1);
            f32::sqrt(a.dot(a) / v12)
        } else {
            let dpv1 = dp.dot(v1);
            let dpv2 = dp.dot(v2);
            let t1 = (v1v2 * dpv1 - v22 * dpv1) / det;
            let t2 = (v12 * dpv2 - v1v2 * dpv1) / det;

            (dp + v2 * t2 - v1 * t1).length()
        }
    }
}

impl Distance<Vec3> for Plane {
    /// returns the signed distance between the plane self and the point rhs.
    /// assumes f is normalized
    #[inline]
    fn distance(self, rhs: Vec3) -> f32 {
        let f = self;
        let p = rhs;
        f.dot_pos(p)
    }
}

//==============================================================================
// functions
//==============================================================================
impl Ray {
    /// returns the normalized ray
    #[inline]
    pub fn normalize(mut self) -> Self {
        self.d = self.d.normalize();
        self
    }
}

impl Plane {
    /// returns the normalized plane
    #[inline]
    pub fn normalize(self) -> Self {
        let mut f = self;
        let s = 1.0 / self.n.length();

        f.n *= s;
        f.d *= s;

        f
    }

    /// returns dot product between the plane and a direction v
    #[inline]
    pub fn dot_dir(self, v: Vec3) -> f32 {
        let Plane {
            n: Vec3(fx, fy, fz),
            d: _,
        } = self;
        let Vec3(vx, vy, vz) = v;
        fx * vx + fy * vy + fz * vz
    }

    /// returns dot product between the plane and a position p
    #[inline]
    pub fn dot_pos(self, p: Vec3) -> f32 {
        let Plane {
            n: Vec3(fx, fy, fz),
            d: fw,
        } = self;
        let Vec3(px, py, pz) = p;
        fx * px + fy * py + fz * pz + fw
    }
}

//==============================================================================
// plane intersection
//==============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    Front,
    Back,
}

impl Plane {
    /// returns the intersection point between a plane and a line
    #[inline]
    pub fn intersect_line(self, rhs: Line) -> Option<Vec3> {
        let f = self;
        let Ray { o: p, d: v } = rhs.into();

        let fv = f.dot_dir(v);
        if fv.abs() < MIN_NORM {
            None
        } else {
            let q = p - v * (f.dot_pos(p) / fv);
            Some(q)
        }
    }

    /// returns the intersection point and face between a plane and a ray
    #[inline]
    pub fn intersect_ray(self, r: Ray) -> Option<(Vec3, Face)> {
        let f = self;
        let Ray { o: p, d: v } = r;

        let Some(q) = f.intersect_line(r.into()) else {
            return None;
        };

        if f.dot_pos(p) > 0.0 {
            // ray is in front of plane
            if f.dot_dir(v) > 0.0 {
                // ray points towards plane normal
                None
            } else {
                // ray points against plane normal
                Some((q, Face::Front))
            }
        } else {
            // ray is in behind plane
            if f.dot_dir(v) > 0.0 {
                // ray points towards plane normal
                Some((q, Face::Back))
            } else {
                // ray points against plane normal
                None
            }
        }
    }

    /// returns the intersection point between three planes
    #[inline]
    pub fn intersect_three_planes(f1: Plane, f2: Plane, f3: Plane) -> Option<Vec3> {
        let Plane { n: n1, d: f1w } = f1;
        let Plane { n: n2, d: f2w } = f2;
        let Plane { n: n3, d: f3w } = f3;

        let n1xn2 = n1.cross(n2);
        let det = n1xn2.dot(n3);
        if det.abs() < MIN_NORM {
            None
        } else {
            let p = (n3.cross(n2) * f1w + n1.cross(n3) * f2w - n1xn2 * f3w) / det;
            Some(p)
        }
    }

    /// returns the intersection line between two planes
    #[inline]
    pub fn intersect_two_planes(f1: Plane, f2: Plane) -> Option<Line> {
        let Plane { n: n1, d: f1w } = f1;
        let Plane { n: n2, d: f2w } = f2;

        let v = n1.cross(n2);
        let det = v.dot(v);
        if det.abs() < MIN_NORM {
            None
        } else {
            let p = (v.cross(n2)) * f1w + n1.cross(v) * f2w / det;
            Some(Ray::new(p, v).into())
        }
    }
}
