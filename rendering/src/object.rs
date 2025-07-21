use core::f32;

use cpu_rt_math::{Rgba, Vec2, Vec3};

use crate::{
    Scene, object,
    ray::{Intersection, Ray, ShadedIntersection},
    texture::Texture,
};

#[derive(Debug, Clone)]
pub struct Object {
    pub mesh: Mesh,
    pub material: Material,
}
#[derive(Debug, Clone)]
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

#[derive(Debug, Clone)]
pub enum Material {
    Diffuse { texture: Texture },
    BlinnPhong { texture: Texture, shininess: f32 },
    Mirror,
    Glass { ior: f32 },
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
                let discriminant = b.powi(2) - c;
                if discriminant < 0.0 {
                    // The ray does not intersect the sphere
                    return None;
                }

                let t1 = b - discriminant.sqrt();
                let t2 = b + discriminant.sqrt();

                let t = if t1 > 0.0 && t2 > 0.0 {
                    t1.min(t2)
                } else if t1 > 0.0 {
                    t1
                } else if t2 > 0.0 {
                    t2
                } else {
                    return None; // Both intersections are behind the ray origin
                };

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
                    ray: ray.clone(),
                })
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

                Some(Intersection {
                    depth: t,
                    position: intersection_point,
                    normal: plane_normal,
                    uv: Vec2::new(u, v),
                    ray: ray.clone(),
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

#[cfg(test)]
mod tests {
    use crate::{Light, light};

    use super::*;

    #[test]
    fn test_internal_sphere_intersection() {
        let ray = Ray {
            origin: Vec3::new(0.0, 0.0, 0.0),
            direction: Vec3::new(1.0, 0.0, 0.0),
            recursion_depth: 0,
        };
        let sphere = Mesh::Sphere {
            radius: 5.0,
            position: Vec3::new(0.0, 0.0, 0.0),
        };
        let intersection = sphere.intersect(&ray);
        assert!(intersection.is_some());
        let intersection = intersection.unwrap();
        assert_eq!(intersection.depth, 5.0);
    }

    #[test]
    fn test_internal_sphere_refraction() {
        let mut scene = Scene::new();

        let glass_sphere = Object {
            mesh: Mesh::Sphere {
                radius: 1.0,
                position: Vec3::new(0.0, 0.0, 0.0),
            },
            material: Material::Glass { ior: 1.5 },
        };

        let solid_sphere = Object {
            mesh: Mesh::Sphere {
                radius: 1.0,
                position: Vec3::new(3.0, 0.0, 0.0),
            },
            material: Material::Diffuse {
                texture: Texture::Solid {
                    color: Vec3::new(1.0, 0.0, 0.0),
                },
            },
        };

        let light = Light::Directional {
            direction: Vec3::new(1.0, 0.0, 0.0),
            color: Vec3::new(1.0, 1.0, 1.0),
            power: 1.0,
        };

        scene.add_object(glass_sphere.clone());
        scene.add_object(solid_sphere);
        scene.add_light(light);

        let ray = Ray {
            origin: Vec3::new(0.0, 0.0, 0.0),
            direction: Vec3::new(1.0, 0.0, 0.0),
            recursion_depth: 0,
        };

        let intersection = glass_sphere.mesh.intersect(&ray);
        assert!(intersection.is_some());

        let intersection = intersection.unwrap();
        let shaded = glass_sphere.material.shade(&scene, &intersection);
        assert!(shaded.color.r() > 0.0 || shaded.color.g() > 0.0 || shaded.color.b() > 0.0);
        assert!(shaded.color.a() == 1.0);
    }
}

impl Material {
    pub fn shade(&self, scene: &Scene, intersection: &Intersection) -> ShadedIntersection {
        match self {
            Material::Diffuse { texture } => {
                let diffuse_color = texture.sample(intersection.uv);

                // Calculate lighting contribution
                let light_color = scene.lights().iter().fold(Vec3::ZERO, |acc, light| {
                    let light_parameters = light.calculate_parameters(intersection.position);

                    let light_intensity = light_parameters.direction.dot(intersection.normal);
                    let light_intensity = if light_intensity > 0.0 {
                        // Trace a new ray towards the light
                        let light_ray: Ray = Ray {
                            origin: intersection.position + 0.001 * intersection.normal, // Offset to avoid self-intersection
                            direction: light_parameters.direction,
                            recursion_depth: intersection.ray.recursion_depth + 1,
                        };

                        // Check for shadows
                        let shadow = scene
                            .intersect_ray(&light_ray)
                            .map(|(intersection, object)| {
                                if intersection.depth < light_parameters.distance {
                                    match object.material {
                                        Material::Glass { .. } => {
                                            1.0 // Glass materials don't cast shadows
                                        }
                                        _ => 0.0,
                                    }
                                } else {
                                    1.0
                                }
                            })
                            .unwrap_or(1.0);

                        shadow * light_intensity
                    } else {
                        0.0
                    };

                    light_intensity * light_parameters.color * light_parameters.power + acc
                });
                let light_color = light_color / f32::consts::PI; // Normalize the amount of reflected light

                let ambient_light = 0.1 * scene.background_color;
                let ambient_light =
                    Vec3::new(ambient_light.r(), ambient_light.g(), ambient_light.b());

                ShadedIntersection {
                    depth: intersection.depth,
                    normal: intersection.normal,
                    color: Rgba::from_vec3(
                        diffuse_color.element_mul(light_color + ambient_light),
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
                        let light_parameters = light.calculate_parameters(intersection.position);

                        let light_intensity = light_parameters.direction.dot(intersection.normal);

                        let diffuse =
                            light_intensity * light_parameters.color * light_parameters.power;

                        // Calculate the specular contribution
                        let half_vector =
                            (light_parameters.direction - intersection.ray.direction).normalize();
                        let specular_intensity = half_vector
                            .dot(intersection.normal)
                            .max(0.0)
                            .powf(*shininess);

                        let specular =
                            specular_intensity * light_parameters.color * light_parameters.power
                                / (f32::consts::PI);

                        let specular = (shininess + 8.0) * specular / (8.0 * f32::consts::PI); // Normalize the specular contribution

                        let shadow = if light_intensity > 0.0 || specular_intensity > 0.0 {
                            // Trace a new ray towards the light
                            let light_ray: Ray = Ray {
                                origin: intersection.position + 0.001 * intersection.normal, // Offset to avoid self-intersection
                                direction: light_parameters.direction,
                                recursion_depth: intersection.ray.recursion_depth + 1,
                            };

                            scene
                                .intersect_ray(&light_ray)
                                .map(|(intersection, object)| {
                                    if intersection.depth < light_parameters.distance {
                                        match object.material {
                                            Material::Glass { .. } => {
                                                1.0 // Glass materials don't cast shadows
                                            }
                                            _ => 0.0,
                                        }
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

                let ambient_light = 0.1 * scene.background_color;
                let ambient_light =
                    Vec3::new(ambient_light.r(), ambient_light.g(), ambient_light.b());

                let color = specular_light
                    + (ambient_light + diffuse_light / f32::consts::PI).element_mul(diffuse_color);

                ShadedIntersection {
                    depth: intersection.depth,
                    normal: intersection.normal,
                    color: Rgba::from_vec3(color, 1.0),
                }
            }
            Material::Mirror => {
                let reflected_ray = Ray {
                    origin: intersection.position + 0.001 * intersection.normal, // Offset to avoid self-intersection
                    direction: reflect(intersection.ray.direction, intersection.normal),
                    recursion_depth: intersection.ray.recursion_depth + 1,
                };

                let reflection_color = (scene.cast_ray(&reflected_ray).color * 0.8).with_a(1.0);

                ShadedIntersection {
                    depth: intersection.depth,
                    normal: intersection.normal,
                    color: reflection_color,
                }
            }
            Material::Glass { ior } => {
                // Calculate the reflectance
                let k_r = fresnel(intersection.ray.direction, intersection.normal, *ior);
                let outside = intersection.ray.direction.dot(intersection.normal) < 0.0;

                let refraction_color = if k_r < 1.0 {
                    let bias = if outside { -0.001 } else { 0.001 };
                    let refracted_ray = Ray {
                        origin: intersection.position + bias * intersection.normal, // Offset to avoid self-intersection
                        direction: refract(intersection.ray.direction, intersection.normal, *ior),
                        recursion_depth: intersection.ray.recursion_depth + 1,
                    };

                    let refracted_color = scene.cast_ray(&refracted_ray).color;

                    refracted_color
                } else {
                    // not needed, total internal reflection
                    Rgba::BLACK
                };

                let reflected_ray = Ray {
                    origin: intersection.position + 0.001 * intersection.normal, // Offset to avoid self-intersection
                    direction: reflect(intersection.ray.direction, intersection.normal),
                    recursion_depth: intersection.ray.recursion_depth + 1,
                };

                let reflection_color = scene.cast_ray(&reflected_ray).color * 0.8;

                let color = reflection_color * k_r + refraction_color * (1.0 - k_r);
                // let color = refraction_color;

                ShadedIntersection {
                    depth: intersection.depth,
                    normal: intersection.normal,
                    color: color.with_a(1.0),
                }
            } // _ => {
              //     // For other materials, we can return a default color or handle them as needed.
              //     ShadedIntersection {
              //         depth: intersection.depth,
              //         normal: intersection.normal,
              //         color: Rgba::WHITE.with_a(1.0),
              //     }
              // }
        }
    }
}

fn reflect(incident_dir: Vec3, normal_dir: Vec3) -> Vec3 {
    incident_dir - 2.0 * incident_dir.dot(normal_dir) * normal_dir
}

fn fresnel(incident_dir: Vec3, normal_dir: Vec3, ior: f32) -> f32 {
    let cos_i = incident_dir.dot(normal_dir);
    let mut eta_i = 1.0;
    let mut eta_t = ior;

    if cos_i > 0.0 {
        std::mem::swap(&mut eta_i, &mut eta_t);
    }

    let sin_t = eta_i / eta_t * (1.0 - cos_i * cos_i).sqrt();

    if sin_t >= 1.0 {
        return 1.0; // Total internal reflection
    } else {
        let cos_t = (1.0 - sin_t * sin_t).sqrt();
        let cos_i = cos_i.abs();
        let r_s = ((eta_i * cos_i - eta_t * cos_t) / (eta_i * cos_i + eta_t * cos_t)).powi(2);
        let r_p = ((eta_i * cos_t - eta_t * cos_i) / (eta_i * cos_t + eta_t * cos_i)).powi(2);
        return (r_s + r_p) / 2.0; // Average of s and p polarization
    }
}

fn refract(incident_dir: Vec3, normal_dir: Vec3, ior: f32) -> Vec3 {
    let mut n_refr = normal_dir;
    let mut cos_i = incident_dir.dot(n_refr);
    let mut eta_i = 1.0;
    let mut eta_t = ior;

    if cos_i < 0.0 {
        // we are outside the surface, we want cos(theta) to be positive
        cos_i = -cos_i; // Ensure cos_i is positive
    } else {
        // we are inside the surface, cos(theta) is already positive but reverse normal direction
        n_refr = -n_refr;
        std::mem::swap(&mut eta_i, &mut eta_t);
    }

    let sin_t = eta_i / eta_t * (1.0 - cos_i * cos_i).sqrt();

    if sin_t >= 1.0 {
        return Vec3::ZERO; // Total internal reflection
    } else {
        let cos_t = (1.0 - sin_t * sin_t).sqrt();
        return (eta_i / eta_t) * incident_dir + (eta_i / eta_t * cos_i - cos_t) * n_refr;
    }
}
