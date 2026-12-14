//! Token features per `kaggle/field_model/FEATURES.md` (reference:
//! `tools/field_features.py`). Character classes come from tables generated from
//! Python's Unicode 15.0 database; arithmetic follows the Python order in f64.

use crate::unicode_tables as tables;
use ocr_core::OcrError;
use unicode_normalization::UnicodeNormalization;

pub const MAX_TOKENS: usize = 512;
pub const MAX_GRAMS: usize = 48;
pub const BUCKETS: u32 = 2048;
pub const NUMERIC_SIZE: usize = 14;
pub const SCRIPTS: [&str; 10] = [
    "unknown",
    "latin",
    "en",
    "cyrillic",
    "eslav",
    "arabic",
    "ch",
    "korean",
    "devanagari",
    "greek",
];

/// One OCR line in the orientation-corrected frame.
#[derive(Debug, Clone)]
pub struct PageLine<'a> {
    pub text: &'a str,
    /// `[top_left, top_right, bottom_right, bottom_left]`.
    pub quad: [[f64; 2]; 4],
    pub conf: f64,
    pub script: Option<&'a str>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub text: String,
    pub line_id: usize,
    pub grams: Vec<i64>,
    pub numeric: [f64; NUMERIC_SIZE],
    pub script_id: i64,
}

fn in_ranges(table: &[(u32, u32)], c: char) -> bool {
    let code = c as u32;
    table
        .binary_search_by(|&(lo, hi)| {
            if hi < code {
                std::cmp::Ordering::Less
            } else if lo > code {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

pub fn is_space(c: char) -> bool {
    in_ranges(tables::WHITESPACE, c)
}

pub fn is_alpha(c: char) -> bool {
    in_ranges(tables::ALPHA, c)
}

pub fn is_decimal(c: char) -> bool {
    in_ranges(tables::DECIMAL, c)
}

fn script_of_letter(c: char) -> usize {
    let code = c as u32;
    match tables::SCRIPT.binary_search_by(|&(lo, hi, _)| {
        if hi < code {
            std::cmp::Ordering::Less
        } else if lo > code {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    }) {
        Ok(index) => tables::SCRIPT[index].2 as usize,
        Err(_) => 0,
    }
}

fn char_width(c: char) -> f64 {
    if in_ranges(tables::COMBINING, c) {
        0.0
    } else if in_ranges(tables::WIDE, c) {
        1.8
    } else if "ilI.,:;!|’".contains(c) {
        0.52
    } else if is_space(c) {
        0.60
    } else if "MwWM".contains(c) {
        1.45
    } else {
        1.0
    }
}

/// Python `str.split()` semantics: maximal runs of non-whitespace scalars.
pub fn split_words(text: &str) -> impl Iterator<Item = &str> {
    text.split(is_space).filter(|word| !word.is_empty())
}

/// Tokens of one line with their axis-aligned boxes `(x0, y0, x1, y1)`.
pub fn estimate_tokens(text: &str, quad: &[[f64; 2]; 4]) -> Vec<(String, [f64; 4])> {
    let [tl, tr, br, bl] = *quad;
    let chars: Vec<char> = text.chars().collect();
    let mut positions = Vec::with_capacity(chars.len() + 1);
    positions.push(0.0f64);
    for &c in &chars {
        let last = *positions.last().unwrap();
        positions.push(last + char_width(c));
    }
    let total = *positions.last().unwrap();
    let denominator = if total == 0.0 { 1.0 } else { total };
    let at = |a: [f64; 2], b: [f64; 2], fraction: f64| {
        [
            a[0] + fraction * (b[0] - a[0]),
            a[1] + fraction * (b[1] - a[1]),
        ]
    };
    let mut tokens = Vec::new();
    let mut start = None;
    for index in 0..=chars.len() {
        let space = index == chars.len() || is_space(chars[index]);
        match (start, space) {
            (None, false) => start = Some(index),
            (Some(begin), true) => {
                let left = positions[begin] / denominator;
                let right = positions[index] / denominator;
                let points = [
                    at(tl, tr, left),
                    at(tl, tr, right),
                    at(bl, br, right),
                    at(bl, br, left),
                ];
                let xs = points.map(|p| p[0]);
                let ys = points.map(|p| p[1]);
                let min = |v: [f64; 4]| v.into_iter().fold(f64::INFINITY, f64::min);
                let max = |v: [f64; 4]| v.into_iter().fold(f64::NEG_INFINITY, f64::max);
                tokens.push((
                    chars[begin..index].iter().collect(),
                    [min(xs), min(ys), max(xs), max(ys)],
                ));
                start = None;
            }
            _ => {}
        }
    }
    tokens
}

/// Hashed character n-grams of a token (FNV-1a over NFC + lowercase + `^`/`$`).
pub fn char_buckets(text: &str) -> Vec<i64> {
    let lowered: String = text.nfc().collect::<String>().to_lowercase();
    let marked: Vec<char> = std::iter::once('^')
        .chain(lowered.chars())
        .chain(std::iter::once('$'))
        .collect();
    let mut result = Vec::new();
    let mut buffer = [0u8; 4];
    for size in 1..=3usize {
        if marked.len() < size {
            continue;
        }
        for start in 0..=marked.len() - size {
            let mut value: u32 = 2166136261;
            for &c in &marked[start..start + size] {
                for &byte in c.encode_utf8(&mut buffer).as_bytes() {
                    value = (value ^ byte as u32).wrapping_mul(16777619);
                }
            }
            result.push((value % BUCKETS + 1) as i64);
        }
    }
    let half = MAX_GRAMS / 2;
    if result.len() > MAX_GRAMS {
        let tail = result.split_off(result.len() - half);
        result.truncate(half);
        result.extend(tail);
    }
    result
}

pub fn script_id(line_script: Option<&str>, page_script: &str, text: &str) -> i64 {
    let declared = line_script.unwrap_or(page_script);
    if let Some(index) = SCRIPTS.iter().position(|&name| name == declared) {
        return index as i64;
    }
    let mut counts = [0usize; SCRIPTS.len()];
    for c in text.chars().filter(|&c| is_alpha(c)) {
        counts[script_of_letter(c)] += 1;
    }
    let mut best = 0;
    for (index, &count) in counts.iter().enumerate() {
        if count > counts[best] {
            best = index;
        }
    }
    best as i64
}

fn clip(value: f64) -> f64 {
    let low = if 0.0 > value { 0.0 } else { value };
    if 1.0 < low {
        1.0
    } else {
        low
    }
}

/// Encode a page's lines in the CLI's orientation-corrected coordinate frame.
pub fn page_features(
    width: f64,
    height: f64,
    page_script: &str,
    lines: &[PageLine],
) -> Result<Vec<Token>, OcrError> {
    if !(width > 0.0 && height > 0.0) {
        return Err(OcrError::Model(
            "expected positive corrected image dimensions".into(),
        ));
    }
    let aspect = (width / height).min(2.0) / 2.0;
    let mut tokens = Vec::new();
    for (line_id, line) in lines.iter().enumerate() {
        let script = script_id(line.script, page_script, line.text);
        for (text, [x0, y0, x1, y1]) in estimate_tokens(line.text, &line.quad) {
            if tokens.len() == MAX_TOKENS {
                return Ok(tokens);
            }
            let (x0, y0, x1, y1) = (
                clip(x0 / width),
                clip(y0 / height),
                clip(x1 / width),
                clip(y1 / height),
            );
            let size = text.chars().count() as f64;
            let count = |predicate: &dyn Fn(char) -> bool| {
                text.chars().filter(|&c| predicate(c)).count() as f64 / size
            };
            let numeric = [
                count(&is_decimal),
                count(&|c| in_ranges(tables::UPPER, c)),
                count(&is_alpha),
                count(&|c| in_ranges(tables::PUNCT, c)),
                size.min(16.0) / 16.0,
                x0,
                y0,
                x1,
                y1,
                x1 - x0,
                y1 - y0,
                line_id.min(MAX_TOKENS - 1) as f64 / (MAX_TOKENS - 1) as f64,
                aspect,
                line.conf,
            ];
            tokens.push(Token {
                grams: char_buckets(&text),
                text,
                line_id,
                numeric,
                script_id: script,
            });
        }
    }
    Ok(tokens)
}

/// The f64 a JSON reader gets for an f32 the CLI prints (shortest round-trip form).
pub fn json_f64(value: f32) -> f64 {
    value.to_string().parse().unwrap_or(value as f64)
}
