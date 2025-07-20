use cpu_rt_math::{Vec2, Vec3};

use crate::{
    Scene,
    ray::{Intersection, Ray},
};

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

impl Mesh {
    pub fn intersect(&self, ray: &Ray) -> Option<Intersection> {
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

                    let u = normal.x().atan2(normal.z()) / (2.0 * std::f32::consts::PI) + 0.5;
                    let v = normal.y() * 0.5 + 0.5;

                    Some(Intersection {
                        distance: t,
                        position: intersection_point,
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
    pub fn shade(&self, scene: &Scene, intersection: &Intersection) -> Vec3 {
        match self {
            Material::Diffuse { color } => {
                let diffuse_color =
                    0.75_f32 * *color + 0.25_f32 * checkerboard_pattern(intersection);

                // Calculate lighting contribution
                let light_color = scene.lights().iter().fold(Vec3::ZERO, |acc, light| {
                    // distance to the light
                    let mut light_direction = light.position - intersection.position;
                    let light_distance_squared = light_direction.dot(light_direction);
                    let light_distance = light_distance_squared.sqrt();
                    light_direction /= light_distance; // Normalize the direction

                    // Trace a new ray towards the light
                    let light_ray: Ray = Ray {
                        origin: intersection.position,
                        direction: light_direction,
                    };

                    let light_intensity = light_direction.dot(intersection.normal);
                    let light_intensity = if light_intensity > 0.0 {
                        // Check for shadows
                        let shadow = scene
                            .intersect_ray(&light_ray)
                            .map(|(intersection, _)| {
                                if intersection.distance < light_distance {
                                    0.0
                                } else {
                                    1.0
                                }
                            })
                            .unwrap_or(1.0);

                        shadow * light_intensity
                    } else {
                        0.0
                    };

                    light_intensity * light.color * light.power / light_distance_squared + acc
                });

                let ambient_color = Vec3::new(0.03, 0.03, 0.03); // Ambient light contribution

                diffuse_color.element_mul(light_color + ambient_color)
            }
        }
    }
}

fn checkerboard_pattern(intersection: &Intersection) -> Vec3 {
    let horizontal_checkerboard_index = (intersection.uv.x() * 10.0) as usize % 2;
    let vertical_checkerboard_index = (intersection.uv.y() * 10.0) as usize % 2;

    if ((horizontal_checkerboard_index + vertical_checkerboard_index) % 2) == 0 {
        Vec3::new(1.0, 1.0, 1.0) // White
    } else {
        Vec3::new(0.0, 0.0, 0.0) // Black
    }
}
