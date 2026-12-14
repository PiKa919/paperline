use crate::types::OcrError;
use image::{ImageDecoder, ImageReader, RgbImage};
use std::io::Cursor;

pub const MAX_DECODED_PIXELS: u64 = 40_000_000;

fn reader(bytes: &[u8]) -> Result<ImageReader<Cursor<&[u8]>>, OcrError> {
    ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| OcrError::Decode(e.to_string()))
}

/// Decode an image: header-only pixel-limit check, EXIF orientation applied,
/// alpha composited onto white, converted to RGB8.
pub fn decode(bytes: &[u8]) -> Result<RgbImage, OcrError> {
    let (w, h) = reader(bytes)?
        .into_dimensions()
        .map_err(|e| OcrError::Decode(e.to_string()))?;
    let pixels = u64::from(w) * u64::from(h);
    if pixels > MAX_DECODED_PIXELS {
        return Err(OcrError::ImageTooLarge { pixels });
    }
    let mut decoder = reader(bytes)?
        .into_decoder()
        .map_err(|e| OcrError::Decode(e.to_string()))?;
    let orientation = decoder
        .orientation()
        .map_err(|e| OcrError::Decode(e.to_string()))?;
    let mut img = image::DynamicImage::from_decoder(decoder)
        .map_err(|e| OcrError::Decode(e.to_string()))?;
    img.apply_orientation(orientation);

    let mut rgba = img.into_rgba8();
    for p in rgba.pixels_mut() {
        let a = u32::from(p.0[3]);
        if a != 255 {
            for c in &mut p.0[..3] {
                *c = ((u32::from(*c) * a + 255 * (255 - a) + 127) / 255) as u8;
            }
        }
    }
    Ok(image::DynamicImage::ImageRgba8(rgba).into_rgb8())
}
