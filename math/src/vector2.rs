use std::ops::{Add, Div, Mul, Neg, Sub};

use crate::Vec3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec2([f32; 2]);

impl Vec2 {
    pub const ZERO: Self = Self::new(0.0, 0.0);
    pub const MIN: Self = Self::new(f32::MIN, f32::MIN);
    pub const MAX: Self = Self::new(f32::MAX, f32::MAX);
    pub const X: Self = Self::new(1.0, 0.0);
    pub const Y: Self = Self::new(0.0, 1.0);

    #[inline(always)]
    #[must_use]
    pub const fn new(x: f32, y: f32) -> Self {
        Vec2([x, y])
    }

    #[inline(always)]
    #[must_use]
    pub fn from_vec3(v: Vec3) -> Self {
        Vec2::new(v.x(), v.y())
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
    pub fn dot(&self, other: Vec2) -> f32 {
        self.x() * other.x() + self.y() * other.y()
    }

    #[inline]
    #[must_use]
    pub fn length(&self) -> f32 {
        (self.x() * self.x() + self.y() * self.y()).sqrt()
    }

    #[inline]
    #[must_use]
    pub fn normalize(&self) -> Vec2 {
        let len = self.length();
        if len > 0.0 {
            Vec2::new(self.x() / len, self.y() / len)
        } else {
            Vec2::new(0.0, 0.0)
        }
    }
}

// Implementing arithmetic operations for Vec3
impl Neg for Vec2 {
    type Output = Vec2;
    #[inline]
    fn neg(self) -> Vec2 {
        Vec2::new(-self.x(), -self.y())
    }
}

impl Sub for Vec2 {
    type Output = Vec2;
    #[inline]
    fn sub(self, other: Vec2) -> Vec2 {
        Vec2::new(self.x() - other.x(), self.y() - other.y())
    }
}

impl Add for Vec2 {
    type Output = Vec2;
    #[inline]
    fn add(self, other: Vec2) -> Vec2 {
        Vec2::new(self.x() + other.x(), self.y() + other.y())
    }
}

impl Mul<f32> for Vec2 {
    type Output = Vec2;
    #[inline]
    fn mul(self, scalar: f32) -> Vec2 {
        Vec2::new(scalar * self.x(), scalar * self.y())
    }
}

impl Mul<Vec2> for f32 {
    type Output = Vec2;
    #[inline]
    fn mul(self, other: Vec2) -> Vec2 {
        Vec2::new(self * other.x(), self * other.y())
    }
}

impl Div<f32> for Vec2 {
    type Output = Vec2;
    #[inline]
    fn div(self, scalar: f32) -> Vec2 {
        if scalar != 0.0 {
            Vec2::new(self.x() / scalar, self.y() / scalar)
        } else {
            panic!("Division by zero in Vec3 division");
        }
    }
}
