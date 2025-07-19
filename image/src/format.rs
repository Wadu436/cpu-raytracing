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
    data.write(b"P6\n").unwrap(); // Writing to Vec<u8> cannot fail
    data.write(format!("{} {}\n255\n", width, height).as_bytes())
        .unwrap();

    for chunk in pixels {
        if chunk.len() < 4 {
            return Err("Pixel data is incomplete".to_string());
        }
        data.write(&chunk[0..3]).unwrap(); // Write only RGB channels, ignore alpha
    }
    data.write(b"\n").unwrap(); // End of PPM file

    Ok(data)
}

fn serialize_png(_surface: &Surface) -> Result<Vec<u8>, String> {
    // Placeholder for PNG serialization logic
    Err("PNG format is not implemented yet".to_string())
}
