use cpu_rt_image::{Format, Surface};

fn main() {
    let mut surface = Surface::new(256, 256);

    for (i, pixel) in surface.pixels_mut().enumerate() {
        let x = (i % 256) as u8;
        let y = (i / 256) as u8;
        // Set pixel color based on position
        pixel[0] = x; // Red
        pixel[1] = y; // Green
        pixel[2] = 255; // Blue
        pixel[3] = 255; // Alpha
    }

    surface.save("./foo.ppm", Format::Ppm).unwrap();
    println!("Image saved successfully!");
}
