use crate::ctc::Dictionary;
use crate::det::{detect, DetConfig};
use crate::engine::{Model, ModelKind};
use crate::orientation::PageOrientation;
use crate::rec::{crop_quad, is_vertical, rec_width, recognize_padded, warp_quad};
use crate::{image_io, Line, OcrError, OcrOutput, OrientationCheck, Quad, Script, Timings};
use image::{imageops, RgbImage};
use std::cell::RefCell;
use std::collections::{hash_map::Entry, HashMap};

/// PaddleOCR groups crops in batches of this many, padded to the widest crop.
const REC_BATCH: usize = 6;
const ROUTING_SAMPLE: usize = 12;
/// Largest text crops read in both orientations before a page correction is accepted.
/// Tall crops count as zero confidence, so sideways text scores low in either orientation.
const ORIENTATION_SAMPLE: usize = 8;

#[cfg(not(target_arch = "wasm32"))]
fn now_ms() -> f64 {
    use std::sync::OnceLock;
    use std::time::Instant;
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64() * 1000.0
}

// No monotonic clock on wasm32-unknown-unknown; callers time from the host side.
#[cfg(target_arch = "wasm32")]
fn now_ms() -> f64 {
    0.0
}

pub struct RoutingConfig {
    candidates: Vec<Script>,
    threshold: f32,
}

impl RoutingConfig {
    pub const DEFAULT_CANDIDATES: [Script; 7] = [
        Script::Latin,
        Script::Greek,
        Script::Cyrillic,
        Script::Arabic,
        Script::Korean,
        Script::Ch,
        Script::Devanagari,
    ];

    // Lowest aggregate character error in the synthetic DEV sweep (reports/m2-r4.md).
    pub const DEFAULT_THRESHOLD: f32 = 0.95;

    /// Accepts comma-separated model names in tie-break order. An empty string uses the defaults.
    pub fn from_candidates(names: &str) -> Result<Self, OcrError> {
        if names.trim().is_empty() {
            return Ok(Self::default());
        }
        let mut candidates = Vec::new();
        for name in names.split(',') {
            let script = name.trim().parse()?;
            if !candidates.contains(&script) {
                candidates.push(script);
            }
        }
        Ok(Self {
            candidates,
            ..Self::default()
        })
    }

    pub fn with_threshold(mut self, threshold: f32) -> Result<Self, OcrError> {
        if !(0.0..=1.0).contains(&threshold) {
            return Err(OcrError::Model(
                "routing threshold must be in [0, 1]".into(),
            ));
        }
        self.threshold = threshold;
        Ok(self)
    }
}

impl Default for RoutingConfig {
    fn default() -> Self {
        Self {
            candidates: Self::DEFAULT_CANDIDATES.to_vec(),
            threshold: Self::DEFAULT_THRESHOLD,
        }
    }
}

type Reading = (String, f32);

/// A classifier correction is applied only when its probability is at least `min_probability`
/// and the mean recognition confidence of the largest crops rises by at least `min_gain`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrientationGate {
    pub min_probability: f32,
    pub min_gain: f32,
}

impl Default for OrientationGate {
    // Calibrated on synthetic DEV pages with rotation labels (reports/m2-r4.md): correct
    // corrections gained at least 0.18 and false ones at most -0.38. Any probability floor
    // above 0.39 dropped correct corrections, so recognition alone confirms the proposal.
    fn default() -> Self {
        Self {
            min_probability: 0.0,
            min_gain: 0.075,
        }
    }
}

/// Detected quads of a page and the largest crops that score its orientation.
struct Sample {
    quads: Vec<Quad>,
    /// The largest crops by area, without the tall ones.
    crops: Vec<RgbImage>,
    /// Crops considered before tall ones were dropped; those count as zero confidence.
    sampled: usize,
    conf: f64,
}

impl Sample {
    fn score(
        &self,
        transform: impl Fn(&RgbImage) -> RgbImage,
        score: &mut impl FnMut(&[RgbImage], &[u32]) -> Result<f64, OcrError>,
    ) -> Result<f64, OcrError> {
        if self.crops.is_empty() {
            return Ok(0.0);
        }
        let crops: Vec<_> = self.crops.iter().map(transform).collect();
        let widths: Vec<_> = crops.iter().map(rec_width).collect();
        Ok(score(&crops, &widths)? * crops.len() as f64 / self.sampled as f64)
    }
}

type Loader<'a> = dyn FnMut(Script) -> Result<(Vec<u8>, String), OcrError> + 'a;

fn cached_recognizer<'m>(
    models: &'m mut HashMap<Script, Recognizer>,
    script: Script,
    load: &mut Loader<'_>,
) -> Result<&'m Recognizer, OcrError> {
    Ok(match models.entry(script) {
        Entry::Occupied(entry) => entry.into_mut(),
        Entry::Vacant(entry) => {
            let (onnx, dict) = load(script)?;
            let mut rec = Recognizer::new(&onnx, &dict)?;
            rec.dictionary = rec.dictionary.with_bidi_display(script == Script::Arabic);
            entry.insert(rec)
        }
    })
}

fn mean_confidence(rec: &Recognizer, crops: &[RgbImage], widths: &[u32]) -> Result<f64, OcrError> {
    let mut sum = 0.0;
    for (crop, &width) in crops.iter().zip(widths) {
        sum += f64::from(recognize_padded(&rec.model, &rec.dictionary, crop, width)?.1);
    }
    Ok(sum / crops.len() as f64)
}

struct Recognizer {
    model: Model,
    dictionary: Dictionary,
}

impl Recognizer {
    fn new(onnx: &[u8], dict: &str) -> Result<Self, OcrError> {
        Ok(Self {
            model: Model::load(onnx, ModelKind::Recognizer)?,
            dictionary: Dictionary::from_lines(dict),
        })
    }
}

pub struct Ocr {
    det: Model,
    rec: Option<Recognizer>,
    candidates: RefCell<HashMap<Script, Recognizer>>,
    orientation: Option<PageOrientation>,
    orientation_gate: OrientationGate,
    cfg: DetConfig,
}

impl Ocr {
    /// Builds a detector and a fixed recognizer. Enable page orientation by providing its model.
    pub fn new(
        det_onnx: &[u8],
        rec_onnx: &[u8],
        dict_txt: &str,
        cfg: DetConfig,
    ) -> Result<Self, OcrError> {
        let mut ocr = Self::from_detector(det_onnx, cfg)?;
        ocr.rec = Some(Recognizer::new(rec_onnx, dict_txt)?);
        Ok(ocr)
    }

    /// Builds a detector for automatic routing. Recognizers load on the first nonempty page.
    pub fn from_detector(det_onnx: &[u8], cfg: DetConfig) -> Result<Self, OcrError> {
        Ok(Self {
            det: Model::load(det_onnx, ModelKind::Detector)?,
            rec: None,
            candidates: RefCell::new(HashMap::new()),
            orientation: None,
            orientation_gate: OrientationGate::default(),
            cfg,
        })
    }

    pub fn with_page_orientation(mut self, onnx: &[u8]) -> Result<Self, OcrError> {
        self.set_page_orientation(onnx)?;
        Ok(self)
    }

    pub fn set_page_orientation(&mut self, onnx: &[u8]) -> Result<(), OcrError> {
        self.orientation = Some(PageOrientation::new(onnx)?);
        Ok(())
    }

    pub fn set_orientation_gate(&mut self, gate: OrientationGate) {
        self.orientation_gate = gate;
    }

    pub fn det_cached_plans(&self) -> usize {
        self.det.cached_plans()
    }

    pub fn run(
        &self,
        image_bytes: &[u8],
        name: &str,
        script: Script,
    ) -> Result<OcrOutput, OcrError> {
        let rec = self
            .rec
            .as_ref()
            .ok_or_else(|| OcrError::Model("no fixed recognizer configured".into()))?;
        let score = |crops: &[RgbImage], widths: &[u32]| mean_confidence(rec, crops, widths);
        self.run_page(image_bytes, name, score, |crops, widths, order| {
            let dict = rec
                .dictionary
                .clone()
                .with_bidi_display(script == Script::Arabic);
            let mut readings = vec![(String::new(), 0.0); crops.len()];
            for &index in order {
                readings[index] =
                    recognize_padded(&rec.model, &dict, &crops[index], widths[index])?;
            }
            Ok((script, readings))
        })
    }

    /// The loader returns the ONNX model and dictionary for a script on its first use.
    pub fn run_auto(
        &self,
        image_bytes: &[u8],
        name: &str,
        config: &RoutingConfig,
        load: impl FnMut(Script) -> Result<(Vec<u8>, String), OcrError>,
    ) -> Result<OcrOutput, OcrError> {
        let load = RefCell::new(load);
        // Orientation is checked with the best-scoring candidate for each orientation.
        let score = |crops: &[RgbImage], widths: &[u32]| {
            let mut models = self.candidates.borrow_mut();
            let mut load = load.borrow_mut();
            let mut best = 0.0_f64;
            for &script in &config.candidates {
                let rec = cached_recognizer(&mut models, script, &mut *load)?;
                best = best.max(mean_confidence(rec, crops, widths)?);
            }
            Ok(best)
        };
        self.run_page(image_bytes, name, score, |crops, widths, _| {
            if crops.is_empty() {
                return Ok((config.candidates[0], Vec::new()));
            }
            let mut sample: Vec<_> = (0..crops.len()).collect();
            sample.sort_by_key(|&i| {
                std::cmp::Reverse(u64::from(crops[i].width()) * u64::from(crops[i].height()))
            });
            sample.truncate(ROUTING_SAMPLE);

            let mut models = self.candidates.borrow_mut();
            let mut load = load.borrow_mut();
            let mut ranked = Vec::with_capacity(config.candidates.len());
            for &script in &config.candidates {
                let rec = cached_recognizer(&mut models, script, &mut *load)?;
                let sampled = sample
                    .iter()
                    .map(|&i| recognize_padded(&rec.model, &rec.dictionary, &crops[i], widths[i]))
                    .collect::<Result<Vec<_>, _>>()?;
                let mean = sampled
                    .iter()
                    .map(|reading| f64::from(reading.1))
                    .sum::<f64>()
                    / sampled.len() as f64;
                ranked.push((script, mean, sampled));
            }
            ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
            let mut ranked = ranked.into_iter();
            let (winner, _, winner_reads) = ranked.next().expect("routing config has candidates");
            let runner_up = ranked
                .next()
                .map(|(script, _, reads)| (&models[&script], reads));
            let winner_model = &models[&winner];
            let mut sample_positions = vec![None; crops.len()];
            for (position, &index) in sample.iter().enumerate() {
                sample_positions[index] = Some(position);
            }

            let readings = crops
                .iter()
                .zip(widths)
                .zip(sample_positions)
                .map(|((crop, &width), sampled)| {
                    let read = |rec: &Recognizer| {
                        recognize_padded(&rec.model, &rec.dictionary, crop, width)
                    };
                    let primary = match sampled {
                        Some(i) => winner_reads[i].clone(),
                        None => read(winner_model)?,
                    };
                    if let Some((rec, cached)) = &runner_up {
                        if primary.1 < config.threshold {
                            let alternate = match sampled {
                                Some(i) => cached[i].clone(),
                                None => read(rec)?,
                            };
                            if alternate.1 > primary.1 {
                                return Ok(alternate);
                            }
                        }
                    }
                    Ok(primary)
                })
                .collect::<Result<_, OcrError>>()?;
            Ok((winner, readings))
        })
    }

    /// Detects text and returns the mean confidence of the largest crops, counting tall
    /// crops as zero without reading them. A page without text scores zero.
    fn sample_confidence(
        &self,
        img: &RgbImage,
        score: &mut impl FnMut(&[RgbImage], &[u32]) -> Result<f64, OcrError>,
    ) -> Result<Sample, OcrError> {
        let quads = detect(&self.det, img, &self.cfg)?;
        let mut crops: Vec<_> = quads.iter().map(|q| warp_quad(img, q)).collect();
        crops.sort_by_key(|crop| {
            std::cmp::Reverse(u64::from(crop.width()) * u64::from(crop.height()))
        });
        crops.truncate(ORIENTATION_SAMPLE);
        let sampled = crops.len();
        crops.retain(|crop| !is_vertical(crop));
        let mut sample = Sample {
            quads,
            crops,
            sampled,
            conf: 0.0,
        };
        sample.conf = sample.score(|crop| crop.clone(), score)?;
        Ok(sample)
    }

    fn run_page(
        &self,
        image_bytes: &[u8],
        name: &str,
        mut score: impl FnMut(&[RgbImage], &[u32]) -> Result<f64, OcrError>,
        recognize: impl FnOnce(
            &[RgbImage],
            &[u32],
            &[usize],
        ) -> Result<(Script, Vec<Reading>), OcrError>,
    ) -> Result<OcrOutput, OcrError> {
        let t0 = now_ms();
        let mut img = image_io::decode(image_bytes)?;
        let t1 = now_ms();
        let mut page_rotation = 0;
        let mut orientation_check = None;
        let mut checked_quads = None;
        if let Some(classifier) = &self.orientation {
            let orientation = classifier.classify(&img)?;
            let gate = self.orientation_gate;
            if orientation.degrees != 0 && orientation.probability() >= gate.min_probability {
                let min_gain = f64::from(gate.min_gain);
                let corrected = orientation.correct(img.clone());
                let original = self.sample_confidence(&img, &mut score)?;
                let candidate = self.sample_confidence(&corrected, &mut score)?;
                let accepted = candidate.conf - original.conf >= min_gain;
                // The classifier separates the axes well but can swap 90 and 270, so an
                // accepted sideways correction is also read upside down from the same crops.
                let opposite_conf = if accepted && orientation.degrees != 180 {
                    Some(candidate.score(imageops::rotate180, &mut score)?)
                } else {
                    None
                };
                let flipped = opposite_conf.is_some_and(|conf| conf - candidate.conf >= min_gain);
                orientation_check = Some(OrientationCheck {
                    candidate: orientation.degrees,
                    probability: orientation.probability(),
                    original_conf: original.conf as f32,
                    candidate_conf: candidate.conf as f32,
                    opposite_conf: opposite_conf.map(|conf| conf as f32),
                    accepted,
                });
                checked_quads = if flipped {
                    img = imageops::rotate180(&corrected);
                    page_rotation = (orientation.degrees + 180) % 360;
                    None
                } else if accepted {
                    img = corrected;
                    page_rotation = orientation.degrees;
                    Some(candidate.quads)
                } else {
                    Some(original.quads)
                };
            }
        }
        let t2 = now_ms();
        // A checked page reuses the detection of the orientation it kept, unless it was flipped.
        let quads = match checked_quads {
            Some(quads) => quads,
            None => detect(&self.det, &img, &self.cfg)?,
        };
        let t3 = now_ms();
        let crops: Vec<_> = quads.iter().map(|q| crop_quad(&img, q)).collect();
        let mut order: Vec<_> = (0..crops.len()).collect();
        let ratio = |i: usize| f64::from(crops[i].width()) / f64::from(crops[i].height());
        order.sort_by(|&a, &b| ratio(a).total_cmp(&ratio(b)));
        let mut widths = vec![0; crops.len()];
        for batch in order.chunks(REC_BATCH) {
            let width = batch
                .iter()
                .map(|&i| rec_width(&crops[i]))
                .max()
                .unwrap_or(0);
            for &i in batch {
                widths[i] = width;
            }
        }
        let (script, readings) = recognize(&crops, &widths, &order)?;
        let lines = quads
            .into_iter()
            .zip(readings)
            .map(|(quad, (text, conf))| Line { quad, text, conf })
            .collect();
        let t4 = now_ms();
        Ok(OcrOutput {
            image: name.to_string(),
            script: script.model_name().to_string(),
            page_rotation,
            orientation_check,
            lines,
            timings_ms: Timings {
                decode_ms: t1 - t0,
                orientation_ms: t2 - t1,
                det_ms: t3 - t2,
                rec_ms: t4 - t3,
                total_ms: t4 - t0,
            },
        })
    }
}
