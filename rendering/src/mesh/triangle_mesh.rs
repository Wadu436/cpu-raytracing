use cpu_rt_math::{Vec2, Vec3};

use crate::ray::{Intersection, Ray};

#[derive(Debug, Clone)]
pub struct TriangleMesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    center: Vec3,
    bounding_box: (Vec3, Vec3),
}

#[derive(Debug, Clone)]
pub struct Vertex {
    pub position: Vec3,
    pub uv: Vec2,
}

impl TriangleMesh {
    pub fn new(vertices: Vec<Vertex>, indices: Vec<u32>) -> Self {
        Self {
            vertices,
            indices,
            center: Vec3::ZERO,
            bounding_box: (Vec3::ZERO, Vec3::ZERO),
        }
    }

    pub fn intersect(&self, ray: &Ray) -> Option<Intersection> {
        // Implement triangle mesh intersection logic here
        // This is a placeholder for the actual implementation

        self.indices
            .chunks_exact(3)
            .fold(None, |closest_intersection, indices| {
                let closest_intersection_depth = closest_intersection
                    .as_ref()
                    .map_or(f32::INFINITY, |intersection| intersection.depth);

                let v0 = &self.vertices[indices[0] as usize];
                let v1 = &self.vertices[indices[1] as usize];
                let v2 = &self.vertices[indices[2] as usize];

                let e1 = v1.position - v0.position;
                let e2 = v2.position - v0.position;

                let ray_cross_e2 = ray.direction.cross(e2);
                let determinant = e1.dot(ray_cross_e2);

                if determinant > -f32::EPSILON && determinant < f32::EPSILON {
                    return closest_intersection; // This ray is parallel to this triangle.
                }

                let inv_det = 1.0 / determinant;
                let s = ray.origin - v0.position;
                let u = inv_det * s.dot(ray_cross_e2);

                if !(0.0..=1.0).contains(&u) {
                    return closest_intersection; // The intersection is outside the triangle bounds
                }

                let s_cross_e1 = s.cross(e1);
                let v = inv_det * ray.direction.dot(s_cross_e1);
                if v < 0.0 || u + v > 1.0 {
                    return closest_intersection; // The intersection is outside the triangle bounds
                }

                let t = inv_det * e2.dot(s_cross_e1);

                if t < 0.0 || t >= closest_intersection_depth {
                    return closest_intersection; // The intersection is behind the ray origin or not closer than the closest intersection
                }

                let w = 1.0 - u - v;

                if t > f32::EPSILON {
                    let intersection_point = ray.origin + ray.direction * t;
                    let normal = e1.cross(e2).normalize();

                    let tex_uv = w * v0.uv + u * v1.uv + v * v2.uv;

                    Some(Intersection {
                        depth: t,
                        position: intersection_point,
                        normal,
                        uv: tex_uv,
                        ray: ray.clone(),
                    })
                } else {
                    closest_intersection // The intersection is behind the ray origin
                }
            })
    }

    pub fn center(&self) -> Vec3 {
        // Calculate the center of the triangle mesh
        self.center // Placeholder
    }

    pub fn bounding_box(&self) -> (Vec3, Vec3) {
        // Calculate the bounding box of the triangle mesh
        self.bounding_box // Placeholder
    }
}

#[cfg(test)]
mod tests {
    use cpu_rt_math::{Vec2, Vec3};

    use crate::{
        mesh::triangle_mesh::{TriangleMesh, Vertex},
        ray::Ray,
    };

    #[test]
    fn test_triangle_mesh_intersection() {
        let ray = Ray {
            origin: Vec3::new(1.0, 1.0, 0.0),
            direction: Vec3::new(0.0, 0.0, -1.0).normalize(),
            recursion_depth: 0,
        };

        let triangle = TriangleMesh {
            vertices: vec![
                Vertex {
                    position: Vec3::new(0.0, 0.0, -1.0),
                    uv: Vec2::new(0.0, 0.0),
                },
                Vertex {
                    position: Vec3::new(2.0, 0.0, -1.0),
                    uv: Vec2::new(1.0, 0.0),
                },
                Vertex {
                    position: Vec3::new(0.0, 2.0, -1.0),
                    uv: Vec2::new(0.0, 1.0),
                },
            ],
            indices: vec![0, 1, 2],
            center: Vec3::ZERO,
            bounding_box: (Vec3::ZERO, Vec3::ZERO),
        };

        let intersection = triangle.intersect(&ray);

        assert!(intersection.is_some());
        let intersection = intersection.unwrap();
        assert_eq!(intersection.depth, 1.0);
        assert_eq!(intersection.position, Vec3::new(1.0, 1.0, -1.0));
        assert_eq!(intersection.normal, Vec3::new(0.0, 0.0, 1.0));
        assert_eq!(intersection.uv, Vec2::new(0.5, 0.5));
    }
}
