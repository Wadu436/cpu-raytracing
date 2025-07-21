use cpu_rt_image::{Format, Surface};
use cpu_rt_math::{Rgba, Vec3};
use cpu_rt_rendering::{AntiAliasingMode, Camera, RenderOptions};

mod scenes;

const TEST_SCENE: bool = false;

fn main() {
    let mut surface = Surface::new(1280, 720);
    // let mut surface = Surface::new(1920, 1080);

    let background_color = (Rgba::new(0.4, 0.7, 0.95, 1.0) * 1.0).with_a(1.0);

    let (scene, camera) = if TEST_SCENE {
        let scene = scenes::test_scene();
        let camera = Camera::look_at(
            Vec3::new(0.33, 0.33, 0.0),
            Vec3::new(0.33, 0.33, -1.0), // Look at the spheres
            Vec3::Y,
            surface.width() as f32 / surface.height() as f32,
            50.0,
        );

        (scene, camera)
    } else {
        let scene = scenes::one_ball();
        // let scene = scenes::balls();
        // let scene = scenes::random_balls();

        let camera = Camera::look_at(
            Vec3::new(1.0, 3.0, 10.0),
            Vec3::new(0.0, 0.0, 0.0), // Look at the spheres
            Vec3::Y,
            surface.width() as f32 / surface.height() as f32,
            50.0,
        );

        (scene, camera)
    };

    let scene = scene.with_background_color(background_color);

    scene
        .render(
            &camera,
            &mut surface,
            RenderOptions::new().anti_aliasing_mode(AntiAliasingMode::None), // .render_normals(true),
        )
        .unwrap();

    surface.save("./renders/foo.png", Format::Png).unwrap();
    // surface.save("./renders/foo.ppm", Format::Ppm).unwrap();
}
