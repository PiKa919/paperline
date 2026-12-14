use crate::ctc::{ctc_greedy, Dictionary};
use crate::engine::Model;
use crate::{OcrError, Quad};
use image::{imageops, Rgb, RgbImage};
use tract_onnx::prelude::tract_ndarray::{Array4, Ix3};

pub const REC_HEIGHT: u32 = 48;
pub const REC_MIN_W: u32 = 320;
pub const REC_MAX_W: u32 = 3200;

/// PaddleX `CropByPolys.get_minarea_rect_crop`: the quad (truncated to integers) is
/// replaced by its minimum-area enclosing rectangle (`cv2.minAreaRect`), ordered
/// top-left, top-right, bottom-right, bottom-left, then `get_rotate_crop_image`
/// perspective-warps it to an upright `width x height` rectangle (cubic,
/// replicated borders), rotating 90 degrees counter-clockwise when
/// `height / width >= 1.5`.
pub fn crop_quad(img: &RgbImage, quad: &Quad) -> RgbImage {
    let out = warp_quad(img, quad);
    if is_vertical(&out) {
        return imageops::rotate270(&out);
    }
    out
}

/// True for a warped crop that `crop_quad` turns 90 degrees counter-clockwise.
pub(crate) fn is_vertical(warped: &RgbImage) -> bool {
    warped.height() as f32 / warped.width() as f32 >= 1.5
}

/// `crop_quad` without the final rotation of tall crops.
pub(crate) fn warp_quad(img: &RgbImage, quad: &Quad) -> RgbImage {
    let quad = min_area_rect_quad(quad);
    let dist = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
    let width = dist(quad[0], quad[1]).max(dist(quad[2], quad[3])) as u32;
    let height = dist(quad[0], quad[3]).max(dist(quad[1], quad[2])) as u32;
    let (width, height) = (width.max(1), height.max(1));
    let (w, h) = (f64::from(width), f64::from(height));
    let mut out = RgbImage::new(width, height);
    // Inverse map: output pixel -> source position.
    if let Some(m) = homography(
        [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)],
        quad.map(|[x, y]| (f64::from(x), f64::from(y))),
    ) {
        let taps = cubic_taps();
        for (x, y, pixel) in out.enumerate_pixels_mut() {
            let (x, y) = (f64::from(x), f64::from(y));
            let denom = m[6] * x + m[7] * y + m[8];
            let scale = if denom == 0.0 {
                0.0
            } else {
                INTER_TAB_SIZE as f64 / denom
            };
            let fx = ((m[0] * x + m[1] * y + m[2]) * scale).round_ties_even() as i32;
            let fy = ((m[3] * x + m[4] * y + m[5]) * scale).round_ties_even() as i32;
            *pixel = remap_cubic(img, &taps, fx, fy);
        }
    }
    out
}

const INTER_TAB_SIZE: i32 = 32;

/// Solves the 3x3 homography (m[8] = 1) mapping `from[i]` to `to[i]`.
fn homography(from: [(f64, f64); 4], to: [(f64, f64); 4]) -> Option<[f64; 9]> {
    let mut a = [[0.0_f64; 9]; 8];
    for i in 0..4 {
        let ((x, y), (u, v)) = (from[i], to[i]);
        a[2 * i] = [x, y, 1.0, 0.0, 0.0, 0.0, -x * u, -y * u, u];
        a[2 * i + 1] = [0.0, 0.0, 0.0, x, y, 1.0, -x * v, -y * v, v];
    }
    for col in 0..8 {
        let pivot = (col..8).max_by(|&i, &j| a[i][col].abs().total_cmp(&a[j][col].abs()))?;
        if a[pivot][col].abs() < 1e-12 {
            return None;
        }
        a.swap(col, pivot);
        for row in 0..8 {
            if row != col {
                let f = a[row][col] / a[col][col];
                let pivot_row = a[col];
                for (value, pivot) in a[row].iter_mut().zip(pivot_row).skip(col) {
                    *value -= f * pivot;
                }
            }
        }
    }
    let mut m = [1.0; 9];
    for i in 0..8 {
        m[i] = a[i][8] / a[i][i];
    }
    Some(m)
}

/// Fixed-point 4x4 cubic taps for the 32 sub-pixel phases (cv2 `initInterTab2D`).
fn cubic_taps() -> Vec<[i32; 16]> {
    let mut table = Vec::with_capacity((INTER_TAB_SIZE * INTER_TAB_SIZE) as usize);
    for fy in 0..INTER_TAB_SIZE {
        let wy = cubic_weights(fy as f32 / INTER_TAB_SIZE as f32);
        for fx in 0..INTER_TAB_SIZE {
            let wx = cubic_weights(fx as f32 / INTER_TAB_SIZE as f32);
            let mut taps = [0; 16];
            for j in 0..4 {
                for i in 0..4 {
                    taps[j * 4 + i] = (wy[j] * wx[i] * 32768.0).round_ties_even() as i32;
                }
            }
            table.push(taps);
        }
    }
    table
}

fn remap_cubic(img: &RgbImage, taps: &[[i32; 16]], fx: i32, fy: i32) -> Rgb<u8> {
    let (x0, y0) = ((fx >> 5) - 1, (fy >> 5) - 1);
    let taps = &taps[(((fy & 31) << 5) | (fx & 31)) as usize];
    let (max_x, max_y) = (img.width() as i32 - 1, img.height() as i32 - 1);
    let mut acc = [0_i32; 3];
    for j in 0..4 {
        let py = (y0 + j as i32).clamp(0, max_y) as u32;
        for i in 0..4 {
            let px = (x0 + i as i32).clamp(0, max_x) as u32;
            let p = img.get_pixel(px, py);
            for c in 0..3 {
                acc[c] += i32::from(p[c]) * taps[j * 4 + i];
            }
        }
    }
    Rgb(acc.map(|v| ((v + (1 << 14)) >> 15).clamp(0, 255) as u8))
}

// OpenCV cubic convolution, A = -0.75.
fn cubic_weights(t: f32) -> [f32; 4] {
    const A: f32 = -0.75;
    let w0 = ((A * (t + 1.0) - 5.0 * A) * (t + 1.0) + 8.0 * A) * (t + 1.0) - 4.0 * A;
    let w1 = ((A + 2.0) * t - (A + 3.0)) * t * t + 1.0;
    let u = 1.0 - t;
    let w2 = ((A + 2.0) * u - (A + 3.0)) * u * u + 1.0;
    [w0, w1, w2, 1.0 - w0 - w1 - w2]
}

/// PaddleX `OCRReisizeNormImg` for a single image: BGR, height 48, width
/// `max(320, int(48 * w / h))` (so tall-narrow crops are padded to 320), capped at
/// 3200 (the whole crop is then squeezed to 3200), `(x / 255 - 0.5) / 0.5`,
/// right-padded with zeros.
pub fn rec_input(crop: &RgbImage) -> Array4<f32> {
    rec_input_padded(crop, 0)
}

/// As [`rec_input`], but right-pads with zeros to at least `min_width` columns
/// (PaddleX pads every crop of a batch to the widest one; the reference was
/// produced with batches of 6).
pub fn rec_input_padded(crop: &RgbImage, min_width: u32) -> Array4<f32> {
    let (w, h) = (crop.width().max(1), crop.height().max(1));
    let padded = rec_width(crop);
    let wanted = (REC_HEIGHT as f32 * (w as f32 / h as f32)).ceil() as u32;
    let resized_w = wanted.min(padded);
    let resized = resize_linear(crop, resized_w, REC_HEIGHT);
    let padded = padded.max(min_width.min(REC_MAX_W));
    let mut input = Array4::<f32>::zeros((1, 3, REC_HEIGHT as usize, padded as usize));
    for (x, y, pixel) in resized.enumerate_pixels() {
        for c in 0..3 {
            let v = f32::from(pixel[2 - c]) / 255.0;
            input[[0, c, y as usize, x as usize]] = (v - 0.5) / 0.5;
        }
    }
    input
}

pub(crate) fn rec_width(crop: &RgbImage) -> u32 {
    let ratio = crop.width().max(1) as f32 / crop.height().max(1) as f32;
    let max_ratio = (REC_MIN_W as f32 / REC_HEIGHT as f32).max(ratio);
    ((REC_HEIGHT as f32 * max_ratio) as u32).min(REC_MAX_W)
}

pub fn recognize(
    model: &Model,
    dict: &Dictionary,
    crop: &RgbImage,
) -> Result<(String, f32), OcrError> {
    recognize_padded(model, dict, crop, 0)
}

/// [`recognize`] with the input right-padded to at least `min_width` columns.
pub fn recognize_padded(
    model: &Model,
    dict: &Dictionary,
    crop: &RgbImage,
    min_width: u32,
) -> Result<(String, f32), OcrError> {
    let output = model.run(rec_input_padded(crop, min_width))?;
    let output = output
        .into_dimensionality::<Ix3>()
        .map_err(|e| OcrError::Model(format!("unexpected recogniser output shape: {e}")))?;
    Ok(ctc_greedy(
        output.index_axis(tract_onnx::prelude::tract_ndarray::Axis(0), 0),
        dict,
    ))
}

/// cv2.resize INTER_LINEAR on 8-bit data (fixed-point, same arithmetic as the detector).
fn resize_linear(img: &RgbImage, width: u32, height: u32) -> RgbImage {
    resize_linear_region(
        img,
        (u64::from(width), u64::from(height)),
        (0, 0),
        (width, height),
    )
}

/// Compute only the requested region of the resized image.
pub(crate) fn resize_linear_region(
    img: &RgbImage,
    resized: (u64, u64),
    offset: (u64, u64),
    region: (u32, u32),
) -> RgbImage {
    let xs = samples(img.width(), resized.0, offset.0, region.0);
    let ys = samples(img.height(), resized.1, offset.1, region.1);
    RgbImage::from_fn(region.0, region.1, |x, y| {
        let (x, y) = (xs[x as usize], ys[y as usize]);
        Rgb(std::array::from_fn(|c| {
            let horizontal = |row| {
                i32::from(img.get_pixel(x.0, row)[c]) * x.2
                    + i32::from(img.get_pixel(x.1, row)[c]) * x.3
            };
            let top = (y.2 * (horizontal(y.0) >> 4)) >> 16;
            let bottom = (y.3 * (horizontal(y.1) >> 4)) >> 16;
            ((top + bottom + 2) >> 2) as u8
        }))
    })
}

// (first, second, first_weight, second_weight) with 11-bit weights.
fn samples(source: u32, dest: u64, offset: u64, length: u32) -> Vec<(u32, u32, i32, i32)> {
    const SCALE: f32 = (1 << 11) as f32;
    let scale = f64::from(source) / dest as f64;
    (offset..offset + u64::from(length))
        .map(|index| {
            let center = ((index as f64 + 0.5) * scale - 0.5) as f32;
            let start = center.floor();
            let fraction = center - start;
            let first = if start < 0.0 {
                0
            } else {
                (start as u32).min(source - 1)
            };
            let second = if start + 1.0 < 0.0 {
                0
            } else {
                ((start + 1.0) as u32).min(source - 1)
            };
            (
                first,
                second,
                ((1.0 - fraction) * SCALE).round_ties_even() as i32,
                (fraction * SCALE).round_ties_even() as i32,
            )
        })
        .collect()
}

fn min_area_rect_quad(quad: &Quad) -> Quad {
    let points: Vec<(f64, f64)> = quad
        .iter()
        .map(|p| (f64::from(p[0] as i32), f64::from(p[1] as i32)))
        .collect();
    let hull = convex_hull(points);
    if hull.len() < 3 {
        return *quad;
    }
    let mut best: Option<(f64, [(f64, f64); 4])> = None;
    for i in 0..hull.len() {
        let (a, b) = (hull[i], hull[(i + 1) % hull.len()]);
        let length = (b.0 - a.0).hypot(b.1 - a.1);
        let u = ((b.0 - a.0) / length, (b.1 - a.1) / length);
        let v = (-u.1, u.0);
        let (mut min_u, mut max_u, mut min_v, mut max_v) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
        for p in &hull {
            let (pu, pv) = (p.0 * u.0 + p.1 * u.1, p.0 * v.0 + p.1 * v.1);
            min_u = min_u.min(pu);
            max_u = max_u.max(pu);
            min_v = min_v.min(pv);
            max_v = max_v.max(pv);
        }
        let area = (max_u - min_u) * (max_v - min_v);
        if best.as_ref().is_none_or(|(best_area, _)| area < *best_area) {
            let corner = |pu: f64, pv: f64| (pu * u.0 + pv * v.0, pu * u.1 + pv * v.1);
            best = Some((
                area,
                [
                    corner(min_u, min_v),
                    corner(max_u, min_v),
                    corner(max_u, max_v),
                    corner(min_u, max_v),
                ],
            ));
        }
    }
    let Some((_, corners)) = best else {
        return *quad;
    };
    let mut p: Vec<[f32; 2]> = corners.iter().map(|c| [c.0 as f32, c.1 as f32]).collect();
    p.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let (a, d) = if p[1][1] > p[0][1] { (0, 1) } else { (1, 0) };
    let (b, c) = if p[3][1] > p[2][1] { (2, 3) } else { (3, 2) };
    [p[a], p[b], p[c], p[d]]
}

// Andrew's monotone chain; collinear points are dropped.
fn convex_hull(mut points: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    points.sort_by(|a, b| a.partial_cmp(b).unwrap());
    points.dedup();
    if points.len() < 3 {
        return points;
    }
    let cross = |o: (f64, f64), a: (f64, f64), b: (f64, f64)| {
        (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
    };
    let mut hull: Vec<(f64, f64)> = Vec::new();
    for pass in 0..2 {
        let start = hull.len();
        let iter: Box<dyn Iterator<Item = &(f64, f64)>> = if pass == 0 {
            Box::new(points.iter())
        } else {
            Box::new(points.iter().rev())
        };
        for &p in iter {
            while hull.len() >= start + 2
                && cross(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0.0
            {
                hull.pop();
            }
            hull.push(p);
        }
        hull.pop();
    }
    hull
}
