use crate::db_post::boxes_from_bitmap;
use crate::engine::Model;
use crate::{OcrError, Quad};
use image::RgbImage;
use tract_onnx::prelude::tract_ndarray::{Array4, Axis, Ix4};

pub struct DetConfig {
    pub min_side: u32,
    pub max_side: u32,
    pub thresh: f32,
    pub box_thresh: f32,
    pub unclip_ratio: f32,
    pub max_candidates: usize,
}

impl Default for DetConfig {
    fn default() -> Self {
        Self {
            min_side: 64,
            max_side: 4000,
            thresh: 0.3,
            box_thresh: 0.6,
            unclip_ratio: 1.5,
            max_candidates: 1000,
        }
    }
}

/// Returns the detector input dimensions in width, height order.
pub fn resize_dimensions(width: u32, height: u32, cfg: &DetConfig) -> (u32, u32) {
    if width == 0 || height == 0 {
        return (0, 0);
    }
    let (width, height) = padded_dimensions(width, height);
    let ratio = (f64::from(cfg.min_side) / f64::from(width.min(height))).max(1.0);
    let mut width = (f64::from(width) * ratio).trunc();
    let mut height = (f64::from(height) * ratio).trunc();
    let long_side = width.max(height);
    if long_side > f64::from(cfg.max_side) {
        let ratio = f64::from(cfg.max_side) / long_side;
        width = (width * ratio).trunc();
        height = (height * ratio).trunc();
    }
    let align = |side: f64| {
        (side / 32.0)
            .round_ties_even()
            .clamp(1.0, f64::from(u32::MAX / 32)) as u32
            * 32
    };
    (align(width), align(height))
}

fn padded_dimensions(width: u32, height: u32) -> (u32, u32) {
    if u64::from(width) + u64::from(height) < 64 {
        (width.max(32), height.max(32))
    } else {
        (width, height)
    }
}

pub fn detect(model: &Model, img: &RgbImage, cfg: &DetConfig) -> Result<Vec<Quad>, OcrError> {
    let (width, height) = img.dimensions();
    let (resized_width, resized_height) = resize_dimensions(width, height, cfg);
    if resized_width == 0 || resized_height == 0 {
        return Err(OcrError::Decode("empty detector input image".into()));
    }
    let (padded_width, padded_height) = padded_dimensions(width, height);
    let padded = (img.dimensions() != (padded_width, padded_height)).then(|| {
        let mut padded = RgbImage::new(padded_width, padded_height);
        image::imageops::replace(&mut padded, img, 0, 0);
        padded
    });
    let img = padded.as_ref().unwrap_or(img);
    let output = model.run(detector_input(img, resized_width, resized_height))?;
    let expected = [1, 1, resized_height as usize, resized_width as usize];
    if output.shape() != expected {
        return Err(OcrError::Model(format!(
            "detector output shape {:?}, expected {expected:?}",
            output.shape()
        )));
    }
    let output = output.view().into_dimensionality::<Ix4>().map_err(|err| {
        OcrError::Model(format!("could not read detector probability map: {err}"))
    })?;
    let prob = output.index_axis(Axis(0), 0);
    let mut boxes = boxes_from_bitmap(
        prob.index_axis(Axis(0), 0),
        cfg,
        width as f32 / resized_width as f32,
        height as f32 / resized_height as f32,
    );
    sort_boxes(&mut boxes);
    Ok(boxes)
}

fn detector_input(img: &RgbImage, width: u32, height: u32) -> Array4<f32> {
    let xs = linear_samples(img.width(), width);
    let ys = linear_samples(img.height(), height);
    let mean = [0.485_f64, 0.456, 0.406];
    let std = [0.229_f64, 0.224, 0.225];
    let alpha = std.map(|std| (1.0 / 255.0 / std) as f32);
    let beta = std::array::from_fn::<_, 3, _>(|channel| (-mean[channel] / std[channel]) as f32);
    Array4::from_shape_fn(
        (1, 3, height as usize, width as usize),
        |(_, channel, y, x)| {
            let rgb_channel = 2 - channel;
            let x = xs[x];
            let y = ys[y];
            let horizontal = |row| {
                i32::from(img.get_pixel(x.first, row)[rgb_channel]) * x.first_weight
                    + i32::from(img.get_pixel(x.second, row)[rgb_channel]) * x.second_weight
            };
            // The 8-bit OpenCV resize rounds after the two fixed-point passes.
            let top = (y.first_weight * (horizontal(y.first) >> 4)) >> 16;
            let bottom = (y.second_weight * (horizontal(y.second) >> 4)) >> 16;
            let pixel = ((top + bottom + 2) >> 2) as f32;
            pixel * alpha[channel] + beta[channel]
        },
    )
}

#[derive(Clone, Copy)]
struct LinearSample {
    first: u32,
    second: u32,
    first_weight: i32,
    second_weight: i32,
}

fn linear_samples(source: u32, dest: u32) -> Vec<LinearSample> {
    const WEIGHT_SCALE: f32 = (1 << 11) as f32;
    let scale = f64::from(dest) / f64::from(source);
    (0..dest)
        .map(|index| {
            let center = ((f64::from(index) + 0.5) * scale.recip() - 0.5) as f32;
            let start = center.floor();
            let fraction = center - start;
            LinearSample {
                first: (start as u32).min(source - 1),
                second: ((start + 1.0) as u32).min(source - 1),
                first_weight: ((1.0 - fraction) * WEIGHT_SCALE).round_ties_even() as i32,
                second_weight: (fraction * WEIGHT_SCALE).round_ties_even() as i32,
            }
        })
        .collect()
}

fn sort_boxes(boxes: &mut [Quad]) {
    boxes.sort_by(|a, b| {
        a[0][1]
            .total_cmp(&b[0][1])
            .then(a[0][0].total_cmp(&b[0][0]))
    });
    for i in 1..boxes.len() {
        for j in (0..i).rev() {
            let [left_x, left_y] = boxes[j][0];
            let [right_x, right_y] = boxes[j + 1][0];
            if (left_y - right_y).abs() >= 10.0 || left_x <= right_x {
                break;
            }
            boxes.swap(j, j + 1);
        }
    }
}
