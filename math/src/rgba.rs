use std::ops::{Add, Div, Mul, Neg, Sub};

use crate::Vec3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgba([f32; 4]);

impl Rgba {
    pub const ZERO: Self = Self::splat(0.0);
    pub const WHITE: Self = Self::new(1.0, 1.0, 1.0, 1.0);
    pub const BLACK: Self = Self::new(0.0, 0.0, 0.0, 1.0);
    pub const RED: Self = Self::new(1.0, 0.0, 0.0, 1.0);
    pub const GREEN: Self = Self::new(0.0, 1.0, 0.0, 1.0);
    pub const BLUE: Self = Self::new(0.0, 0.0, 1.0, 1.0);
    pub const INFINITY: Self =
        Self::new(f32::INFINITY, f32::INFINITY, f32::INFINITY, f32::INFINITY);

    #[inline]
    #[must_use]
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Rgba([x, y, z, w])
    }

    #[inline]
    #[must_use]
    pub const fn splat(value: f32) -> Self {
        Rgba([value, value, value, value])
    }

    pub const fn with_r(mut self, r: f32) -> Self {
        self.0[0] = r;
        self
    }
    pub const fn with_g(mut self, g: f32) -> Self {
        self.0[1] = g;
        self
    }
    pub const fn with_b(mut self, b: f32) -> Self {
        self.0[2] = b;
        self
    }
    pub const fn with_a(mut self, a: f32) -> Self {
        self.0[3] = a;
        self
    }

    #[inline]
    #[must_use]
    pub fn r(&self) -> f32 {
        self.0[0]
    }
    #[inline]
    #[must_use]
    pub fn g(&self) -> f32 {
        self.0[1]
    }
    #[inline]
    #[must_use]
    pub fn b(&self) -> f32 {
        self.0[2]
    }
    #[inline]
    #[must_use]
    pub fn a(&self) -> f32 {
        self.0[3]
    }

    #[inline]
    #[must_use]
    pub fn from_vec3(v: Vec3, w: f32) -> Self {
        Rgba::new(v.x(), v.y(), v.z(), w)
    }

    #[inline]
    #[must_use]
    pub fn clamp(&self, min: f32, max: f32) -> Rgba {
        Rgba::new(
            self.r().clamp(min, max),
            self.g().clamp(min, max),
            self.b().clamp(min, max),
            self.a().clamp(min, max),
        )
    }
}

// Implementing arithmetic operations for Rgba
impl Neg for Rgba {
    type Output = Rgba;
    #[inline]
    fn neg(self) -> Rgba {
        Rgba::new(-self.r(), -self.g(), -self.b(), -self.a())
    }
}

impl Sub for Rgba {
    type Output = Rgba;
    #[inline]
    fn sub(self, other: Rgba) -> Rgba {
        Rgba::new(
            self.r() - other.r(),
            self.g() - other.g(),
            self.b() - other.b(),
            self.a() - other.a(),
        )
    }
}

impl Add for Rgba {
    type Output = Rgba;
    #[inline]
    fn add(self, other: Rgba) -> Rgba {
        Rgba::new(
            self.r() + other.r(),
            self.g() + other.g(),
            self.b() + other.b(),
            self.a() + other.a(),
        )
    }
}

impl Mul<f32> for Rgba {
    type Output = Rgba;
    #[inline]
    fn mul(self, scalar: f32) -> Rgba {
        Rgba::new(
            self.r() * scalar,
            self.g() * scalar,
            self.b() * scalar,
            self.a() * scalar,
        )
    }
}

impl Mul<Rgba> for f32 {
    type Output = Rgba;
    #[inline]
    fn mul(self, other: Rgba) -> Rgba {
        other * self
    }
}

impl Mul<Rgba> for Rgba {
    type Output = Rgba;
    #[inline]
    fn mul(self, other: Rgba) -> Rgba {
        Rgba::new(
            self.r() * other.r(),
            self.g() * other.g(),
            self.b() * other.b(),
            self.a() * other.a(),
        )
    }
}

impl Div<f32> for Rgba {
    type Output = Rgba;
    #[inline]
    fn div(self, scalar: f32) -> Rgba {
        if scalar != 0.0 {
            Rgba::new(
                self.r() / scalar,
                self.g() / scalar,
                self.b() / scalar,
                self.a() / scalar,
            )
        } else {
            panic!("Division by zero in Rgba division");
        }
    }
}
