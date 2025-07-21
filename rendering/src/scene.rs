use cpu_rt_image::Surface;
use cpu_rt_math::{Rgba, Vec2, Vec3};
use rayon::prelude::*;

use crate::{
    Object,
    camera::Camera,
    light::Light,
    ray::{Intersection, Ray, ShadedIntersection},
};

pub enum AntiAliasingMode {
    None,
    Two,
    Four,  // https://blog.demofox.org/2015/04/23/4-rook-antialiasing-rgss/
    Eight, // https://en.wikipedia.org/wiki/Eight_queens_puzzle
}
fn anti_aliasing_pattern(mode: AntiAliasingMode) -> Vec<Vec2> {
    match mode {
        AntiAliasingMode::None => vec![Vec2::ZERO],
        AntiAliasingMode::Two => vec![Vec2::new(-0.5, -0.5) * 0.5, Vec2::new(0.5, 0.5) * 0.5],
        AntiAliasingMode::Four => vec![
            Vec2::new(0.25, 0.75) * 0.5,
            Vec2::new(-0.25, -0.75) * 0.5,
            Vec2::new(0.75, -0.25) * 0.5,
            Vec2::new(-0.75, 0.25) * 0.5,
        ],
        AntiAliasingMode::Eight => vec![
            Vec2::new(0.375, -0.875) * 0.5,
            Vec2::new(-0.125, -0.625) * 0.5,
            Vec2::new(0.625, -0.375) * 0.5,
            Vec2::new(-0.875, -0.125) * 0.5,
            Vec2::new(0.875, 0.125) * 0.5,
            Vec2::new(-0.625, 0.375) * 0.5,
            Vec2::new(0.125, 0.625) * 0.5,
            Vec2::new(-0.375, 0.875) * 0.5,
        ],
    }
}

pub struct RenderOptions {
    anti_aliasing_mode: AntiAliasingMode,
    render_depth: bool,
    render_normals: bool,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOptions {
    pub fn new() -> Self {
        Self {
            anti_aliasing_mode: AntiAliasingMode::None,
            render_depth: false,
            render_normals: false,
        }
    }

    pub fn anti_aliasing_mode(mut self, mode: AntiAliasingMode) -> Self {
        self.anti_aliasing_mode = mode;
        self
    }

    pub fn render_depth(mut self, render: bool) -> Self {
        self.render_normals = false; // Disable normals if depth is rendered
        self.render_depth = render;
        self
    }

    pub fn render_normals(mut self, render: bool) -> Self {
        self.render_depth = false; // Disable depth if normals are rendered
        self.render_normals = render;
        self
    }
}

pub struct Scene {
    objects: Vec<Object>,
    lights: Vec<Light>,
    pub(crate) background_color: Rgba,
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
            background_color: Rgba::BLACK, // Default background color
        }
    }

    pub fn add_object(&mut self, object: Object) {
        self.objects.push(object);
    }

    pub fn add_light(&mut self, light: Light) {
        self.lights.push(light);
    }

    pub fn with_background_color(mut self, color: Rgba) -> Self {
        self.background_color = color;
        self
    }

    pub fn objects(&self) -> &[Object] {
        &self.objects
    }

    pub fn lights(&self) -> &[Light] {
        &self.lights
    }

    pub fn render(
        &self,
        camera: &Camera,
        surface: &mut Surface,
        options: RenderOptions,
    ) -> Result<(), String> {
        let aa_pattern = anti_aliasing_pattern(options.anti_aliasing_mode);

        // Iterate over each pixel in the surface
        let width = surface.width();
        let height = surface.height();

        surface
            .pixels_mut()
            .par_chunks_exact_mut(4)
            .enumerate()
            .for_each(|(index, pixel)| {
                let y = index / width;
                let x = index % width;

                // Convert pixel coordinates to NDC (Normalized Device Coordinates)
                let ndc_x = 2.0 * x as f32 / width as f32 - 1.0;
                let ndc_y = -2.0 * y as f32 / height as f32 + 1.0;

                // Apply anti-aliasing
                let color = aa_pattern.iter().fold(Rgba::ZERO, |acc, offset| {
                    let adjusted_ndc_x = ndc_x + offset.x() / width as f32;
                    let adjusted_ndc_y = ndc_y + offset.y() / height as f32;

                    // Get the ray for the pixel
                    let ray = camera.get_ray(adjusted_ndc_x, adjusted_ndc_y);

                    // Check for intersection with objects in the scene
                    let shaded = self.cast_ray(&ray);

                    if options.render_depth {
                        // Use depth as color
                        if shaded.depth < 0.0 {
                            return acc; // Skip if depth is negative (no intersection)
                        }
                        let depth_color = Rgba::splat(shaded.depth).with_a(1.0);
                        acc + depth_color
                    } else if options.render_normals {
                        // Use normal as color
                        let normal_color = Rgba::from_vec3(shaded.normal, 1.0);
                        acc + normal_color
                    } else {
                        // Use shaded color
                        acc + shaded.color
                    }
                }) / aa_pattern.len() as f32;

                pixel[0] = color.r();
                pixel[1] = color.g();
                pixel[2] = color.b();
                pixel[3] = color.a();
            });

        // If we're rendering depth or normals, we need to re-map the depth values to colors
        if options.render_depth {
            let min_depth = surface
                .pixels()
                .chunks_exact(4)
                .fold(f32::INFINITY, |min, chunk| {
                    if chunk[0] > 0.0 {
                        chunk[0].min(min)
                    } else {
                        min
                    }
                })
                * 1.05;
            let max_depth =
                surface
                    .pixels()
                    .chunks_exact(4)
                    .fold(f32::NEG_INFINITY, |max, chunk| {
                        if chunk[0] > 0.0 {
                            chunk[0].max(max)
                        } else {
                            max
                        }
                    })
                    * 1.05;

            for pixel in surface.pixels_mut().chunks_exact_mut(4) {
                let depth = pixel[0]; // Assuming depth is stored in the red channel
                let normalized_depth = 1.0 - (depth - min_depth) / (max_depth - min_depth);
                let color = Rgba::splat(normalized_depth);
                pixel[0] = color.r() * pixel[3];
                pixel[1] = color.g() * pixel[3];
                pixel[2] = color.b() * pixel[3];
                pixel[3] = 1.0 // Keep alpha as 1.0
            }
        }

        Ok(())
    }

    pub(crate) fn intersect_ray(&self, ray: &Ray) -> Option<(Intersection, &Object)> {
        if ray.recursion_depth > 10 {
            return None; // Limit recursion depth to avoid infinite loops
        }

        let mut closest_intersection: Option<(Intersection, &Object)> = None;

        for object in &self.objects {
            if let Some(intersection) = object.mesh.intersect(ray) {
                if intersection.depth
                    < closest_intersection
                        .as_ref()
                        .map(|(intersection, _)| intersection.depth)
                        .unwrap_or(f32::INFINITY)
                {
                    closest_intersection = Some((intersection, object));
                }
            }
        }

        closest_intersection
    }

    // Intersect + shade the ray
    pub(crate) fn cast_ray(&self, ray: &Ray) -> ShadedIntersection {
        self.intersect_ray(ray)
            .map(|(intersection, object)| object.material.shade(self, &intersection))
            .unwrap_or(ShadedIntersection {
                depth: -1.0,
                color: self.background_color,
                normal: Vec3::ZERO,
            })
    }
}
