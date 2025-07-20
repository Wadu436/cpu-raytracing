use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

use crate::Vec2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3([f32; 3]);

impl Vec3 {
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);
    pub const MIN: Self = Self::new(f32::MIN, f32::MIN, f32::MIN);
    pub const MAX: Self = Self::new(f32::MAX, f32::MAX, f32::MAX);
    pub const X: Self = Self::new(1.0, 0.0, 0.0);
    pub const Y: Self = Self::new(0.0, 1.0, 0.0);
    pub const Z: Self = Self::new(0.0, 0.0, 1.0);

    #[inline(always)]
    #[must_use]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Vec3([x, y, z])
    }

    #[inline(always)]
    #[must_use]
    pub fn from_vec2(v: Vec2, z: f32) -> Self {
        Vec3::new(v.x(), v.y(), z)
    }

    #[inline]
    #[must_use]
    pub fn x(&self) -> f32 {
        self.0[0]
    }
    #[inline]
    #[must_use]
    pub fn y(&self) -> f32 {
        self.0[1]
    }
    #[inline]
    #[must_use]
    pub fn z(&self) -> f32 {
        self.0[2]
    }

    #[inline]
    #[must_use]
    pub fn dot(self, other: Vec3) -> f32 {
        self.x() * other.x() + self.y() * other.y() + self.z() * other.z()
    }

    #[inline]
    #[must_use]
    pub fn cross(self, other: Vec3) -> Vec3 {
        Vec3::new(
            self.y() * other.z() - self.z() * other.y(),
            self.z() * other.x() - self.x() * other.z(),
            self.x() * other.y() - self.y() * other.x(),
        )
    }

    #[inline]
    #[must_use]
    pub fn length_squared(self) -> f32 {
        self.dot(self)
    }

    #[inline]
    #[must_use]
    pub fn length(self) -> f32 {
        self.length_squared().sqrt()
    }

    #[inline]
    #[must_use]
    pub fn normalize(mut self) -> Vec3 {
        self /= self.length();
        self
    }

    #[inline]
    #[must_use]
    pub fn element_mul(mut self, other: Vec3) -> Vec3 {
        self.0[0] *= other.x();
        self.0[1] *= other.y();
        self.0[2] *= other.z();
        self
    }

    #[inline]
    #[must_use]
    pub fn element_div(mut self, other: Vec3) -> Vec3 {
        self.0[0] /= other.x();
        self.0[1] /= other.y();
        self.0[2] /= other.z();
        self
    }

    #[inline]
    #[must_use]
    pub fn min(self, other: Vec3) -> Vec3 {
        Vec3::new(
            self.x().min(other.x()),
            self.y().min(other.y()),
            self.z().min(other.z()),
        )
    }

    #[inline]
    #[must_use]
    pub fn max(self, other: Vec3) -> Vec3 {
        Vec3::new(
            self.x().max(other.x()),
            self.y().max(other.y()),
            self.z().max(other.z()),
        )
    }
}

// Implementing arithmetic operations for Vec3
impl Neg for Vec3 {
    type Output = Vec3;
    #[inline]
    fn neg(self) -> Vec3 {
        Vec3::new(-self.x(), -self.y(), -self.z())
    }
}

impl Add for Vec3 {
    type Output = Vec3;
    #[inline]
    fn add(mut self, other: Vec3) -> Vec3 {
        self.0[0] += other.x();
        self.0[1] += other.y();
        self.0[2] += other.z();
        self
    }
}

impl AddAssign for Vec3 {
    #[inline]
    fn add_assign(&mut self, other: Vec3) {
        self.0[0] += other.x();
        self.0[1] += other.y();
        self.0[2] += other.z();
    }
}

impl Sub for Vec3 {
    type Output = Vec3;
    #[inline]
    fn sub(mut self, other: Vec3) -> Vec3 {
        self.0[0] -= other.x();
        self.0[1] -= other.y();
        self.0[2] -= other.z();
        self
    }
}

impl SubAssign for Vec3 {
    #[inline]
    fn sub_assign(&mut self, other: Vec3) {
        self.0[0] -= other.x();
        self.0[1] -= other.y();
        self.0[2] -= other.z();
    }
}

impl Mul<f32> for Vec3 {
    type Output = Vec3;
    #[inline]
    fn mul(mut self, scalar: f32) -> Vec3 {
        self.0[0] *= scalar;
        self.0[1] *= scalar;
        self.0[2] *= scalar;
        self
    }
}

impl Mul<Vec3> for f32 {
    type Output = Vec3;
    #[inline]
    fn mul(self, mut other: Vec3) -> Vec3 {
        other.0[0] *= self;
        other.0[1] *= self;
        other.0[2] *= self;
        other
    }
}

impl MulAssign<f32> for Vec3 {
    #[inline]
    fn mul_assign(&mut self, scalar: f32) {
        self.0[0] *= scalar;
        self.0[1] *= scalar;
        self.0[2] *= scalar;
    }
}

impl Div<f32> for Vec3 {
    type Output = Vec3;
    #[inline]
    fn div(mut self, scalar: f32) -> Vec3 {
        self.0[0] /= scalar;
        self.0[1] /= scalar;
        self.0[2] /= scalar;
        self
    }
}

impl DivAssign<f32> for Vec3 {
    #[inline]
    fn div_assign(&mut self, scalar: f32) {
        self.0[0] /= scalar;
        self.0[1] /= scalar;
        self.0[2] /= scalar;
    }
}
