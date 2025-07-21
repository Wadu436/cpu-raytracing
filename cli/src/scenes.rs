use core::f32;

use cpu_rt_math::{Vec2, Vec3};
use cpu_rt_rendering::{
    Light, Material, Object, Scene, Texture,
    mesh::{self, Vertex},
};
use rand::{Rng, SeedableRng, rngs::SmallRng};

#[allow(dead_code)]
pub fn test_scene() -> Scene {
    let mut scene = Scene::new();

    // scene.add_object(Object {
    //     mesh: Mesh::Sphere {
    //         radius: 15.0,
    //         position: Vec3::new(1.0, 3.0, 10.0),
    //     },
    //     material: Material::Diffuse {
    //         texture: Texture::Solid {
    //             color: Vec3::new(0.8, 0.8, 0.8),
    //         },
    //     },
    // });

    scene.add_object(Object {
        mesh: mesh::triangle_mesh(
            vec![
                Vertex {
                    position: Vec3::new(-1.0, 0.0, -5.0),
                    uv: Vec2::new(0.0, 0.0),
                },
                Vertex {
                    position: Vec3::new(1.0, 0.0, -5.0),
                    uv: Vec2::new(1.0, 0.0),
                },
                Vertex {
                    position: Vec3::new(0.0, 1.0, -5.0),
                    uv: Vec2::new(0.5, 1.0),
                },
            ],
            vec![0, 1, 2],
        ),
        material: Material::BlinnPhong {
            texture: Texture::Checkerboard {
                color: Vec3::new(0.0, 0.8, 0.8),
            },
            shininess: 16.0,
        },
    });

    // scene.add_object(Object {
    //     mesh: mesh::sphere(Vec3::new(-1.5, 1.0, 0.0), 1.0),
    //     material: Material::BlinnPhong {
    //         texture: Texture::Checkerboard {
    //             color: Vec3::new(0.8, 0.8, 0.8),
    //         },
    //         shininess: 16.0,
    //     },
    // });

    // scene.add_object(Object {
    //     mesh: mesh::sphere(Vec3::new(1.5, 1.0, 0.0), 1.0),

    //     material: Material::Glass { ior: 1.3 },
    // });

    // scene.add_object(Object {
    //     mesh: mesh::plane(Vec3::ZERO, Vec3::X, -Vec3::Z, 10.0, 10.0),
    //     material: Material::BlinnPhong {
    //         texture: Texture::Checkerboard {
    //             color: Vec3::new(0.0, 0.8, 0.8),
    //         },
    //         shininess: 16.0,
    //     },
    // });

    // scene.add_object(Object {
    //     mesh: mesh::plane(Vec3::new(0.0, 0.0, -5.0), Vec3::X, Vec3::Y, 10.0, 10.0),
    //     material: Material::Mirror,
    // });

    scene.add_light(Light::Directional {
        direction: Vec3::new(0.0, -1.0, -0.0).normalize(),
        color: Vec3::new(1.0, 1.0, 1.0),
        power: 0.1,
    });

    scene.add_light(Light::Point {
        position: Vec3::new(2.0, 4.0, 1.0),
        color: Vec3::new(0.9, 0.4, 0.35),
        power: 20.0,
    });

    // scene.add_light(Light::Point {
    //     position: Vec3::new(-2.0, 4.0, -1.5),
    //     color: Vec3::new(0.3, 0.3, 0.95),
    //     power: 7.5,
    // });
    scene.add_light(Light::Cone {
        position: Vec3::new(-2.0, 4.0, -1.5),
        color: Vec3::new(0.3, 0.3, 0.95),
        power: 7.5,
        direction: (Vec3::new(0.0, 1.0, 0.0) - Vec3::new(-2.0, 4.0, -1.5)).normalize(),
        angle: f32::consts::FRAC_PI_4,
    });

    scene
}

#[allow(dead_code)]
pub fn one_ball() -> Scene {
    let mut scene = Scene::new();

    scene.add_object(Object {
        mesh: mesh::sphere(Vec3::new(-1.5, 1.0, 0.0), 1.0),
        material: Material::BlinnPhong {
            texture: Texture::Checkerboard {
                color: Vec3::new(0.8, 0.8, 0.8),
            },
            shininess: 16.0,
        },
    });

    scene.add_object(Object {
        mesh: mesh::sphere(Vec3::new(1.5, 1.0, 0.0), 1.0),

        material: Material::Glass { ior: 1.3 },
    });

    scene.add_object(Object {
        mesh: mesh::plane(Vec3::ZERO, Vec3::X, -Vec3::Z, 10.0, 10.0),
        material: Material::BlinnPhong {
            texture: Texture::Checkerboard {
                color: Vec3::new(0.0, 0.8, 0.8),
            },
            shininess: 16.0,
        },
    });

    scene.add_object(Object {
        mesh: mesh::plane(Vec3::new(0.0, 0.0, -5.0), Vec3::X, Vec3::Y, 10.0, 10.0),
        material: Material::Mirror,
    });

    scene.add_light(Light::Directional {
        direction: Vec3::new(0.0, -1.0, -0.0).normalize(),
        color: Vec3::new(1.0, 1.0, 1.0),
        power: 0.1,
    });

    scene.add_light(Light::Point {
        position: Vec3::new(2.0, 4.0, 1.0),
        color: Vec3::new(0.9, 0.4, 0.35),
        power: 20.0,
    });

    scene.add_light(Light::Point {
        position: Vec3::new(-3.0, 5.0, -1.5),
        color: Vec3::new(0.3, 0.3, 0.95),
        power: 7.5,
    });
    scene.add_light(Light::Cone {
        position: Vec3::new(-2.0, 4.0, -1.5),
        color: Vec3::new(0.3, 0.3, 0.95),
        power: 7.5,
        direction: (Vec3::new(0.0, 1.0, 0.0) - Vec3::new(-2.0, 4.0, -1.5)).normalize(),
        angle: f32::consts::FRAC_PI_4,
    });

    scene
}

#[allow(dead_code)]
pub fn balls() -> Scene {
    let spheres = [
        (Vec3::new(-4.0, -3.5, -16.0), 1.8, Vec3::new(0.1, 0.6, 0.2)),
        (Vec3::new(-2.0, -2.5, -14.0), 1.2, Vec3::new(0.8, 0.1, 0.3)),
        (Vec3::new(1.0, -3.0, -15.0), 1.6, Vec3::new(0.2, 0.4, 0.9)),
        (Vec3::new(4.0, -3.0, -17.0), 1.5, Vec3::new(0.9, 0.6, 0.1)),
        (Vec3::new(6.0, -1.5, -19.0), 1.0, Vec3::new(0.5, 0.2, 0.8)),
        (Vec3::new(-6.5, -2.0, -18.0), 1.3, Vec3::new(0.3, 0.9, 0.7)),
        (Vec3::new(-5.0, 1.0, -14.5), 1.0, Vec3::new(0.9, 0.4, 0.1)),
        (Vec3::new(-2.5, 1.5, -13.5), 0.9, Vec3::new(0.1, 0.3, 0.9)),
        (Vec3::new(0.0, 1.0, -13.0), 1.4, Vec3::new(0.8, 0.2, 0.7)),
        (Vec3::new(2.5, 2.0, -14.0), 1.1, Vec3::new(0.1, 0.8, 0.5)),
        (Vec3::new(5.5, 1.5, -16.0), 1.0, Vec3::new(0.3, 0.7, 0.9)),
        (Vec3::new(-4.0, 4.0, -13.0), 0.8, Vec3::new(0.6, 0.4, 0.2)),
        (Vec3::new(-1.5, 4.5, -12.5), 1.0, Vec3::new(0.7, 0.1, 0.9)),
        (Vec3::new(1.0, 4.0, -12.0), 0.9, Vec3::new(0.4, 0.6, 0.8)),
        (Vec3::new(3.5, 4.2, -13.0), 1.2, Vec3::new(0.9, 0.9, 0.1)),
        (Vec3::new(6.0, 3.0, -15.0), 1.0, Vec3::new(0.2, 0.7, 0.2)),
        (Vec3::new(-2.0, 6.0, -12.0), 0.8, Vec3::new(0.5, 0.5, 1.0)),
        (Vec3::new(1.0, 6.5, -12.5), 1.1, Vec3::new(1.0, 0.4, 0.3)),
        (Vec3::new(4.0, 6.0, -13.5), 0.9, Vec3::new(0.2, 1.0, 0.6)),
        (Vec3::new(0.0, 8.0, -12.0), 1.3, Vec3::new(0.3, 0.3, 0.3)),
    ];

    let mut scene = cpu_rt_rendering::Scene::new();

    for (position, radius, color) in spheres {
        scene.add_object(Object {
            mesh: mesh::sphere(position + Vec3::new(0.0, -5.0, 10.0), radius),
            material: Material::Diffuse {
                texture: Texture::Checkerboard { color },
            },
        });
    }

    scene.add_light(Light::Point {
        position: Vec3::new(-15.0, 30.0, 0.0),
        color: Vec3::new(0.5, 0.5, 0.9),
        power: 600.0,
    });

    scene.add_light(Light::Point {
        position: Vec3::new(15.0, 30.0, 0.0),
        color: Vec3::new(0.9, 0.5, 0.5),
        power: 600.0,
    });

    scene
}

#[allow(dead_code)]
pub fn random_balls() -> Scene {
    let mut scene = cpu_rt_rendering::Scene::new();

    let mut rng = SmallRng::seed_from_u64(0);

    let mut spheres = vec![];

    for _ in 0..100 {
        let (position, radius) = loop {
            let position = Vec3::new(
                rng.random::<f32>() * 30.0 - 15.0,
                rng.random::<f32>() * 15.0 - 10.0,
                rng.random::<f32>() * 25.0 - 30.0,
            );
            let radius = rng.random::<f32>() * 1.5 + 0.5;

            // Check if the sphere overlaps with existing spheres
            if spheres.iter().all(|(pos, r)| {
                let dist = (position - *pos).length();
                dist >= *r + radius
            }) {
                break (position, radius);
            }
        };

        let color = Vec3::new(
            rng.random::<f32>(),
            rng.random::<f32>(),
            rng.random::<f32>(),
        );

        let material_seed = rng.random::<f32>();

        let material = if material_seed < 0.75 {
            Material::BlinnPhong {
                texture: Texture::Checkerboard { color },
                shininess: rng.random::<f32>() * 32.0 + 8.0,
            }
        } else {
            Material::Glass { ior: 1.5 }
        };

        scene.add_object(Object {
            mesh: mesh::sphere(position, radius),
            material,
        });

        spheres.push((position, radius));
    }

    scene.add_light(Light::Directional {
        direction: Vec3::new(0.0, -1.0, 0.0).normalize(),
        color: Vec3::new(1.0, 1.0, 1.0),
        power: 2.0,
    });

    scene
}
