use cpu_rt_image::Surface;
use cpu_rt_math::{Vec2, Vec3, Vec4};

use crate::camera::Camera;

pub enum AntiAliasingMode {
    None,
    Two,
    RGSS, // https://blog.demofox.org/2015/04/23/4-rook-antialiasing-rgss/
}
const fn anti_aliasing_pattern(mode: AntiAliasingMode) -> &'static [(f32, f32)] {
    match mode {
        AntiAliasingMode::None => &[(0.0, 0.0)],
        AntiAliasingMode::Two => &[(-0.25, 0.25), (0.25, -0.25)],
        AntiAliasingMode::RGSS => &[
            (0.125, 0.375),
            (-0.375, 0.125),
            (0.375, -0.125),
            (-0.125, -0.375),
        ],
    }
}

const ANTI_ALIASING_MODE: AntiAliasingMode = AntiAliasingMode::None;
const ANTI_ALIASING_PATTERN: &[(f32, f32)] = anti_aliasing_pattern(ANTI_ALIASING_MODE);

pub struct Scene {
    objects: Vec<Object>,
}

impl Default for Scene {
    fn default() -> Self {
        Self::new()
    }
}

impl Scene {
    pub fn new() -> Self {
        Scene {
            objects: Vec::new(),
        }
    }

    pub fn add_object(&mut self, object: Object) {
        self.objects.push(object);
    }

    pub fn render(&self, camera: &Camera, surface: &mut Surface) -> Result<(), String> {
        // Iterate over each pixel in the surface
        for y in 0..surface.height() {
            for x in 0..surface.width() {
                let ndc_x = 2.0 * x as f32 / surface.width() as f32 - 1.0;
                let ndc_y = -2.0 * y as f32 / surface.height() as f32 + 1.0;

                // Apply anti-aliasing
                let color = ANTI_ALIASING_PATTERN
                    .iter()
                    .fold(Vec4::zero(), |acc, (dx, dy)| {
                        let adjusted_ndc_x = ndc_x + dx / surface.width() as f32;
                        let adjusted_ndc_y = ndc_y + dy / surface.height() as f32;

                        // Get the ray for the pixel
                        let ray = camera.get_ray(adjusted_ndc_x, adjusted_ndc_y);

                        // Check for intersection with objects in the scene
                        if let Some(color) = self.cast_ray(&ray) {
                            acc + Vec4::from_vec3(color, 1.0)
                        } else {
                            acc
                        }
                    })
                    / ANTI_ALIASING_PATTERN.len() as f32;

                let pixel_index = (y * surface.width() + x) as usize * 4;
                surface.pixels_mut()[pixel_index] = (255.0 * color.x) as u8; // R
                surface.pixels_mut()[pixel_index + 1] = (255.0 * color.y) as u8; // G
                surface.pixels_mut()[pixel_index + 2] = (255.0 * color.z) as u8; // B
                surface.pixels_mut()[pixel_index + 3] = 255; // A
            }
        }

        Ok(())
    }

    fn cast_ray(&self, ray: &Ray) -> Option<Vec3> {
        let mut closest_hit: Option<(f32, Vec3)> = None;

        for object in &self.objects {
            if let Some(intersection) = object.mesh.intersect(ray) {
                if intersection.distance < closest_hit.map(|hit| hit.0).unwrap_or(f32::INFINITY) {
                    closest_hit =
                        Some((intersection.distance, object.material.shade(&intersection)));
                }
            }
        }

        closest_hit.map(|hit| hit.1)
    }
}

pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
}

pub struct Object {
    pub mesh: Mesh,
    pub material: Material,
}

pub enum Mesh {
    Sphere { radius: f32, position: Vec3 },
}

pub enum Material {
    Diffuse { color: Vec3 },
}

struct Intersection {
    distance: f32,
    normal: Vec3,
    uv: Vec2,
}

impl Mesh {
    fn intersect(&self, ray: &Ray) -> Option<Intersection> {
        match self {
            Mesh::Sphere {
                radius, position, ..
            } => {
                // https://www.scratchapixel.com/lessons/3d-basic-rendering/minimal-ray-tracer-rendering-simple-shapes/ray-sphere-intersection.html

                // Analytic solution for ray-sphere intersection 58.3 ms ±   1.3 ms
                let l = ray.origin - *position;
                let b = -l.dot(ray.direction);
                let c = l.dot(l) - radius * radius;
                let discriminant = b.powi(2) - c; // will be NaN if negative
                if discriminant < 0.0 {
                    // The ray does not intersect the sphere
                    return None;
                }

                let t = b - discriminant.sqrt();

                if t > 0.0 {
                    // Calculate the intersection point and normal
                    let intersection_point = ray.origin + ray.direction * t;
                    let normal = (intersection_point - *position).normalize();

                    let u = normal.x.atan2(normal.z) / (2.0 * std::f32::consts::PI) + 0.5;
                    let v = normal.y * 0.5 + 0.5;

                    Some(Intersection {
                        distance: t,
                        normal,
                        uv: Vec2::new(u, v),
                    })
                } else {
                    None
                }
            }
        }
    }
}

impl Material {
    fn shade(&self, intersection: &Intersection) -> Vec3 {
        let checkerboard_pattern = |intersection: &Intersection| {
            let horizontal_checkerboard_index = (intersection.uv.x * 10.0) as usize % 2;
            let vertical_checkerboard_index = (intersection.uv.y * 10.0) as usize % 2;

            if ((horizontal_checkerboard_index + vertical_checkerboard_index) % 2) == 0 {
                Vec3::new(1.0, 1.0, 1.0) // White
            } else {
                Vec3::new(0.0, 0.0, 0.0) // Black
            }
        };

        match self {
            Material::Diffuse { color } => {
                0.75_f32 * *color + 0.25_f32 * checkerboard_pattern(intersection)
            }
        }
    }
}
