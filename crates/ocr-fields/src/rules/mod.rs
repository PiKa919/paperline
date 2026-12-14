//! Rule extraction from OCR lines in the orientation-corrected frame.
//!
//! This ports `tools/fields_hybrid.py` and its `fields_baseline.py` fallbacks.
//! Candidate feature order is documented in `crates/ocr-fields/SCORER.md`.

mod address;
mod dates;
mod doctype;
mod holder;
mod issuer;
mod receipt;
mod regex;
mod rows;
mod text;

use ocr_core::{OcrError, OcrOutput, Timings};
use rows::{median_height, rows_of, Row};
use serde::{Deserialize, Serialize};
use text::{fold, trim};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PageLine {
    pub text: String,
    /// Points in top-left, top-right, bottom-right, bottom-left order.
    pub quad: [[f64; 2]; 4],
    #[serde(rename(serialize = "conf"), alias = "conf")]
    pub confidence: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RulesPage {
    /// Width and height in the corrected frame, after EXIF and page rotation.
    pub image_size: (u32, u32),
    pub script: String,
    pub lines: Vec<PageLine>,
}

impl RulesPage {
    pub fn from_ocr(image: &[u8], output: &OcrOutput) -> Result<Self, OcrError> {
        let (width, height) = crate::exif_size(image)?;
        let json_f64 = crate::features::json_f64;
        Ok(Self {
            image_size: crate::corrected_size(width, height, output.page_rotation),
            script: output.script.clone(),
            lines: output
                .lines
                .iter()
                .map(|line| PageLine {
                    text: line.text.clone(),
                    quad: line.quad.map(|[x, y]| [json_f64(x), json_f64(y)]),
                    confidence: json_f64(line.conf),
                })
                .collect(),
        })
    }

    /// The hybrid adapter's output: OCR lines and timings, plus the selected rules fields.
    pub fn extract_fields(
        &self,
        ocr_timings: Option<Timings>,
        page_rotation: Option<u16>,
    ) -> RulesExtraction<'_> {
        let start = crate::web_time::now_ms();
        let RulesOutput {
            doc_type, fields, ..
        } = extract_rules(self);
        RulesExtraction {
            doc_type,
            fields,
            lines: &self.lines,
            page_rotation,
            timings_ms: RulesTimings {
                ocr: ocr_timings,
                fields_ms: crate::web_time::now_ms() - start,
            },
        }
    }
}

#[derive(Serialize)]
pub struct RulesExtraction<'a> {
    pub doc_type: String,
    pub fields: RuleFields,
    pub lines: &'a [PageLine],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_rotation: Option<u16>,
    pub timings_ms: RulesTimings,
}

#[derive(Serialize)]
pub struct RulesTimings {
    #[serde(flatten)]
    ocr: Option<Timings>,
    fields_ms: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct RulesOutput {
    pub doc_type: String,
    pub fields: RuleFields,
    pub candidates: Candidates,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct RuleFields {
    pub holder_name: Option<String>,
    pub address: Option<Vec<String>>,
    pub issuer: Option<String>,
    pub document_date: Option<String>,
    pub total: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
pub struct Candidates {
    pub address: Vec<AddressCandidate>,
    pub issuer: Vec<IssuerCandidate>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct AddressCandidate {
    pub lines: Vec<String>,
    pub name: Option<String>,
    pub rule_score: f64,
    pub features: Vec<f32>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct IssuerCandidate {
    pub text: String,
    pub rule_score: f64,
    pub features: Vec<f32>,
}

/// Extract fields and ranked candidates from a page of OCR lines.
pub fn extract_rules(page: &RulesPage) -> RulesOutput {
    let height = f64::from(page.image_size.1).max(1.0);
    let lines: Vec<_> = page
        .lines
        .iter()
        .enumerate()
        .filter(|(_, line)| !trim(&line.text).is_empty())
        .map(|(id, line)| Row::line(id, line))
        .collect();
    let rows = rows_of(&lines);
    let median = median_height(&rows);
    let baseline = issuer::baseline_issuers(&lines, height);
    let baseline_issuer = baseline.first().map(|&(row, _)| row);
    let raw_addresses = address::candidates_of(&rows);
    if doctype::baseline_receipt(&page.lines)
        && !doctype::has_letter_keywords(&rows, height, median)
        && !address::strong_named(&rows, &raw_addresses, height, median)
    {
        let issuer = baseline_issuer.map(|row| issuer::receipt_issuer_text(&lines, row));
        let issuer_candidates =
            issuer::receipt_candidates(&lines, height, &baseline, issuer.as_deref());
        return RulesOutput {
            doc_type: "receipt".to_owned(),
            fields: RuleFields {
                holder_name: None,
                address: receipt::address(&lines, baseline_issuer),
                issuer,
                document_date: dates::receipt_date(&lines, height),
                total: receipt::total(&lines),
            },
            candidates: Candidates {
                address: Vec::new(),
                issuer: issuer_candidates,
            },
        };
    }

    let issuer_row =
        baseline_issuer.and_then(|line| rows.iter().position(|row| row.parts.contains(&line.id)));
    let (holder_name, address, address_candidates) = if raw_addresses.is_empty() {
        let (name, address) = holder::fallback_holder(page, &lines);
        (name, address, Vec::new())
    } else {
        address::ranked_addresses(&rows, &raw_addresses, height, median, issuer_row)
    };

    let holder_folded = holder_name.as_deref().map(fold);
    let holder_rows: Vec<_> = rows
        .iter()
        .map(|row| {
            holder_folded
                .as_ref()
                .is_some_and(|name| row.folded.ends_with(name))
                || address
                    .as_ref()
                    .is_some_and(|lines| lines.contains(&address::clean_address_line(&row.text)))
        })
        .collect();
    let (issuer, issuer_candidates) = issuer::issuer_of(&rows, height, &holder_rows);
    RulesOutput {
        doc_type: doctype::doc_type(&rows, height, median),
        fields: RuleFields {
            holder_name,
            address,
            issuer,
            document_date: dates::document_date(&lines, height),
            total: None,
        },
        candidates: Candidates {
            address: address_candidates,
            issuer: issuer_candidates,
        },
    }
}
