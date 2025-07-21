use cpu_rt_math::{Vec2, Vec3};

use crate::ray::{Intersection, Ray};

#[derive(Debug, Clone)]
pub struct Sphere {
    pub(crate) origin: Vec3,
    pub(crate) radius: f32,
}

impl Sphere {
    pub fn center(&self) -> Vec3 {
        self.origin
    }

    pub fn bounding_box(&self) -> (Vec3, Vec3) {
        let min = self.origin - Vec3::new(self.radius, self.radius, self.radius);
        let max = self.origin + Vec3::new(self.radius, self.radius, self.radius);
        (min, max)
    }

    pub fn intersect(&self, ray: &Ray) -> Option<Intersection> {
        // https://www.scratchapixel.com/lessons/3d-basic-rendering/minimal-ray-tracer-rendering-simple-shapes/ray-sphere-intersection.html

        // Analytic solution for ray-sphere intersection 58.3 ms ±   1.3 ms
        let l = ray.origin - self.origin;
        let b = -l.dot(ray.direction);
        let c = l.dot(l) - self.radius * self.radius;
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
        let normal = (intersection_point - self.origin).normalize();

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
}
