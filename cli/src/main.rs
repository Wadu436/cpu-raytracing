use cpu_rt_image::{Format, Surface};
use cpu_rt_math::Vec3;
use cpu_rt_rendering::{AntiAliasingMode, Camera, RenderOptions};

mod scenes;

fn main() {
    // let mut surface = Surface::new(1280, 720);
    let mut surface = Surface::new(1920, 1080);

    let scene = scenes::one_ball();
    // let scene = scenes::balls();

    let camera = Camera::look_at(
        Vec3::new(0.0, 5.0, 10.0),
        Vec3::new(0.0, 0.0, 0.0), // Look at the spheres
        Vec3::Y,
        surface.width() as f32 / surface.height() as f32,
        50.0,
    );

    scene
        .render(
            &camera,
            &mut surface,
            RenderOptions::new().anti_aliasing_mode(AntiAliasingMode::Four), // .render_normals(true),
        )
        .unwrap();

    surface.save("./renders/foo.png", Format::Png).unwrap();
    // surface.save("./renders/foo.ppm", Format::Ppm).unwrap();
}
