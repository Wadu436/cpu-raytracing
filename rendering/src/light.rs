#[derive(Debug, Clone)]
pub struct Light {
    pub position: cpu_rt_math::Vec3,
    pub color: cpu_rt_math::Vec3,
    pub power: f32,
}
