//! Assembler and validators: span texts to typed values, per spec §Output shape.

use crate::decode::{
    best_span, chain_lines, decode, field_index, span_text, Decoded, Span, DOC_TYPES, TAG_COUNT,
};
use crate::features::Token;
use crate::features::MAX_TOKENS;
use crate::model::Logits;
use ocr_core::{OcrOutput, Quad, Timings};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DocType {
    pub value: String,
    pub confidence: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Field {
    pub value: String,
    pub confidence: f32,
    /// OCR line ids, in field order.
    pub lines: Vec<usize>,
    /// The span text a typed value (date, amount) was parsed from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Fields {
    pub holder_name: Option<Field>,
    /// The holder's address, or the merchant's for receipts; lines joined by `\n`.
    pub address: Option<Field>,
    pub issuer: Option<Field>,
    /// ISO `YYYY-MM-DD` when the span parses (day-first by default).
    pub document_date: Option<Field>,
    pub total: Option<Field>,
    pub amount_due: Option<Field>,
    pub due_date: Option<Field>,
    pub account_no: Option<Field>,
    pub iban: Option<Field>,
    pub billing_period: Option<Field>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OutLine {
    pub id: usize,
    pub text: String,
    pub quad: Quad,
    pub conf: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ExtractTimings {
    pub decode_ms: f64,
    pub orientation_ms: f64,
    pub det_ms: f64,
    pub rec_ms: f64,
    /// Featurise, field model and assembly.
    pub fields: f64,
    /// OCR plus fields.
    pub total_ms: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Extraction {
    pub image: String,
    pub script: String,
    pub page_rotation: u16,
    pub doc_type: DocType,
    pub fields: Fields,
    pub lines: Vec<OutLine>,
    pub timings_ms: ExtractTimings,
}

fn softmax_max(logits: &[f32], index: usize) -> f64 {
    let top = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max) as f64;
    let total: f64 = logits.iter().map(|&value| (value as f64 - top).exp()).sum();
    (logits[index] as f64 - top).exp() / total
}

/// Mean probability of each token's original winning tag over the spans.
fn confidence(spans: &[Span], tags: &[usize], tag_logits: &[f32]) -> f64 {
    let mut sum = 0.0;
    let mut count = 0usize;
    for span in spans {
        for i in span.start..span.end {
            sum += softmax_max(&tag_logits[i * TAG_COUNT..(i + 1) * TAG_COUNT], tags[i]);
            count += 1;
        }
    }
    if count == 0 {
        0.0
    } else {
        sum / count as f64
    }
}

fn span_lines(spans: &[Span], line_ids: &[usize]) -> Vec<usize> {
    let mut lines = Vec::new();
    for span in spans {
        for &line in &line_ids[span.start..span.end] {
            if lines.last() != Some(&line) && !lines.contains(&line) {
                lines.push(line);
            }
        }
    }
    lines
}

// ------------------------------------------------------------------ dates

const MONTHS: [&str; 12] = [
    "jan january januar janvier enero gennaio januari janeiro stycznia leden ιαν",
    "feb february februar février fevrier febrero febbraio februari fevereiro luty",
    "mar march märz maerz mars marzo maart março mac marca",
    "apr april avril abril aprile",
    "may mai mayo maggio mei maio maja",
    "jun june juni juin junio giugno junho czerwca",
    "jul july juli juillet julio luglio julho lipca",
    "aug august août aout agosto augustus ogos ago sierpnia",
    "sep sept september septembre septiembre settembre setembro września",
    "oct october oktober octobre octubre ottobre outubro okt października",
    "nov november novembre noviembre novembro listopada",
    "dec december dezember décembre decembre diciembre dicembre desember dezembro dis grudnia",
];

fn month_number(word: &str) -> Option<u32> {
    let word = word.to_lowercase();
    MONTHS
        .iter()
        .position(|names| names.split(' ').any(|name| name == word))
        .map(|index| index as u32 + 1)
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        _ => 0,
    }
}

fn valid(year: i32, month: u32, day: u32) -> Option<(i32, u32, u32)> {
    ((1900..=2099).contains(&year)
        && (1..=12).contains(&month)
        && day >= 1
        && day <= days_in_month(year, month))
    .then_some((year, month, day))
}

fn year_of(digits: &str) -> Option<i32> {
    let value: i32 = digits.parse().ok()?;
    match digits.len() {
        2 => Some(2000 + value),
        4 => Some(value),
        _ => None,
    }
}

enum Atom<'a> {
    Number(&'a str),
    Word(&'a str),
}

/// The first date in a span: `Y-M-D`, day-first `D.M.Y` (month-first only when the day
/// cannot be a month), `D Month Y` or `Month D, Y`, with EU separators.
pub fn parse_date(text: &str) -> Option<String> {
    let mut atoms = Vec::new();
    let mut start = None;
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    for index in 0..=chars.len() {
        let (offset, c) = chars.get(index).copied().unwrap_or((text.len(), ' '));
        let kind = if c.is_ascii_digit() {
            1
        } else if c.is_alphabetic() {
            2
        } else {
            0
        };
        if let Some((begin, begin_kind)) = start {
            if kind != begin_kind {
                let part = &text[begin..offset];
                atoms.push(if begin_kind == 1 {
                    Atom::Number(part)
                } else {
                    Atom::Word(part)
                });
                start = None;
            }
        }
        if start.is_none() && kind != 0 {
            start = Some((offset, kind));
        }
    }
    atoms
        .windows(3)
        .find_map(date_window)
        .map(|(year, month, day)| format!("{year:04}-{month:02}-{day:02}"))
}

fn date_window(window: &[Atom]) -> Option<(i32, u32, u32)> {
    match window {
        [Atom::Number(a), Atom::Number(b), Atom::Number(c)] => {
            if a.len() == 4 && b.len() <= 2 && c.len() <= 2 {
                valid(a.parse().ok()?, b.parse().ok()?, c.parse().ok()?)
            } else if a.len() <= 2 && b.len() <= 2 {
                let (first, second): (u32, u32) = (a.parse().ok()?, b.parse().ok()?);
                let year = year_of(c)?;
                valid(year, second, first).or_else(|| valid(year, first, second))
            } else {
                None
            }
        }
        [Atom::Number(day), Atom::Word(month), Atom::Number(year)] if day.len() <= 2 => {
            valid(year_of(year)?, month_number(month)?, day.parse().ok()?)
        }
        [Atom::Word(month), Atom::Number(day), Atom::Number(year)]
            if day.len() <= 2 && year.len() == 4 =>
        {
            valid(year_of(year)?, month_number(month)?, day.parse().ok()?)
        }
        _ => None,
    }
}

// ------------------------------------------------------------------ amounts

/// A printed amount as a canonical decimal: when "," and "." both occur the last one
/// is the decimal mark; a lone mark followed by exactly three digits groups thousands,
/// by one or two digits it is the decimal mark.
pub fn parse_amount(printed: &str) -> Option<String> {
    let text: String = printed
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '+')
        .collect();
    let (negative, digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.as_str()),
    };
    if digits.is_empty()
        || !digits
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == ',')
        || !digits.starts_with(|c: char| c.is_ascii_digit())
        || !digits.ends_with(|c: char| c.is_ascii_digit())
    {
        return None;
    }
    let marks: Vec<char> = digits.chars().filter(|c| *c == '.' || *c == ',').collect();
    let grouped = |head: &str, mark: char| {
        let mut parts = head.split(mark);
        let first = parts.next().unwrap_or("");
        (1..=3).contains(&first.len()) && parts.all(|part| part.len() == 3)
    };
    let number = if marks.is_empty() {
        digits.to_string()
    } else if marks.contains(&'.') && marks.contains(&',') {
        let decimal = *marks.last().unwrap();
        let grouping = if decimal == '.' { ',' } else { '.' };
        let (head, tail) = digits.rsplit_once(decimal)?;
        if !grouped(head, grouping) {
            return None;
        }
        format!("{}.{tail}", head.replace(grouping, ""))
    } else {
        let mark = marks[0];
        let parts: Vec<&str> = digits.split(mark).collect();
        let last = parts.last().unwrap().len();
        if parts.len() > 2 || last == 3 {
            if !grouped(digits, mark) {
                return None;
            }
            parts.concat()
        } else if last == 1 || last == 2 {
            format!("{}.{}", parts[0], parts[1])
        } else {
            return None;
        }
    };
    Some(if negative {
        format!("-{number}")
    } else {
        number
    })
}

/// The last amount-like run in a span (digits with `.`/`,` marks and grouping spaces).
pub fn amount_in(text: &str) -> Option<(String, String)> {
    let mut runs: Vec<String> = Vec::new();
    let mut current = String::new();
    let chars: Vec<char> = text.chars().collect();
    for (index, &c) in chars.iter().enumerate() {
        let joins_group = c == ' '
            && current.ends_with(|d: char| d.is_ascii_digit())
            && chars[index + 1..]
                .iter()
                .take_while(|d| d.is_ascii_digit())
                .count()
                == 3
            && chars.get(index + 4).map_or(true, |d| !d.is_ascii_digit());
        if c.is_ascii_digit() || ((c == '.' || c == ',') && !current.is_empty()) || joins_group {
            current.push(c);
        } else {
            if !current.is_empty() {
                runs.push(std::mem::take(&mut current));
            }
            if c == '-' {
                current.push(c);
            }
        }
    }
    if !current.is_empty() {
        runs.push(current);
    }
    runs.into_iter().rev().find_map(|run| {
        let printed = run.trim_end_matches(['.', ',']).to_string();
        parse_amount(&printed).map(|value| (value, printed))
    })
}

// ------------------------------------------------------------------ page

pub struct Page<'a> {
    pub ocr: &'a OcrOutput,
    pub tokens: &'a [Token],
    pub logits: &'a Logits,
}

/// Decode with the reference rules, then type, validate and threshold the fields.
pub fn assemble(page: &Page, threshold: f64, fields_ms: f64) -> (Decoded, Extraction) {
    let tokens = page.tokens;
    let texts: Vec<&str> = tokens.iter().map(|token| token.text.as_str()).collect();
    let line_ids: Vec<usize> = tokens.iter().map(|token| token.line_id).collect();
    let logits = page.logits;
    let decoded = decode(
        &texts,
        &line_ids,
        &logits.tags,
        &logits.links,
        MAX_TOKENS,
        &logits.doc,
    );
    let tags = &decoded.tags;
    let by_start = |start: usize| {
        *decoded
            .spans
            .iter()
            .find(|span| span.start == start)
            .unwrap()
    };

    let keep = |field: Field| (field.confidence as f64 >= threshold).then_some(field);
    let assemble_span = |span: Span, typed: &dyn Fn(&str) -> Option<String>| -> Option<Field> {
        let raw = span_text(&span, &texts);
        let value = typed(&raw)?;
        keep(Field {
            confidence: confidence(&[span], tags, &logits.tags) as f32,
            lines: span_lines(&[span], &line_ids),
            raw: (value != raw).then_some(raw),
            value,
        })
    };
    let single = |name: &str, typed: &dyn Fn(&str) -> Option<String>| -> Option<Field> {
        let span = best_span(&decoded.spans, field_index(name), &logits.tags)?;
        assemble_span(span, typed)
    };
    let text = |raw: &str| Some(raw.to_string());
    let date = |raw: &str| Some(parse_date(raw).unwrap_or_else(|| raw.to_string()));
    let amount = |raw: &str| amount_in(raw).map(|(value, _)| value);
    let compact = |raw: &str| Some(raw.split_whitespace().collect::<String>().to_uppercase());

    let address = if decoded.address_chain.is_empty() {
        None
    } else {
        let spans: Vec<Span> = decoded
            .address_chain
            .iter()
            .map(|&start| by_start(start))
            .collect();
        let lines = chain_lines(&decoded.address_chain, &decoded.spans, &texts, &line_ids);
        keep(Field {
            value: lines
                .iter()
                .map(|(_, text)| text.as_str())
                .collect::<Vec<_>>()
                .join("\n"),
            confidence: confidence(&spans, tags, &logits.tags) as f32,
            lines: lines.iter().map(|(line, _)| *line).collect(),
            raw: None,
        })
    };
    let fields = Fields {
        holder_name: decoded
            .holder_name
            .and_then(|span| assemble_span(span, &text)),
        address,
        issuer: single("ISSUER", &text),
        document_date: single("DOC_DATE", &date),
        total: single("TOTAL", &amount),
        amount_due: single("AMOUNT_DUE", &amount),
        due_date: single("DUE_DATE", &date),
        account_no: single("ACCOUNT_NO", &text),
        iban: single("IBAN", &compact),
        billing_period: single("BILLING_PERIOD", &text),
    };
    let ocr = page.ocr;
    let Timings {
        decode_ms,
        orientation_ms,
        det_ms,
        rec_ms,
        total_ms,
    } = ocr.timings_ms;
    let extraction = Extraction {
        image: ocr.image.clone(),
        script: ocr.script.clone(),
        page_rotation: ocr.page_rotation,
        doc_type: DocType {
            value: DOC_TYPES[decoded.doc_type].to_string(),
            confidence: softmax_max(&logits.doc, decoded.doc_type) as f32,
        },
        fields,
        lines: ocr
            .lines
            .iter()
            .enumerate()
            .map(|(id, line)| OutLine {
                id,
                text: line.text.clone(),
                quad: line.quad,
                conf: line.conf,
            })
            .collect(),
        timings_ms: ExtractTimings {
            decode_ms,
            orientation_ms,
            det_ms,
            rec_ms,
            fields: fields_ms,
            total_ms: total_ms + fields_ms,
        },
    };
    (decoded, extraction)
}
