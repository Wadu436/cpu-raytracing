use std::ops::{Add, Div, Mul, Neg, Sub};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec2([f32; 2]);

impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self {
        Vec2([x, y])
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
    pub fn dot(&self, other: Vec2) -> f32 {
        self.x() * other.x() + self.y() * other.y()
    }

    #[inline]
    pub fn length(&self) -> f32 {
        (self.x() * self.x() + self.y() * self.y()).sqrt()
    }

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
