use cpu_rt_math::{Vec2, Vec3};

use crate::ray::{Intersection, Ray};

#[derive(Debug, Clone)]
pub struct Plane {
    pub(crate) origin: Vec3,
    pub(crate) x_dir: Vec3,
    pub(crate) y_dir: Vec3,
    pub(crate) width: f32,
    pub(crate) length: f32,
}

impl Plane {
    pub fn center(&self) -> Vec3 {
        self.origin
    }

    pub fn bounding_box(&self) -> (Vec3, Vec3) {
        let half_width = self.width / 2.0;
        let half_length = self.length / 2.0;
        (
            self.origin - self.x_dir * half_width - self.y_dir * half_length,
            self.origin + self.x_dir * half_width + self.y_dir * half_length,
        )
    }

    pub fn intersect(&self, ray: &Ray) -> Option<Intersection> {
        // Plane normal
        let plane_normal = self.x_dir.cross(self.y_dir).normalize();

        let t = (self.origin - ray.origin).dot(plane_normal) / ray.direction.dot(plane_normal);
        if t < 0.0 {
            // The ray is pointing away from the plane
            return None;
        }

        let intersection_point = ray.origin + ray.direction * t;

        // Find the coordinates in the plane
        let local_x = (intersection_point - self.origin).dot(self.x_dir);
        let local_y = (intersection_point - self.origin).dot(self.y_dir);

        if local_x.abs() > self.width / 2.0 || local_y.abs() > self.length / 2.0 {
            // The intersection point is outside the plane bounds
            return None;
        }

        let u = (local_x / self.width + 0.5).clamp(0.0, 1.0);
        let v = (local_y / self.length + 0.5).clamp(0.0, 1.0);

        Some(Intersection {
            depth: t,
            position: intersection_point,
            normal: plane_normal,
            uv: Vec2::new(u, v),
            ray: ray.clone(),
        })
    }
}
