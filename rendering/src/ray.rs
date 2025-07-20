use cpu_rt_math::{Vec2, Vec3};

pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
}

#[derive(Debug, Clone)]
pub struct Intersection {
    pub distance: f32,
    pub position: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
}
