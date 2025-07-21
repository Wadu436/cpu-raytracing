use cpu_rt_math::{Vec2, Vec3};

#[derive(Debug, Clone)]
pub enum Texture {
    Solid { color: Vec3 },
    Checkerboard { color: Vec3 },
}

impl Texture {
    pub fn sample(&self, uv: Vec2) -> Vec3 {
        match self {
            Texture::Solid { color } => *color,
            Texture::Checkerboard { color } => {
                let checkerboard_color =
                    if (((uv.x() * 10.0) as usize % 2 + (uv.y() * 10.0) as usize % 2) % 2) == 0 {
                        Vec3::new(1.0, 1.0, 1.0) // White
                    } else {
                        Vec3::new(0.0, 0.0, 0.0) // Black
                    };

                *color * 0.75 + checkerboard_color * 0.25
            }
        }
    }
}
