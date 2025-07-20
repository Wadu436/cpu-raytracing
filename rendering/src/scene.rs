use cpu_rt_image::Surface;
use cpu_rt_math::{Rgba, Vec3};

use crate::{
    Object,
    camera::Camera,
    light::Light,
    ray::{Intersection, Ray},
};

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

const ANTI_ALIASING_MODE: AntiAliasingMode = AntiAliasingMode::RGSS;
const ANTI_ALIASING_PATTERN: &[(f32, f32)] = anti_aliasing_pattern(ANTI_ALIASING_MODE);

pub struct Scene {
    objects: Vec<Object>,
    lights: Vec<Light>,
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
            lights: Vec::new(),
        }
    }

    pub fn add_object(&mut self, object: Object) {
        self.objects.push(object);
    }

    pub fn add_light(&mut self, light: Light) {
        self.lights.push(light);
    }

    pub fn objects(&self) -> &[Object] {
        &self.objects
    }

    pub fn lights(&self) -> &[Light] {
        &self.lights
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
                    .fold(Rgba::ZERO, |acc, (dx, dy)| {
                        let adjusted_ndc_x = ndc_x + dx / surface.width() as f32;
                        let adjusted_ndc_y = ndc_y + dy / surface.height() as f32;

                        // Get the ray for the pixel
                        let ray = camera.get_ray(adjusted_ndc_x, adjusted_ndc_y);

                        // Check for intersection with objects in the scene
                        if let Some(color) = self.cast_ray(&ray) {
                            acc + Rgba::from_vec3(color, 1.0)
                        } else {
                            acc
                        }
                    })
                    / ANTI_ALIASING_PATTERN.len() as f32;

                let color = color.clamp(0.0, 1.0);

                let pixel_index = (y * surface.width() + x) as usize * 4;
                surface.pixels_mut()[pixel_index] = (255.0 * color.r()) as u8; // R
                surface.pixels_mut()[pixel_index + 1] = (255.0 * color.g()) as u8; // G
                surface.pixels_mut()[pixel_index + 2] = (255.0 * color.b()) as u8; // B
                surface.pixels_mut()[pixel_index + 3] = (255.0 * color.a()) as u8; // B
            }
        }

        Ok(())
    }

    pub(crate) fn intersect_ray(&self, ray: &Ray) -> Option<(Intersection, &Object)> {
        let mut closest_intersection: Option<(Intersection, &Object)> = None;

        for object in &self.objects {
            if let Some(intersection) = object.mesh.intersect(ray) {
                if intersection.distance
                    < closest_intersection
                        .as_ref()
                        .map(|(intersection, _)| intersection.distance)
                        .unwrap_or(f32::INFINITY)
                {
                    closest_intersection = Some((intersection, object));
                }
            }
        }

        closest_intersection
    }

    // Intersect + shade the ray
    pub(crate) fn cast_ray(&self, ray: &Ray) -> Option<Vec3> {
        self.intersect_ray(ray)
            .map(|(intersection, object)| object.material.shade(self, &intersection))
    }
}
