use cpu_rt_image::Surface;
use cpu_rt_math::{Vec2, Vec3};

pub struct Scene {
    objects: Vec<Object>,
}

pub struct Camera {
    position: Vec3,
    direction: Vec3,
    up: Vec3,
    right: Vec3,
    fov: f32, // Field of view in degrees
}

impl Camera {
    pub fn look_at(position: Vec3, up: Vec3, target: Vec3, fov: f32) -> Self {
        let direction = (target - position).normalize();
        let right = direction.cross(up).normalize();
        let up = right.cross(direction).normalize();

        Camera {
            position,
            direction,
            up,
            right,
            fov,
        }
    }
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
        // Initialize the camera
        let aspect_ratio = surface.width() as f32 / surface.height() as f32;
        let tan_fov = (camera.fov.to_radians() / 2.0).tan();
        // Iterate over each pixel in the surface

        for y in 0..surface.height() {
            for x in 0..surface.width() {
                // Calculate the ray direction for the pixel
                let pixel_ndc_x = (x as f32 + 0.5) / surface.width() as f32;
                let pixel_ndc_y = (y as f32 + 0.5) / surface.height() as f32;

                let pixel_screen_x = (2.0 * pixel_ndc_x - 1.0) * aspect_ratio * tan_fov;
                let pixel_screen_y = (1.0 - 2.0 * pixel_ndc_y) * tan_fov;

                let ray_direction =
                    (camera.right * pixel_screen_x + camera.up * pixel_screen_y + camera.direction)
                        .normalize();
                let ray = Ray {
                    origin: camera.position,
                    direction: ray_direction,
                };

                // Check for intersection with objects in the scene
                if let Some(color) = self.cast_ray(&ray) {
                    // For simplicity, we color the pixel based on the distance
                    let pixel_index = (y * surface.width() + x) as usize * 4;
                    surface.pixels_mut()[pixel_index] = (255.0 * color.x) as u8; // R
                    surface.pixels_mut()[pixel_index + 1] = (255.0 * color.y) as u8; // G
                    surface.pixels_mut()[pixel_index + 2] = (255.0 * color.z) as u8; // B
                    surface.pixels_mut()[pixel_index + 3] = 255; // A
                } else {
                    // If no intersection, set the pixel to black
                    let pixel_index = (y * surface.width() + x) as usize * 4;
                    surface.pixels_mut()[pixel_index] = 0; // R
                    surface.pixels_mut()[pixel_index + 1] = 0; // G
                    surface.pixels_mut()[pixel_index + 2] = 0; // B
                    surface.pixels_mut()[pixel_index + 3] = 255; // A
                }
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

struct Ray {
    origin: Vec3,
    direction: Vec3,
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
