#[derive(Debug, Clone)]
pub enum Light {
    Point {
        position: cpu_rt_math::Vec3,
        color: cpu_rt_math::Vec3,
        power: f32,
    },
    Directional {
        direction: cpu_rt_math::Vec3,
        color: cpu_rt_math::Vec3,
        power: f32,
    },
    Cone {
        position: cpu_rt_math::Vec3,
        direction: cpu_rt_math::Vec3,
        angle: f32, // Angle in radians
        color: cpu_rt_math::Vec3,
        power: f32,
    },
}

pub struct LightParameters {
    pub direction: cpu_rt_math::Vec3,
    pub power: f32,
    pub distance: f32,
    pub color: cpu_rt_math::Vec3,
}

impl Light {
    pub fn calculate_parameters(&self, position: cpu_rt_math::Vec3) -> LightParameters {
        match self {
            Light::Point {
                position: light_pos,
                color,
                power,
            } => {
                let direction = (*light_pos - position).normalize();
                let distance_sq = (*light_pos - position).length_squared();
                LightParameters {
                    direction,
                    color: *color,
                    power: *power / distance_sq,
                    distance: distance_sq.sqrt(),
                }
            }
            Light::Directional {
                direction,
                color,
                power,
            } => LightParameters {
                direction: -*direction,
                color: *color,
                power: *power,
                distance: f32::INFINITY, // Directional lights are considered infinitely far away
            },
            Light::Cone {
                position: light_pos,
                direction,
                angle,
                color,
                power,
            } => {
                // TODO: Implement cone light parameters
                let light_direction = (*light_pos - position).normalize();
                let distance_sq = (*light_pos - position).length_squared();

                let angle_from_main_direction = (-light_direction).dot(*direction).acos();

                let light_power = if angle_from_main_direction < *angle {
                    *power / distance_sq
                } else {
                    0.0 // No power if outside the cone angle
                };

                LightParameters {
                    direction: light_direction,
                    color: *color,
                    power: light_power,
                    distance: distance_sq.sqrt(),
                }
            }
        }
    }
}
