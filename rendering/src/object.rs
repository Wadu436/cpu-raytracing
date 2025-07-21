use core::f32;

use cpu_rt_math::{Rgba, Vec2, Vec3};

use crate::{
    Scene,
    ray::{Intersection, Ray, ShadedIntersection},
    texture::Texture,
};

pub struct Object {
    pub mesh: Mesh,
    pub material: Material,
}

pub enum Mesh {
    Sphere {
        radius: f32,
        position: Vec3,
    },
    Plane {
        origin: Vec3,
        x_dir: Vec3,
        y_dir: Vec3,
        width: f32,
        length: f32,
    },
}

pub enum Material {
    Diffuse { texture: Texture },
    BlinnPhong { texture: Texture, shininess: f32 },
}

impl Mesh {
    pub fn intersect(&self, ray: &Ray) -> Option<Intersection> {
        match self {
            Self::Sphere {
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
                        depth: t,
                        position: intersection_point,
                        normal,
                        uv: Vec2::new(u, v),
                        ray_direction: ray.direction,
                    })
                } else {
                    None
                }
            }

            Self::Plane {
                origin,
                x_dir,
                y_dir,
                width,
                length,
            } => {
                // Plane normal
                let plane_normal = x_dir.cross(*y_dir).normalize();

                let t = (*origin - ray.origin).dot(plane_normal) / ray.direction.dot(plane_normal);
                if t < 0.0 {
                    // The ray is pointing away from the plane
                    return None;
                }

                let intersection_point = ray.origin + ray.direction * t;

                // Find the coordinates in the plane
                let local_x = (intersection_point - *origin).dot(*x_dir);
                let local_y = (intersection_point - *origin).dot(*y_dir);

                if local_x.abs() > *width / 2.0 || local_y.abs() > *length / 2.0 {
                    // The intersection point is outside the plane bounds
                    return None;
                }

                let u = (local_x / *width + 0.5).clamp(0.0, 1.0);
                let v = (local_y / *length + 0.5).clamp(0.0, 1.0);

                // Check that the normal is facing the ray
                if ray.direction.dot(plane_normal) > 0.0 {
                    return None;
                }

                Some(Intersection {
                    depth: t,
                    position: intersection_point,
                    normal: plane_normal,
                    uv: Vec2::new(u, v),
                    ray_direction: ray.direction,
                })
            }
        }
    }

    pub fn center(&self) -> Vec3 {
        match self {
            Self::Sphere { position, .. } => *position,
            Self::Plane { origin, .. } => *origin,
        }
    }

    pub fn bounding_box(&self) -> (Vec3, Vec3) {
        match self {
            Self::Sphere { radius, position } => {
                let min = *position - Vec3::new(*radius, *radius, *radius);
                let max = *position + Vec3::new(*radius, *radius, *radius);
                (min, max)
            }
            Self::Plane {
                origin,
                width,
                length: height,
                ..
            } => {
                let half_width = *width / 2.0;
                let half_height = *height / 2.0;
                (
                    Vec3::new(
                        origin.x() - half_width,
                        origin.y() - half_height,
                        origin.z(),
                    ),
                    Vec3::new(
                        origin.x() + half_width,
                        origin.y() + half_height,
                        origin.z(),
                    ),
                )
            }
        }
    }
}

impl Material {
    pub fn shade(&self, scene: &Scene, intersection: &Intersection) -> ShadedIntersection {
        match self {
            Material::Diffuse { texture } => {
                let diffuse_color = texture.sample(intersection.uv);

                // Calculate lighting contribution
                let light_color = scene.lights().iter().fold(Vec3::ZERO, |acc, light| {
                    // distance to the light
                    let mut light_direction = light.position - intersection.position;
                    let light_distance_squared = light_direction.dot(light_direction);
                    let light_distance = light_distance_squared.sqrt();
                    light_direction /= light_distance; // Normalize the direction

                    let light_intensity = light_direction.dot(intersection.normal);

                    let light_intensity = if light_intensity > 0.0 {
                        // Trace a new ray towards the light
                        let light_ray: Ray = Ray {
                            origin: intersection.position + 0.001 * intersection.normal, // Offset to avoid self-intersection
                            direction: light_direction,
                        };

                        // Check for shadows
                        let shadow = scene
                            .intersect_ray(&light_ray)
                            .map(|(intersection, _)| {
                                if intersection.depth < light_distance {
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
                let light_color = light_color / f32::consts::PI; // Normalize the amount of reflected light

                let ambient_color = Vec3::new(0.03, 0.03, 0.03); // Ambient light contribution

                ShadedIntersection {
                    depth: intersection.depth,
                    normal: intersection.normal,
                    color: Rgba::from_vec3(
                        diffuse_color.element_mul(light_color + ambient_color),
                        1.0,
                    ),
                }
            }
            Material::BlinnPhong { texture, shininess } => {
                let diffuse_color = texture.sample(intersection.uv);

                // Calculate lighting contribution
                let (diffuse_light, specular_light) = scene.lights().iter().fold(
                    (Vec3::ZERO, Vec3::ZERO),
                    |(diffuse_acc, specular_acc), light| {
                        // distance to the light
                        let mut light_direction = light.position - intersection.position;
                        let light_distance_squared = light_direction.dot(light_direction);
                        let light_distance = light_distance_squared.sqrt();
                        light_direction /= light_distance; // Normalize the direction

                        let light_intensity = light_direction.dot(intersection.normal);

                        let diffuse = light_intensity * light.color * light.power
                            / (light_distance_squared * f32::consts::PI);

                        // Calculate the specular contribution
                        let half_vector =
                            (light_direction - intersection.ray_direction).normalize();
                        let specular_intensity = half_vector
                            .dot(intersection.normal)
                            .max(0.0)
                            .powf(*shininess);

                        let specular = specular_intensity * light.color * light.power
                            / (light_distance_squared * f32::consts::PI);

                        let specular = (shininess + 8.0) * specular / (8.0 * f32::consts::PI); // Normalize the specular contribution

                        let shadow = if light_intensity > 0.0 || specular_intensity > 0.0 {
                            // Trace a new ray towards the light
                            let light_ray: Ray = Ray {
                                origin: intersection.position + 0.001 * intersection.normal, // Offset to avoid self-intersection
                                direction: light_direction,
                            };

                            // Check for shadows
                            scene
                                .intersect_ray(&light_ray)
                                .map(|(intersection, _)| {
                                    if intersection.depth < light_distance {
                                        0.0
                                    } else {
                                        1.0
                                    }
                                })
                                .unwrap_or(1.0)
                        } else {
                            0.0
                        };

                        (
                            shadow * diffuse + diffuse_acc,
                            shadow * specular + specular_acc,
                        )
                    },
                );

                let ambient_light = Vec3::new(0.03, 0.03, 0.03); // Ambient light contribution

                let color =
                    specular_light + (ambient_light + diffuse_light).element_mul(diffuse_color);

                ShadedIntersection {
                    depth: intersection.depth,
                    normal: intersection.normal,
                    color: Rgba::from_vec3(color, 1.0),
                }
            }
        }
    }
}
