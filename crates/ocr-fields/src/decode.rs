//! Constrained decoding equivalent to `tools/field_metrics.py` (`decode_spans`,
//! `decode_links`, `read_fields`), including its float32 span scores and tie-breaks.

use crate::features::split_words;
use std::collections::{HashMap, HashSet};
use unicode_normalization::UnicodeNormalization;

pub const FIELDS: [&str; 11] = [
    "HOLDER_NAME",
    "HOLDER_ADDRESS",
    "ISSUER",
    "ISSUER_ADDRESS",
    "DOC_DATE",
    "ACCOUNT_NO",
    "IBAN",
    "AMOUNT_DUE",
    "DUE_DATE",
    "BILLING_PERIOD",
    "TOTAL",
];
pub const TAG_COUNT: usize = 1 + 2 * FIELDS.len();
pub const DOC_TYPES: [&str; 9] = [
    "bank_statement",
    "utility_bill",
    "tax_document",
    "residence_certificate",
    "insurance",
    "government_letter",
    "id_document",
    "other",
    "receipt",
];

pub fn field_index(name: &str) -> usize {
    FIELDS
        .iter()
        .position(|&field| field == name)
        .expect("known field")
}

/// Tag id for `B-<field>` (`inside = false`) or `I-<field>`.
pub fn tag_id(field: usize, inside: bool) -> usize {
    1 + 2 * field + inside as usize
}

pub fn tag_name(tag: usize) -> String {
    if tag == 0 {
        "O".into()
    } else {
        let bio = if (tag - 1) % 2 == 0 { "B" } else { "I" };
        format!("{bio}-{}", FIELDS[(tag - 1) / 2])
    }
}

/// First-index argmax, as numpy's.
pub fn argmax(values: &[f32]) -> usize {
    let mut best = 0;
    for (index, &value) in values.iter().enumerate() {
        if value > values[best] {
            best = index;
        }
    }
    best
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    /// Exclusive.
    pub end: usize,
    pub field: usize,
}

/// Field spans in start order, merging adjacent tokens of one field on one OCR line.
pub fn decode_spans(tags: &[usize], line_ids: &[usize]) -> Vec<Span> {
    page_spans(tags, line_ids, false)
}

fn page_spans(tags: &[usize], line_ids: &[usize], receipt: bool) -> Vec<Span> {
    let mut spans: Vec<Span> = Vec::new();
    let issuer = field_index("ISSUER");
    let holder = field_index("HOLDER_NAME");
    let is_name = |field| field == issuer || field == holder;
    for (i, &tag) in tags.iter().enumerate() {
        if tag == 0 {
            continue;
        }
        let field = (tag - 1) / 2;
        if let Some(last) = spans.last_mut() {
            let receipt_name = receipt && is_name(last.field) && is_name(field);
            if last.end == i
                && line_ids[last.start] == line_ids[i]
                && (last.field == field || receipt_name)
            {
                last.end = i + 1;
                // A mixed receipt name needs at least one ISSUER token.
                if receipt_name && field == issuer {
                    last.field = issuer;
                }
                continue;
            }
        }
        spans.push(Span {
            start: i,
            end: i + 1,
            field,
        });
    }
    spans
}

pub fn is_address(field: usize) -> bool {
    FIELDS[field] == "HOLDER_ADDRESS" || FIELDS[field] == "ISSUER_ADDRESS"
}

/// NEXT_IN_FIELD edges `(source start, destination start)` between spans of one
/// address field: highest positive score first, ≤1 in and ≤1 out per span, no cycles.
pub fn decode_links(spans: &[Span], score: impl Fn(usize, usize) -> f32) -> Vec<(usize, usize)> {
    let mut candidates = Vec::new();
    for src in spans.iter().filter(|span| is_address(span.field)) {
        for dst in spans {
            if src.start != dst.start && src.field == dst.field {
                let value = score(src.start, dst.start);
                if value > 0.0 {
                    candidates.push((value, src.start, dst.start));
                }
            }
        }
    }
    candidates.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.1.cmp(&b.1))
            .then(a.2.cmp(&b.2))
    });
    let mut next: HashMap<usize, usize> = HashMap::new();
    let mut incoming: HashSet<usize> = HashSet::new();
    let mut edges = Vec::new();
    for (_, src, dst) in candidates {
        if next.contains_key(&src) || incoming.contains(&dst) {
            continue;
        }
        let mut end = dst;
        while let Some(&following) = next.get(&end) {
            end = following;
        }
        if end != src {
            next.insert(src, dst);
            incoming.insert(dst);
            edges.push((src, dst));
        }
    }
    edges
}

/// NFC and whitespace-collapsed text, as `field_metrics.normalized`.
pub fn normalized(text: &str) -> String {
    let nfc: String = text.nfc().collect();
    split_words(&nfc).collect::<Vec<_>>().join(" ")
}

/// Mean of the stronger B/I logit for the field at each token, in float32.
pub fn span_score(span: &Span, tag_logits: &[f32]) -> f32 {
    let begin = tag_id(span.field, false);
    let inside = tag_id(span.field, true);
    let mut sum = 0.0f32;
    for i in span.start..span.end {
        let row = i * TAG_COUNT;
        sum += tag_logits[row + begin].max(tag_logits[row + inside]);
    }
    sum / (span.end - span.start) as f32
}

/// The address chain (span starts in link order) chosen like `read_fields`:
/// the longest chain of the address field, then the largest summed span score.
pub fn address_chain(
    spans: &[Span],
    links: &[(usize, usize)],
    field: usize,
    tag_logits: &[f32],
) -> Vec<usize> {
    let next: HashMap<usize, usize> = links.iter().copied().collect();
    let incoming: HashSet<usize> = links.iter().map(|&(_, dst)| dst).collect();
    let by_start: HashMap<usize, &Span> = spans.iter().map(|span| (span.start, span)).collect();
    let mut best: Option<(usize, f64, Vec<usize>)> = None;
    for span in spans {
        if span.field != field || incoming.contains(&span.start) {
            continue;
        }
        let mut chain = vec![span.start];
        while let Some(&following) = next.get(chain.last().unwrap()) {
            chain.push(following);
        }
        let total: f64 = chain
            .iter()
            .map(|start| span_score(by_start[start], tag_logits) as f64)
            .sum();
        let better = match &best {
            None => true,
            Some((length, score, _)) => (chain.len(), total) > (*length, *score),
        };
        if better {
            best = Some((chain.len(), total, chain));
        }
    }
    best.map(|(_, _, chain)| chain).unwrap_or_default()
}

/// The highest-scoring span of a field (first on ties).
pub fn best_span(spans: &[Span], field: usize, tag_logits: &[f32]) -> Option<Span> {
    let mut best: Option<(f32, Span)> = None;
    for span in spans.iter().filter(|span| span.field == field) {
        let score = span_score(span, tag_logits);
        if best.map_or(true, |(top, _)| score > top) {
            best = Some((score, *span));
        }
    }
    best.map(|(_, span)| span)
}

pub fn span_text(span: &Span, texts: &[&str]) -> String {
    normalized(&texts[span.start..span.end].join(" "))
}

/// Address lines: the chain's span texts joined per consecutive OCR line.
pub fn chain_lines(
    chain: &[usize],
    spans: &[Span],
    texts: &[&str],
    line_ids: &[usize],
) -> Vec<(usize, String)> {
    let by_start: HashMap<usize, &Span> = spans.iter().map(|span| (span.start, span)).collect();
    let mut lines: Vec<(usize, Vec<String>)> = Vec::new();
    for start in chain {
        let line_id = line_ids[*start];
        let text = span_text(by_start[start], texts);
        match lines.last_mut() {
            Some((last, parts)) if *last == line_id => parts.push(text),
            _ => lines.push((line_id, vec![text])),
        }
    }
    lines
        .into_iter()
        .map(|(line_id, parts)| (line_id, parts.join(" ")))
        .collect()
}

/// The reference decode of one page: what `field_metrics` computes from the logits.
#[derive(Debug, Clone, PartialEq)]
pub struct Decoded {
    pub tags: Vec<usize>,
    pub spans: Vec<Span>,
    pub links: Vec<(usize, usize)>,
    pub doc_type: usize,
    pub address_chain: Vec<usize>,
    pub address: Vec<(usize, String)>,
    pub holder_name: Option<Span>,
}

/// `texts`/`line_ids` cover the `n` valid tokens; logits are row-major for `stride` tokens.
pub fn decode(
    texts: &[&str],
    line_ids: &[usize],
    tag_logits: &[f32],
    link_logits: &[f32],
    stride: usize,
    doc_logits: &[f32],
) -> Decoded {
    let n = texts.len();
    let tags: Vec<usize> = (0..n)
        .map(|i| argmax(&tag_logits[i * TAG_COUNT..(i + 1) * TAG_COUNT]))
        .collect();
    let doc_type = argmax(doc_logits);
    let receipt = DOC_TYPES[doc_type] == "receipt";
    let spans = page_spans(&tags, line_ids, receipt);
    let links = decode_links(&spans, |src, dst| link_logits[src * stride + dst]);
    let address_field = if receipt {
        field_index("ISSUER_ADDRESS")
    } else {
        field_index("HOLDER_ADDRESS")
    };
    let address_chain = address_chain(&spans, &links, address_field, tag_logits);
    let address = chain_lines(&address_chain, &spans, texts, line_ids);
    let holder_name = if receipt {
        None
    } else {
        best_span(&spans, field_index("HOLDER_NAME"), tag_logits)
    };
    Decoded {
        tags,
        spans,
        links,
        doc_type,
        address_chain,
        address,
        holder_name,
    }
}
