use serde::{Deserialize, Serialize};
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Script {
    Ch,
    Korean,
    Arabic,
    Cyrillic,
    Eslav,
    Devanagari,
    Latin,
    Greek,
    En,
}

impl Script {
    pub fn model_name(&self) -> &'static str {
        match self {
            Script::Ch => "ch",
            Script::Korean => "korean",
            Script::Arabic => "arabic",
            Script::Cyrillic => "cyrillic",
            Script::Eslav => "eslav",
            Script::Devanagari => "devanagari",
            Script::Latin => "latin",
            Script::Greek => "greek",
            Script::En => "en",
        }
    }
}

impl FromStr for Script {
    type Err = OcrError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "ch" => Script::Ch,
            "korean" => Script::Korean,
            "arabic" => Script::Arabic,
            "cyrillic" => Script::Cyrillic,
            "eslav" => Script::Eslav,
            "devanagari" => Script::Devanagari,
            "latin" => Script::Latin,
            "greek" => Script::Greek,
            "en" => Script::En,
            other => return Err(OcrError::Model(format!("unknown script: {other}"))),
        })
    }
}

pub type Quad = [[f32; 2]; 4];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Line {
    /// Coordinates in the page after EXIF and page-rotation correction.
    pub quad: Quad,
    pub text: String,
    pub conf: f32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Timings {
    pub decode_ms: f64,
    #[serde(default)]
    pub orientation_ms: f64,
    pub det_ms: f64,
    pub rec_ms: f64,
    pub total_ms: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OcrOutput {
    pub image: String,
    pub script: String,
    /// Counterclockwise correction applied after EXIF, in degrees.
    #[serde(default)]
    pub page_rotation: u16,
    /// Present when the classifier proposed a correction that was checked by recognition.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orientation_check: Option<OrientationCheck>,
    pub lines: Vec<Line>,
    pub timings_ms: Timings,
}

/// The classifier's proposed correction and the mean recognition confidence of the
/// largest text crops in the original and corrected page. `accepted` refers to the
/// candidate; `page_rotation` is final and may be the opposite of a sideways candidate.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct OrientationCheck {
    pub candidate: u16,
    pub probability: f32,
    pub original_conf: f32,
    pub candidate_conf: f32,
    /// Confidence with the accepted sideways correction turned a further 180 degrees.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opposite_conf: Option<f32>,
    pub accepted: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum OcrError {
    #[error("image too large: {pixels} pixels")]
    ImageTooLarge { pixels: u64 },
    #[error("decode error: {0}")]
    Decode(String),
    #[error("model error: {0}")]
    Model(String),
}
