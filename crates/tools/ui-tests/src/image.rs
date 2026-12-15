/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:28.602421
+ Revised: 	2026/12/15 09:38:17.042469
*/

//! Captured pixels, and PNG reading and writing for baselines.

use std::path::Path;

#[derive(Clone)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    /// Top-down rows of RGBA.
    pub rgba: Vec<u8>,
}

/// A rectangle in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    pub fn center(&self) -> (i32, i32) {
        ((self.x + self.width / 2) as i32, (self.y + self.height / 2) as i32)
    }

    pub fn area(&self) -> u32 {
        self.width * self.height
    }
}

impl Image {
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 3] {
        let at = ((y * self.width + x) * 4) as usize;
        [self.rgba[at], self.rgba[at + 1], self.rgba[at + 2]]
    }

    /// The part of the image inside `area`, clipped to the image.
    pub fn crop(&self, area: Rect) -> Image {
        let (right, bottom) = ((area.x + area.width).min(self.width), (area.y + area.height).min(self.height));
        let (left, top) = (area.x.min(right), area.y.min(bottom));
        let mut rgba = Vec::with_capacity(((right - left) * (bottom - top) * 4) as usize);
        for y in top..bottom {
            let start = ((y * self.width + left) * 4) as usize;
            rgba.extend_from_slice(&self.rgba[start..start + ((right - left) * 4) as usize]);
        }
        Image { width: right - left, height: bottom - top, rgba }
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;
        }
        let file = std::fs::File::create(path).map_err(|error| error.to_string())?;
        let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), self.width, self.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(|error| error.to_string())?;
        writer.write_image_data(&self.rgba).map_err(|error| error.to_string())
    }

    pub fn load(path: &Path) -> Result<Image, String> {
        let file = std::fs::File::open(path).map_err(|error| format!("{}: {error}", path.display()))?;
        let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
        decoder.set_transformations(png::Transformations::EXPAND);
        let mut reader = decoder.read_info().map_err(|error| error.to_string())?;
        let mut buffer = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buffer).map_err(|error| error.to_string())?;
        let rgba = match info.color_type {
            png::ColorType::Rgba => buffer[..info.buffer_size()].to_vec(),
            png::ColorType::Rgb => {
                buffer[..info.buffer_size()].chunks(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect()
            }
            other => return Err(format!("unexpected PNG colour type {other:?}")),
        };
        Ok(Image { width: info.width, height: info.height, rgba })
    }
}

/// `#rrggbb` as bytes.
pub fn parse_hex(text: &str) -> Result<[u8; 3], String> {
    let digits = text.strip_prefix('#').unwrap_or(text);
    // Only hex digits: `from_str_radix` alone would take a sign ("+f").
    if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(format!("{text:?} isn't a #rrggbb colour"));
    }
    let channel = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).map_err(|error| error.to_string());
    Ok([channel(0)?, channel(2)?, channel(4)?])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_hash_and_six_hex_digits_are_a_colour() {
        assert_eq!(parse_hex("#0a1B2c"), Ok([0x0a, 0x1b, 0x2c]));
        assert_eq!(parse_hex("0a1b2c"), Ok([0x0a, 0x1b, 0x2c]));
        for wrong in ["#+f+f+f", "##0a1b2c", "#0a1b2", "#0a1b2c3", "#0a1b2g"] {
            assert!(parse_hex(wrong).is_err(), "{wrong}");
        }
    }
}
