use cpu_rt_image::{Format, Surface};
use cpu_rt_math::Vec3;
use cpu_rt_rendering::{Camera, Material, Mesh, Object};

fn main() {
    let mut surface = Surface::new(1024, 1024);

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

    let scene = {
        let mut scene = cpu_rt_rendering::Scene::new();

        for (position, radius, color) in spheres {
            scene.add_object(Object {
                mesh: Mesh::Sphere { radius, position },
                material: Material::Diffuse { color },
            });
        }

        scene
    };

    // Find the middle of the spheres to set the camera direction
    let mut min_x = f32::MAX;
    let mut max_x = f32::MIN;
    let mut min_y = f32::MAX;
    let mut max_y = f32::MIN;
    let mut min_z = f32::MAX;
    let mut max_z = f32::MIN;

    for (position, _, _) in &spheres {
        min_x = min_x.min(position.x);
        max_x = max_x.max(position.x);
        min_y = min_y.min(position.y);
        max_y = max_y.max(position.y);
        min_z = min_z.min(position.z);
        max_z = max_z.max(position.z);
    }

    println!(
        "Spheres bounding box: x: [{}, {}], y: [{}, {}], z: [{}, {}]",
        min_x, max_x, min_y, max_y, min_z, max_z
    );

    let camera_target = Vec3::new(min_x + max_x, min_y + max_y, min_z + max_z) / 2.0;

    println!("Camera looking at: {:?}", camera_target);

    let camera = Camera::look_at(
        Vec3::new(0.0, 10.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        camera_target, // Look at the spheres
        35.0,
    );

    scene.render(&camera, &mut surface).unwrap();

    // for (i, pixel) in surface.pixels_mut().chunks_exact_mut(4).enumerate() {
    //     let x = (i % 256) as u8;
    //     let y = (i / 256) as u8;
    //     let alpha = (x as f32) * (x as f32) + (y as f32) * (y as f32);
    //     let alpha = (255 - alpha.sqrt().min(255.) as u8) / 2;
    //     // Set pixel color based on position
    //     pixel[0] = x; // Red
    //     pixel[1] = y; // Green
    //     pixel[2] = 255; // Blue
    //     pixel[3] = 128 + alpha; // Alpha
    //     pixel[3] = 255; // Alpha
    // }

    surface.save("./foo.png", Format::Png).unwrap();
    println!("Image saved successfully!");
}
