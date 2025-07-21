use std::io::Write;

use crate::Surface;

pub enum Format {
    Ppm, // Portable Pixmap Format
    Png,
}

impl Format {
    pub(crate) fn serialize(&self, surface: &Surface) -> Result<Vec<u8>, String> {
        use Format::*;

        match self {
            Ppm => serialize_ppm(surface),
            Png => serialize_png(surface),
        }
    }
}

fn serialize_ppm(surface: &Surface) -> Result<Vec<u8>, String> {
    let width = surface.width();
    let height = surface.height();
    let pixels = surface.pixels();

    let mut data = Vec::new();
    data.write_all(b"P6\n").unwrap(); // Writing to Vec<u8> cannot fail
    data.write_all(format!("{width} {height}\n255\n").as_bytes())
        .unwrap();

    for chunk in pixels.chunks_exact(4) {
        // Convert f32 to u8
        let r = (chunk[0].clamp(0.0, 1.0) * 255.0) as u8;
        let g = (chunk[1].clamp(0.0, 1.0) * 255.0) as u8;
        let b = (chunk[2].clamp(0.0, 1.0) * 255.0) as u8;
        data.write_all(&[r, g, b]).unwrap(); // Write only RGB channels, ignore alpha
    }
    data.write_all(b"\n").unwrap(); // End of PPM file

    Ok(data)
}

fn serialize_png(surface: &Surface) -> Result<Vec<u8>, String> {
    let mut output = Vec::new();
    let mut encoder =
        png::Encoder::new(&mut output, surface.width() as u32, surface.height() as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_source_gamma(png::ScaledFloat::new(1.0 / 2.2)); // 1.0 / 2.2, unscaled, but rounded
    encoder.set_compression(png::Compression::Fast);

    let mut writer = encoder.write_header().unwrap();
    let pixel_data = surface
        .pixels()
        .chunks_exact(4)
        .flat_map(|chunk| {
            // Convert f32 to u8
            let r = (chunk[0].clamp(0.0, 1.0) * 255.0) as u8;
            let g = (chunk[1].clamp(0.0, 1.0) * 255.0) as u8;
            let b = (chunk[2].clamp(0.0, 1.0) * 255.0) as u8;
            let a = (chunk[3].clamp(0.0, 1.0) * 255.0) as u8;
            [r, g, b, a]
        })
        .collect::<Vec<_>>();
    writer.write_image_data(&pixel_data).unwrap();

    writer.finish().unwrap();

    Ok(output)
}
