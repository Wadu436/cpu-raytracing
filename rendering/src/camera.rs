use cpu_rt_math::Vec3;

use crate::ray::Ray;

// Takes NDC coordinates and converts them to world space rays
pub struct Camera {
    position: Vec3,
    view: Vec3,
    up: Vec3,
    right: Vec3,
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

        let scale_x = (horizontal_fov.to_radians() * 0.5).tan();
        let scale_y = scale_x / aspect_ratio;

        Camera {
            position,
            view: view.normalize(),
            up: up.normalize() * scale_y,
            right: right.normalize() * scale_x,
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

        Camera::new(position, view, up, aspect_ratio, horizontal_fov)
    }

    // performance: we lose a lot of time to the .normalize() call here. (~90% of the runtime)
    pub fn get_ray(&self, ndc_x: f32, ndc_y: f32) -> Ray {
        let direction = self.view + ndc_x * self.right + ndc_y * self.up;

        Ray {
            origin: self.position,
            direction: direction.normalize(),
            recursion_depth: 0,
        }
    }
}
