use crate::det::DetConfig;
use crate::Quad;
use image::{GrayImage, Luma};
use imageproc::contours::find_contours;
use imageproc::drawing::draw_polygon_mut;
use imageproc::geometry::convex_hull;
use imageproc::point::Point;
use tract_onnx::prelude::tract_ndarray::ArrayView2;

const MIN_SIDE: f64 = 3.0;

/// Extracts DB quads. The scale factors convert probability-map coordinates to source pixels.
pub fn boxes_from_bitmap(
    prob: ArrayView2<f32>,
    cfg: &DetConfig,
    scale_x: f32,
    scale_y: f32,
) -> Vec<Quad> {
    let (height, width) = prob.dim();
    if width == 0 || height == 0 || cfg.max_candidates == 0 {
        return Vec::new();
    }
    if ![scale_x, scale_y]
        .into_iter()
        .all(|scale| scale.is_finite() && scale > 0.0)
    {
        return Vec::new();
    }
    let dest_width = (width as f64 * f64::from(scale_x)).round_ties_even();
    let dest_height = (height as f64 * f64::from(scale_y)).round_ties_even();
    let bitmap = GrayImage::from_fn(width as u32, height as u32, |x, y| {
        Luma([u8::from(prob[[y as usize, x as usize]] > cfg.thresh)])
    });

    // OpenCV's RETR_LIST returns outer and hole contours in reverse discovery order.
    find_contours::<i32>(&bitmap)
        .into_iter()
        .rev()
        .take(cfg.max_candidates)
        .filter_map(|contour| {
            let mut rect = min_area_rect(contour.points)?;
            if rect.short_side() < MIN_SIDE || box_score(prob, rect.corners()) < cfg.box_thresh {
                return None;
            }
            rect.unclip(f64::from(cfg.unclip_ratio));
            if rect.short_side() < MIN_SIDE + 2.0 {
                return None;
            }
            Some(rect.corners().map(|[x, y]| {
                [
                    scale_coordinate(x, width, dest_width),
                    scale_coordinate(y, height, dest_height),
                ]
            }))
        })
        .collect()
}

/// Grows a text quad the way detected boxes grow: the minimum-area rectangle of the
/// rounded corners is offset by `area * ratio / perimeter` (PaddleX `unclip`).
pub fn unclip_quad(quad: Quad, ratio: f32) -> Option<Quad> {
    let points = quad
        .iter()
        .map(|&[x, y]| Point::new(x.round() as i32, y.round() as i32))
        .collect();
    let mut rect = min_area_rect(points)?;
    rect.unclip(f64::from(ratio));
    Some(rect.corners())
}

fn scale_coordinate(value: f32, source_size: usize, dest_size: f64) -> f32 {
    (f64::from(value) * (dest_size / source_size as f64))
        .round_ties_even()
        .clamp(0.0, dest_size) as f32
}

fn box_score(prob: ArrayView2<f32>, corners: Quad) -> f32 {
    let (height, width) = prob.dim();
    let (mut left, mut top) = (f32::INFINITY, f32::INFINITY);
    let (mut right, mut bottom) = (f32::NEG_INFINITY, f32::NEG_INFINITY);
    for [x, y] in corners {
        left = left.min(x);
        right = right.max(x);
        top = top.min(y);
        bottom = bottom.max(y);
    }
    let left = (left.floor() as usize).min(width - 1);
    let right = (right.ceil() as usize).min(width - 1);
    let top = (top.floor() as usize).min(height - 1);
    let bottom = (bottom.ceil() as usize).min(height - 1);
    let mut mask = GrayImage::new((right - left + 1) as u32, (bottom - top + 1) as u32);
    let points =
        corners.map(|[x, y]| Point::new((x - left as f32) as i32, (y - top as f32) as i32));
    draw_polygon_mut(&mut mask, &points, Luma([1]));
    let mut sum = 0.0;
    let mut count = 0;
    for (x, y, &Luma([value])) in mask.enumerate_pixels() {
        if value != 0 {
            sum += f64::from(prob[[top + y as usize, left + x as usize]]);
            count += 1;
        }
    }
    (sum / f64::from(count)) as f32
}

struct Rectangle {
    axis: [f64; 2],
    min: [f64; 2],
    max: [f64; 2],
}

impl Rectangle {
    fn short_side(&self) -> f64 {
        (self.max[0] - self.min[0]).min(self.max[1] - self.min[1])
    }

    /// Reproduces PaddleX `unclip`: pyclipper offsets the integer-truncated box by
    /// `area * ratio / perimeter` with round joins, and the minimum-area box of the
    /// integer result is kept.
    fn unclip(&mut self, ratio: f64) {
        let width = self.max[0] - self.min[0];
        let height = self.max[1] - self.min[1];
        let distance = width * height * ratio / (2.0 * (width + height));
        let quad = self
            .corners()
            .map(|[x, y]| [f64::from(x as i32), f64::from(y as i32)]);
        let area: f64 = (0..4)
            .map(|i| quad[i][0] * quad[(i + 1) % 4][1] - quad[(i + 1) % 4][0] * quad[i][1])
            .sum();
        let sign = if area < 0.0 { -1.0 } else { 1.0 };
        let normal = |i: usize| {
            let (a, b) = (quad[i], quad[(i + 1) % 4]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let length = dx.hypot(dy);
            [sign * dy / length, -sign * dx / length]
        };
        // Clipper's default arc tolerance of 0.25 sets the angular step of round joins.
        let steps_per_rad =
            std::f64::consts::PI / (1.0 - 0.25 / distance).acos() / std::f64::consts::TAU;
        let mut points = Vec::new();
        let mut push = |x: f64, y: f64| {
            points.push(Point::new(clipper_round(x), clipper_round(y)));
        };
        for (i, &[vx, vy]) in quad.iter().enumerate() {
            let (before, after) = (normal((i + 3) % 4), normal(i));
            let (start, end) = (before[1].atan2(before[0]), after[1].atan2(after[0]));
            let mut sweep = end - start;
            while sweep > std::f64::consts::PI {
                sweep -= std::f64::consts::TAU;
            }
            while sweep < -std::f64::consts::PI {
                sweep += std::f64::consts::TAU;
            }
            let count = (sweep.abs() * steps_per_rad) as usize;
            push(vx + before[0] * distance, vy + before[1] * distance);
            for step in 1..=count {
                let angle = start + sweep * step as f64 / (count + 1) as f64;
                push(vx + angle.cos() * distance, vy + angle.sin() * distance);
            }
            push(vx + after[0] * distance, vy + after[1] * distance);
        }
        if let Some(rect) = min_area_rect(points) {
            *self = rect;
        }
    }

    fn corners(&self) -> Quad {
        let [ux, uy] = self.axis;
        let [left, top] = self.min;
        let [right, bottom] = self.max;
        let mut points = [[left, top], [right, top], [right, bottom], [left, bottom]]
            .map(|[x, y]| [(x * ux - y * uy) as f32, (x * uy + y * ux) as f32]);
        points.sort_by(|a, b| a[0].total_cmp(&b[0]));
        if points[0][1] > points[1][1] {
            points.swap(0, 1);
        }
        if points[2][1] > points[3][1] {
            points.swap(2, 3);
        }
        [points[0], points[2], points[3], points[1]]
    }
}

fn clipper_round(value: f64) -> i32 {
    if value < 0.0 {
        (value - 0.5) as i32
    } else {
        (value + 0.5) as i32
    }
}

fn min_area_rect(points: Vec<Point<i32>>) -> Option<Rectangle> {
    let hull = convex_hull(points);
    if hull.len() < 3 {
        return None;
    }

    let mut best_area = f64::INFINITY;
    let mut best = None;
    let mut supports = [0; 3];
    for (index, &start) in hull.iter().enumerate() {
        let end = hull[(index + 1) % hull.len()];
        let dx = i64::from(end.x) - i64::from(start.x);
        let dy = i64::from(end.y) - i64::from(start.y);
        let length = (dx as f64).hypot(dy as f64);
        let directions = [[dx, dy], [-dx, -dy], [-dy, dx]];
        let project =
            |point: Point<i32>, [x, y]: [i64; 2]| i64::from(point.x) * x + i64::from(point.y) * y;
        for (support, direction) in supports.iter_mut().zip(directions) {
            let projection = |point| project(point, direction);
            if index == 0 {
                *support = (0..hull.len())
                    .max_by_key(|&i| projection(hull[i]))
                    .unwrap();
            }
            // As the edge rotates around the convex hull, its support points only advance.
            loop {
                let next = (*support + 1) % hull.len();
                if projection(hull[next]) <= projection(hull[*support]) {
                    break;
                }
                *support = next;
            }
        }
        let min_x = -project(hull[supports[1]], directions[1]);
        let max_x = project(hull[supports[0]], directions[0]);
        let min_y = project(start, directions[2]);
        let max_y = project(hull[supports[2]], directions[2]);
        let area = (max_x - min_x) as f64 / length * ((max_y - min_y) as f64 / length);
        if area < best_area {
            best_area = area;
            best = Some(Rectangle {
                axis: [dx as f64 / length, dy as f64 / length],
                min: [min_x as f64 / length, min_y as f64 / length],
                max: [max_x as f64 / length, max_y as f64 / length],
            });
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::{min_area_rect, unclip_quad};
    use imageproc::point::Point;

    #[test]
    fn unclip_quad_grows_a_box_like_a_detected_one() {
        // 100x20: offset = 2000 * 1.5 / 240 = 12.5 px on every side.
        let quad = unclip_quad(
            [[10.0, 30.0], [110.0, 30.0], [110.0, 50.0], [10.0, 50.0]],
            1.5,
        )
        .unwrap();
        let [[left, top], [right, _], [_, bottom], _] = quad;
        for (actual, expected) in [(left, -2.5), (top, 17.5), (right, 122.5), (bottom, 62.5)] {
            assert!((actual - expected).abs() <= 1.0, "{quad:?}");
        }
    }

    #[test]
    fn min_area_rect_of_axis_square() {
        let points = [
            Point::new(4, 2),
            Point::new(8, 2),
            Point::new(8, 6),
            Point::new(4, 6),
        ];
        let rect = min_area_rect(points.to_vec()).unwrap();
        assert_eq!(rect.short_side(), 4.0);
        assert_eq!(
            rect.corners(),
            [[4.0, 2.0], [8.0, 2.0], [8.0, 6.0], [4.0, 6.0]]
        );
    }

    #[test]
    fn min_area_rect_of_45deg_square() {
        let points = [
            Point::new(5, 2),
            Point::new(8, 5),
            Point::new(5, 8),
            Point::new(2, 5),
        ];
        let rect = min_area_rect(points.to_vec()).unwrap();
        assert!((rect.short_side() - 18.0_f64.sqrt()).abs() < 1e-6);
        let corners = rect.corners();
        for point in points {
            assert!(corners
                .iter()
                .any(|[x, y]| (*x - point.x as f32).abs() < 1e-5
                    && (*y - point.y as f32).abs() < 1e-5));
        }
    }
}
