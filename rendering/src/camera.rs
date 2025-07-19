use cpu_rt_math::Vec3;

use crate::scene::Ray;

// Takes NDC coordinates and converts them to world space rays
pub struct Camera {
    position: Vec3,
    view: Vec3,
    up: Vec3,
    right: Vec3,
    aspect_ratio: f32,
    horizontal_fov: f32, // in radians
}

impl Camera {
    pub fn new(
        position: Vec3,
        view: Vec3,
        up: Vec3,
        aspect_ratio: f32,
        horizontal_fov: f32, // in degrees
    ) -> Self {
        let right = view.cross(up).normalize();
        let up = right.cross(view).normalize();

        Camera {
            position,
            view: view.normalize(),
            up: up.normalize(),
            right,
            aspect_ratio,
            horizontal_fov: horizontal_fov.to_radians(),
        }
    }

    pub fn look_at(
        position: Vec3,
        target: Vec3,
        up: Vec3,
        aspect_ratio: f32,
        horizontal_fov: f32, // in degrees
    ) -> Self {
        let view = (target - position).normalize();
        let right = view.cross(up).normalize();
        let up = right.cross(view).normalize();

        Camera {
            position,
            view,
            up,
            right,
            aspect_ratio,
            horizontal_fov: horizontal_fov.to_radians(),
        }
    }

    pub fn get_ray(&self, ndc_x: f32, ndc_y: f32) -> Ray {
        let scale_x = (self.horizontal_fov / 2.0).tan();
        let scale_y = scale_x / self.aspect_ratio;

        let ray_origin = self.position;
        let ray_direction = self.view + scale_x * ndc_x * self.right + scale_y * ndc_y * self.up;

        Ray {
            origin: ray_origin,
            direction: ray_direction.normalize(),
        }
    }
}
