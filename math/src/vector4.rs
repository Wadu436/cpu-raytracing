use std::ops::{Add, Div, Mul, Neg, Sub};

use crate::Vec3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec4([f32; 4]);

impl Vec4 {
    #[inline]
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Vec4([x, y, z, w])
    }

    #[inline]
    pub fn x(&self) -> f32 {
        self.0[0]
    }
    #[inline]
    pub fn y(&self) -> f32 {
        self.0[1]
    }
    #[inline]
    pub fn z(&self) -> f32 {
        self.0[2]
    }
    #[inline]
    pub fn w(&self) -> f32 {
        self.0[3]
    }

    #[inline]
    pub fn zero() -> Self {
        Vec4::new(0.0, 0.0, 0.0, 0.0)
    }

    #[inline]
    pub fn from_vec3(v: Vec3, w: f32) -> Self {
        Vec4::new(v.x(), v.y(), v.z(), w)
    }

    #[inline]
    pub fn unit_x() -> Self {
        Vec4::new(1.0, 0.0, 0.0, 0.0)
    }
    #[inline]
    pub fn unit_y() -> Self {
        Vec4::new(0.0, 1.0, 0.0, 0.0)
    }
    #[inline]
    pub fn unit_z() -> Self {
        Vec4::new(0.0, 0.0, 1.0, 0.0)
    }
    #[inline]
    pub fn unit_w() -> Self {
        Vec4::new(0.0, 0.0, 0.0, 1.0)
    }

    #[inline]
    pub fn dot(&self, other: Vec4) -> f32 {
        self.x() * other.x() + self.y() * other.y() + self.z() * other.z() + self.w() * other.w()
    }

    #[inline]
    pub fn cross(&self, other: Vec4) -> f32 {
        self.x() * other.x() + self.y() * other.y() + self.z() * other.z() + self.w() * other.w()
    }

    #[inline]
    pub fn length(&self) -> f32 {
        (self.x() * self.x() + self.y() * self.y() + self.z() * self.z() + self.w() * self.w())
            .sqrt()
    }

    #[inline]
    pub fn normalize(&self) -> Vec4 {
        let len = self.length();
        if len > 0.0 {
            Vec4::new(
                self.x() / len,
                self.y() / len,
                self.z() / len,
                self.w() / len,
            )
        } else {
            Vec4::zero()
        }
    }

    // Hadamard product (element-wise multiplication)
    #[inline]
    pub fn hadamard(&self, other: Vec4) -> Vec4 {
        Vec4::new(
            self.x() * other.x(),
            self.y() * other.y(),
            self.z() * other.z(),
            self.w() * other.w(),
        )
    }
}

// Implementing arithmetic operations for Vec4
impl Neg for Vec4 {
    type Output = Vec4;
    #[inline]
    fn neg(self) -> Vec4 {
        Vec4::new(-self.x(), -self.y(), -self.z(), -self.w())
    }
}

impl Sub for Vec4 {
    type Output = Vec4;
    #[inline]
    fn sub(self, other: Vec4) -> Vec4 {
        Vec4::new(
            self.x() - other.x(),
            self.y() - other.y(),
            self.z() - other.z(),
            self.w() - other.w(),
        )
    }
}

impl Add for Vec4 {
    type Output = Vec4;
    #[inline]
    fn add(self, other: Vec4) -> Vec4 {
        Vec4::new(
            self.x() + other.x(),
            self.y() + other.y(),
            self.z() + other.z(),
            self.w() + other.w(),
        )
    }
}

impl Mul<f32> for Vec4 {
    type Output = Vec4;
    #[inline]
    fn mul(self, scalar: f32) -> Vec4 {
        Vec4::new(
            self.x() * scalar,
            self.y() * scalar,
            self.z() * scalar,
            self.w() * scalar,
        )
    }
}

impl Mul<Vec4> for f32 {
    type Output = Vec4;
    #[inline]
    fn mul(self, other: Vec4) -> Vec4 {
        other * self
    }
}

impl Div<f32> for Vec4 {
    type Output = Vec4;
    #[inline]
    fn div(self, scalar: f32) -> Vec4 {
        if scalar != 0.0 {
            Vec4::new(
                self.x() / scalar,
                self.y() / scalar,
                self.z() / scalar,
                self.w() / scalar,
            )
        } else {
            panic!("Division by zero in Vec4 division");
        }
    }
}
