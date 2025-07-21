use crate::{Material, mesh::Mesh};

#[derive(Debug, Clone)]
pub struct Object {
    pub mesh: Mesh,
    pub material: Material,
}

#[cfg(test)]
mod tests {
    use cpu_rt_math::Vec3;

    use crate::{Light, Scene, Texture, mesh, ray::Ray};

    use super::*;

    #[test]
    fn test_internal_sphere_intersection() {
        let ray = Ray {
            origin: Vec3::new(0.0, 0.0, 0.0),
            direction: Vec3::new(1.0, 0.0, 0.0),
            recursion_depth: 0,
        };
        let sphere = mesh::sphere(Vec3::new(0.0, 0.0, 0.0), 5.0);

        let intersection = sphere.intersect(&ray);
        assert!(intersection.is_some());
        let intersection = intersection.unwrap();
        assert_eq!(intersection.depth, 5.0);
    }

    #[test]
    fn test_internal_sphere_refraction() {
        let mut scene = Scene::new();

        let glass_sphere = Object {
            mesh: mesh::sphere(Vec3::new(0.0, 0.0, 0.0), 1.0),
            material: Material::Glass { ior: 1.5 },
        };

        let solid_sphere = Object {
            mesh: mesh::sphere(Vec3::new(3.0, 0.0, 0.0), 1.0),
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
