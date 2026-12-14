use super::{
    text::{fcmp, fold, trim},
    PageLine,
};

#[derive(Debug)]
pub(super) struct Row {
    pub(super) id: usize,
    pub(super) parts: Vec<usize>,
    pub(super) text: String,
    pub(super) folded: String,
    pub(super) x0: f64,
    pub(super) x1: f64,
    pub(super) y0: f64,
    pub(super) y1: f64,
    pub(super) height: f64,
    pub(super) cy: f64,
}

impl Row {
    pub(super) fn line(id: usize, line: &PageLine) -> Self {
        let xs = line.quad.map(|[x, _]| x);
        let ys = line.quad.map(|[_, y]| y);
        let x0 = xs.into_iter().reduce(f64::min).unwrap();
        let x1 = xs.into_iter().reduce(f64::max).unwrap();
        let y0 = ys.into_iter().reduce(f64::min).unwrap();
        let y1 = ys.into_iter().reduce(f64::max).unwrap();
        let [tl, tr, br, bl] = line.quad;
        let height = ((bl[1] - tl[1]) + (br[1] - tr[1])) / 2.0;
        Self {
            id,
            parts: vec![id],
            text: line.text.clone(),
            folded: fold(&line.text),
            x0,
            x1,
            y0,
            y1,
            height: if height == 0.0 { y1 - y0 } else { height },
            cy: (y0 + y1) / 2.0,
        }
    }

    pub(super) fn same_row(&self, other: &Self) -> bool {
        let overlap = self.y1.min(other.y1) - self.y0.max(other.y0);
        overlap >= 0.5 * (self.y1 - self.y0).min(other.y1 - other.y0)
    }
}

pub(super) fn median_height(rows: &[Row]) -> f64 {
    let mut heights: Vec<_> = rows.iter().map(|row| row.height).collect();
    heights.sort_by(|a, b| fcmp(*a, *b));
    heights.get(heights.len() / 2).copied().unwrap_or(1.0)
}

pub(super) fn rows_of(lines: &[Row]) -> Vec<Row> {
    let mut ordered: Vec<_> = lines.iter().collect();
    ordered.sort_by(|a, b| fcmp(a.x0, b.x0));
    let mut groups: Vec<Vec<&Row>> = Vec::new();
    for line in ordered {
        let group = groups.iter_mut().find(|group| {
            let last = group.last().unwrap();
            let height = last.height.max(line.height);
            let gap = line.x0 - last.x1;
            let ratio = line.height / if last.height == 0.0 { 1.0 } else { last.height };
            (-0.5 * height..=1.6 * height).contains(&gap)
                && (0.6..=1.6).contains(&ratio)
                && (line.cy - last.cy).abs() <= 0.35 * height
        });
        if let Some(group) = group {
            group.push(line);
        } else {
            groups.push(vec![line]);
        }
    }
    let mut rows: Vec<_> = groups
        .into_iter()
        .enumerate()
        .map(|(id, group)| {
            let text = group
                .iter()
                .map(|part| trim(&part.text))
                .collect::<Vec<_>>()
                .join(" ");
            let x0 = group[0].x0;
            let x1 = group.iter().map(|part| part.x1).reduce(f64::max).unwrap();
            let y0 = group.iter().map(|part| part.y0).reduce(f64::min).unwrap();
            let y1 = group.iter().map(|part| part.y1).reduce(f64::max).unwrap();
            let height = group
                .iter()
                .map(|part| part.height)
                .reduce(f64::max)
                .unwrap();
            Row {
                id,
                parts: group.iter().map(|part| part.id).collect(),
                folded: fold(&text),
                text,
                x0,
                x1,
                y0,
                y1,
                height,
                cy: (y0 + y1) / 2.0,
            }
        })
        .collect();
    rows.sort_by(|a, b| fcmp(a.y0, b.y0).then_with(|| fcmp(a.x0, b.x0)));
    rows
}
