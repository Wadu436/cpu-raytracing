use cpu_rt_math::Vec3;

use crate::ray::{Intersection, Ray};

mod plane;
mod sphere;
mod triangle_mesh;

pub use triangle_mesh::Vertex;

#[derive(Debug, Clone)]
pub enum Mesh {
    Sphere(sphere::Sphere),
    Plane(plane::Plane),
    TriangleMesh(triangle_mesh::TriangleMesh),
}
impl Mesh {
    pub fn intersect(&self, ray: &Ray) -> Option<Intersection> {
        match self {
            Self::Sphere(sphere) => sphere.intersect(ray),
            Self::Plane(plane) => plane.intersect(ray),
            Self::TriangleMesh(mesh) => mesh.intersect(ray),
        }
    }

    pub fn center(&self) -> Vec3 {
        match self {
            Self::Sphere(sphere) => sphere.center(),
            Self::Plane(plane) => plane.center(),
            Self::TriangleMesh(mesh) => mesh.center(),
        }
    }

    pub fn bounding_box(&self) -> (Vec3, Vec3) {
        match self {
            Self::Sphere(sphere) => sphere.bounding_box(),
            Self::Plane(plane) => plane.bounding_box(),
            Self::TriangleMesh(mesh) => mesh.bounding_box(),
        }
    }
}

pub fn plane(origin: Vec3, x_dir: Vec3, y_dir: Vec3, width: f32, length: f32) -> Mesh {
    Mesh::Plane(plane::Plane {
        origin,
        x_dir,
        y_dir,
        width,
        length,
    })
}

pub fn sphere(origin: Vec3, radius: f32) -> Mesh {
    Mesh::Sphere(sphere::Sphere { origin, radius })
}

pub fn triangle_mesh(vertices: Vec<Vertex>, indices: Vec<u32>) -> Mesh {
    Mesh::TriangleMesh(triangle_mesh::TriangleMesh::new(vertices, indices))
}
