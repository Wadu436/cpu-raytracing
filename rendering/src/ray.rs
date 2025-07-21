use cpu_rt_math::{Rgba, Vec2, Vec3};

pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
}

#[derive(Debug, Clone)]
pub struct Intersection {
    pub depth: f32,
    pub position: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
    pub ray_direction: Vec3,
}

#[derive(Debug, Clone)]
pub struct ShadedIntersection {
    pub depth: f32,
    pub color: Rgba,
    pub normal: Vec3,
}
