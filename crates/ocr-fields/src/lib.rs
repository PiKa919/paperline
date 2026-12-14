//! Field extraction for OCR pages: the Rust featuriser, field-model inference through
//! tract, constrained decoding and the assembler (spec §Architecture 4–5).
//!
//! The model contract is `kaggle/field_model/FEATURES.md`. `features` and `decode`
//! reproduce `tools/field_features.py` and `tools/field_metrics.py`.

pub mod assemble;
pub mod decode;
pub mod features;
pub mod model;
pub mod rules;
mod unicode_tables;

pub use assemble::{Extraction, Field, Fields};
pub use decode::Decoded;
pub use model::{FieldModel, Logits};

use features::{json_f64, page_features, PageLine, Token};
use ocr_core::{OcrError, OcrOutput};

/// Fields at or above this mean tag probability are emitted; others become null.
pub const DEFAULT_THRESHOLD: f64 = 0.5;

/// Image size in the frame of the CLI quads: the EXIF-corrected size, swapped for a
/// 90° or 270° page correction.
pub fn corrected_size(width: u32, height: u32, page_rotation: u16) -> (u32, u32) {
    if page_rotation % 180 == 90 {
        (height, width)
    } else {
        (width, height)
    }
}

/// The EXIF-corrected image size from the header (no pixel decode), in the frame the
/// OCR pipeline sees before its page-orientation correction.
pub fn exif_size(bytes: &[u8]) -> Result<(u32, u32), OcrError> {
    use image::metadata::Orientation;
    use image::{ImageDecoder, ImageReader};

    let decode_error = |e: image::ImageError| OcrError::Decode(e.to_string());
    let mut decoder = ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| OcrError::Decode(e.to_string()))?
        .into_decoder()
        .map_err(decode_error)?;
    let (width, height) = decoder.dimensions();
    let swapped = matches!(
        decoder.orientation().map_err(decode_error)?,
        Orientation::Rotate90
            | Orientation::Rotate270
            | Orientation::Rotate90FlipH
            | Orientation::Rotate270FlipH
    );
    Ok(if swapped {
        (height, width)
    } else {
        (width, height)
    })
}

/// Feature tokens for an OCR result. Quads and confidences go through their printed
/// JSON form so the tokens equal the Python reference run on the CLI's JSON.
pub fn tokens_for(ocr: &OcrOutput, size: (u32, u32)) -> Result<Vec<Token>, OcrError> {
    let lines: Vec<PageLine> = ocr
        .lines
        .iter()
        .map(|line| PageLine {
            text: &line.text,
            quad: line.quad.map(|[x, y]| [json_f64(x), json_f64(y)]),
            conf: json_f64(line.conf),
            script: None,
        })
        .collect();
    page_features(size.0 as f64, size.1 as f64, &ocr.script, &lines)
}

pub struct FieldExtractor {
    model: FieldModel,
    threshold: f64,
}

impl FieldExtractor {
    pub fn new(onnx: &[u8]) -> Result<FieldExtractor, OcrError> {
        Ok(FieldExtractor {
            model: FieldModel::load(onnx)?,
            threshold: DEFAULT_THRESHOLD,
        })
    }

    pub fn with_threshold(mut self, threshold: f64) -> FieldExtractor {
        self.threshold = threshold;
        self
    }

    /// Logits for prepared tokens (for parity checks).
    pub fn logits(&self, tokens: &[Token]) -> Result<Logits, OcrError> {
        self.model.run(tokens)
    }

    /// Extract from the image bytes the OCR result came from.
    pub fn extract_image(&self, bytes: &[u8], ocr: &OcrOutput) -> Result<Extraction, OcrError> {
        let (width, height) = exif_size(bytes)?;
        self.extract(ocr, corrected_size(width, height, ocr.page_rotation))
    }

    /// `size` is the corrected image size (see [`corrected_size`]).
    pub fn extract(&self, ocr: &OcrOutput, size: (u32, u32)) -> Result<Extraction, OcrError> {
        self.extract_decoded(ocr, size)
            .map(|(_, extraction)| extraction)
    }

    pub fn extract_decoded(
        &self,
        ocr: &OcrOutput,
        size: (u32, u32),
    ) -> Result<(Decoded, Extraction), OcrError> {
        let start = web_time::now_ms();
        let tokens = tokens_for(ocr, size)?;
        let logits = self.model.run(&tokens)?;
        let page = assemble::Page {
            ocr,
            tokens: &tokens,
            logits: &logits,
        };
        let elapsed = web_time::now_ms() - start;
        Ok(assemble::assemble(&page, self.threshold, elapsed))
    }
}

mod web_time {
    /// Milliseconds from a monotonic clock where one exists.
    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
    pub fn now_ms() -> f64 {
        use std::sync::OnceLock;
        use std::time::Instant;
        static START: OnceLock<Instant> = OnceLock::new();
        START.get_or_init(Instant::now).elapsed().as_secs_f64() * 1000.0
    }

    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    pub fn now_ms() -> f64 {
        0.0
    }
}
