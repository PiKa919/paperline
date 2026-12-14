use crate::engine::{Model, ModelKind};
use crate::rec::resize_linear_region;
use crate::OcrError;
use image::{imageops, RgbImage};
use tract_onnx::prelude::tract_ndarray::Array4;

const SHORT_EDGE: f64 = 256.0;
const CROP: u32 = 224;
const LABELS: [u16; 4] = [0, 90, 180, 270];

pub struct PageOrientation(Model);

#[derive(Debug, Clone, Copy)]
pub struct Orientation {
    /// Counterclockwise correction to make the page upright.
    pub degrees: u16,
    /// Softmax probabilities in label order 0, 90, 180, 270.
    pub probabilities: [f32; 4],
}

impl PageOrientation {
    pub fn new(onnx: &[u8]) -> Result<Self, OcrError> {
        Ok(Self(Model::load(onnx, ModelKind::PageOrientation)?))
    }

    pub fn classify(&self, image: &RgbImage) -> Result<Orientation, OcrError> {
        if image.width() == 0 || image.height() == 0 {
            return Err(OcrError::Decode("empty page".into()));
        }
        let output = self.0.run(orientation_input(image))?;
        let probabilities: [f32; 4] = output
            .as_slice()
            .and_then(|values| values.try_into().ok())
            .filter(|values: &[f32; 4]| values.iter().all(|value| value.is_finite()))
            .ok_or_else(|| OcrError::Model("invalid page orientation probabilities".into()))?;
        let mut best = 0;
        for index in 1..LABELS.len() {
            if probabilities[index] > probabilities[best] {
                best = index;
            }
        }
        Ok(Orientation {
            degrees: LABELS[best],
            probabilities,
        })
    }
}

impl Orientation {
    /// Probability of the predicted correction.
    pub fn probability(&self) -> f32 {
        self.probabilities[usize::from(self.degrees / 90)]
    }

    pub(crate) fn correct(self, image: RgbImage) -> RgbImage {
        match self.degrees {
            90 => imageops::rotate270(&image),
            180 => imageops::rotate180(&image),
            270 => imageops::rotate90(&image),
            _ => image,
        }
    }
}

/// PaddleX ReadImage(RGB), ResizeByShort(256, INTER_LINEAR), center Crop(224),
/// Normalize(ImageNet), and ToCHWImage, in the order in inference.yml.
fn orientation_input(image: &RgbImage) -> Array4<f32> {
    let (w, h) = image.dimensions();
    let scale = SHORT_EDGE / f64::from(w.min(h));
    let width = (f64::from(w) * scale).round_ties_even() as u64;
    let height = (f64::from(h) * scale).round_ties_even() as u64;
    let crop = u64::from(CROP);
    let pixels = resize_linear_region(
        image,
        (width, height),
        ((width - crop) / 2, (height - crop) / 2),
        (CROP, CROP),
    );

    let mean = [0.485_f64, 0.456, 0.406];
    let std = [0.229_f64, 0.224, 0.225];
    let alpha = std.map(|std| (1.0 / 255.0 / std) as f32);
    let beta: [f32; 3] = std::array::from_fn(|channel| (-mean[channel] / std[channel]) as f32);
    Array4::from_shape_fn((1, 3, CROP as usize, CROP as usize), |(_, c, y, x)| {
        f32::from(pixels.get_pixel(x as u32, y as u32)[c]) * alpha[c] + beta[c]
    })
}
