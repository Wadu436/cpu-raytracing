use cpu_rt_math::{Rgba, Vec3};

use crate::{
    Scene, Texture,
    ray::{Intersection, Ray, ShadedIntersection},
};

#[derive(Debug, Clone)]
pub enum Material {
    Diffuse { texture: Texture },
    BlinnPhong { texture: Texture, shininess: f32 },
    Mirror,
    Glass { ior: f32 },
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
                let light_color = light_color / std::f32::consts::PI; // Normalize the amount of reflected light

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
                                / (std::f32::consts::PI);

                        let specular = (shininess + 8.0) * specular / (8.0 * std::f32::consts::PI); // Normalize the specular contribution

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
                    + (ambient_light + diffuse_light / std::f32::consts::PI)
                        .element_mul(diffuse_color);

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

                let refracted_color = if k_r < 1.0 {
                    let bias = if outside { -0.001 } else { 0.001 };
                    let refracted_ray = Ray {
                        origin: intersection.position + bias * intersection.normal, // Offset to avoid self-intersection
                        direction: refract(intersection.ray.direction, intersection.normal, *ior),
                        recursion_depth: intersection.ray.recursion_depth + 1,
                    };

                    scene.cast_ray(&refracted_ray).color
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

                let color = reflection_color * k_r + refracted_color * (1.0 - k_r);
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
        1.0 // Total internal reflection
    } else {
        let cos_t = (1.0 - sin_t * sin_t).sqrt();
        let cos_i = cos_i.abs();
        let r_s = ((eta_i * cos_i - eta_t * cos_t) / (eta_i * cos_i + eta_t * cos_t)).powi(2);
        let r_p = ((eta_i * cos_t - eta_t * cos_i) / (eta_i * cos_t + eta_t * cos_i)).powi(2);
        (r_s + r_p) / 2.0 // Average of s and p polarization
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
        Vec3::ZERO // Total internal reflection
    } else {
        let cos_t = (1.0 - sin_t * sin_t).sqrt();
        (eta_i / eta_t) * incident_dir + (eta_i / eta_t * cos_i - cos_t) * n_refr
    }
}
