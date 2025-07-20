use crate::format::Format;

/** RGBA Surface */
pub struct Surface {
    width: u32,
    height: u32,
    pixels: Vec<f32>,
}

impl Surface {
    pub fn new(width: u32, height: u32) -> Self {
        let pixels = vec![0.0; (width * height * 4) as usize]; // 4 bytes per pixel for RGBA
        Surface {
            width,
            height,
            pixels,
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn pixels(&self) -> &[f32] {
        &self.pixels
    }

    pub fn pixels_mut(&mut self) -> &mut [f32] {
        &mut self.pixels
    }

    // Save the file as a
    pub fn save(&self, path: &str, format: Format) -> Result<(), String> {
        use std::fs::File;
        use std::io::Write;

        let serialized_data = format.serialize(self)?;

        let path = std::path::Path::new(path);
        let prefix = path.parent().unwrap();
        std::fs::create_dir_all(prefix).unwrap();

        let mut file = File::create(path).map_err(|e| e.to_string())?;
        file.write_all(&serialized_data)
            .map_err(|e| e.to_string())?;
        file.flush().map_err(|e| e.to_string())?;

        Ok(())
    }
}
