use super::regex::{regex, Regex};

regex!(
    ISSUER_BAD,
    concat!(
        r###"(?i)\b(?:invoice|facture|rechnung|fattura|factura|bill|statement|relevé|kontoauszug|page|seite|date"###,
        r###"|datum|dear|madame|monsieur|total|montant|betrag|amount|customer|client|kunde|reference|référence|tel"###,
        r###"|fax|phone|iban|bic)\b|@|www\.|https?:|\d{2}[./]\d{2}[./]\d{2,4}"###,
    )
);
regex!(
    LEGAL_END,
    concat!(
        r###"(?i)(?<=\S)\s*,?\s+(?:gmbh(?:\s*&\s*co\.?\s*kg)?|ag|kg|e\.\s?v\.|se|s\.\s?a\.?|sa|s\.a\.s\.?|sas|sasu"###,
        r###"|sarl|s\.\s?à\s?r\.\s?l\.?|sàrl|b\.\s?v\.?|bv|n\.\s?v\.?|nv|ltd\.?|limited|plc|llp|s\.\s?p\.\s?a\.?|spa"###,
        r###"|s\.\s?r\.\s?l\.?|srl|s\.\s?l\.?|lda\.?|uab|ab|asa|a/s|aps|oyj?|hf\.?|ehf\.?|zrt\.?|nyrt\.?|kft\.?"###,
        r###"|d\.\s?o\.\s?o\.?|d\.\s?d\.?|s\.\s?r\.\s?o\.?|a\.\s?s\.?|sp\.\s?z\s?o\.\s?o\.?|sia|α\.\s?ε\.?|ae"###,
        r###"|ε\.π\.ε\.?|ι\.κ\.ε\.?|bvba|vzw|asbl)\s*$"###,
    )
);
regex!(LEGAL_START, r###"^(?:UAB|SIA|AS|AB|OÜ|SC)\s+\S"###);
regex!(
    SEGMENT_SPLIT,
    r###"(?i)\s[·•|–—-]\s|;\s|,\s(?!(?:ab|as|ag|sa|uab|ltd|aps|oy)\b)|\s{3,}"###
);
regex!(
    BASE_NOT_NAME,
    concat!(
        r###"(?i)\b(?:tel|telp|phone|fax|e-?mail|www|http|gst|sst|vat|tax|invoice|receipt|date|datum|page|seite|reg"###,
        r###"|no\.?\s*:|company\s+no)\b|@|\.com\b"###,
    )
);
regex!(
    BASE_LEGAL_FORM,
    concat!(
        r###"(?i)\b(?:sdn\.?\s*bhd|s/b|bhd|ltd|limited|gmbh|inc|llc|plc|s\.?a\.?r?\.?l?|b\.?v|ag|kg|oy|ab|as|a/s|spa"###,
        r###"|srl|s\.?r\.?o|sp\.?\s*z|co|corp|enterprise|trading|pt|cv|tbk)\b\.?"###,
    )
);
regex!(
    BASE_REGISTRATION_NO,
    r###"(?i)\(?\s*(?:co\.?\s*)?(?:reg\.?\s*)?(?:no\.?\s*)?\d{3,}[-\s]?[a-z]?\s*\)?\s*$"###
);
regex!(
    BASE_OWNER,
    r###"(?i)^\s*(?:dimiliki|owned\s+by|operated\s+by)\s*:?\s*"###
);
regex!(
    BASE_LEGAL_ONLY,
    r###"(?i)\W*(?:co\.?\s*)?(?:\(\s*m\s*\)\s*)?(?:sdn\.?\s*bhd\.?|s/b|bhd\.?|ltd\.?|gmbh)\W*"###
);

use super::{
    address::is_streetlike,
    dates::base_dates,
    doctype::is_receipt_word,
    rows::{median_height, Row},
    text::{
        fcmp, fold, has_digit, letters, non_space_len, present, split_words, trim, unit,
        without_last_chars, words_of,
    },
    IssuerCandidate,
};
use std::collections::HashSet;

regex!(CLEAN_SEGMENT, r"\s[·•|–-]\s|,\s(?=.*\d)");
regex!(NAME_WORD, r"\w{3,}");

pub(super) fn baseline_issuers(lines: &[Row], height: f64) -> Vec<(&Row, f64)> {
    let mut eligible: Vec<_> = lines
        .iter()
        .filter(|line| {
            line.cy <= 0.3 * height
                && letters(&line.text) >= 3
                && letters(&line.text) as f64 >= 0.5 * non_space_len(&line.text) as f64
                && !BASE_NOT_NAME.is_match(&line.text)
                && base_dates(&line.text).is_empty()
                && !words_of(&line.text).any(|word| is_receipt_word(&word))
        })
        .collect();
    eligible.sort_by(|a, b| fcmp(a.y0, b.y0));
    let median = median_height(lines);
    let median = if median == 0.0 { 1.0 } else { median };
    let mut scored: Vec<_> = eligible
        .into_iter()
        .enumerate()
        .map(|(rank, line)| {
            let score = (line.height / median).min(2.5)
                + 1.5 * unit(BASE_LEGAL_FORM.is_match(&line.text))
                - 0.35 * rank as f64
                - 0.8 * unit(has_digit(&line.text));
            (line, score)
        })
        .collect();
    scored.sort_by(|a, b| fcmp(b.1, a.1));
    scored
}

fn clean_issuer(text: &str) -> String {
    let no_owner = BASE_OWNER.replace_all(text, "");
    BASE_REGISTRATION_NO
        .replace_all(&no_owner, "")
        .trim_matches([' ', ',', ':', ';', '-'])
        .to_owned()
}

pub(super) fn receipt_issuer_text(lines: &[Row], best: &Row) -> String {
    let text = clean_issuer(&best.text);
    if BASE_LEGAL_ONLY.full_match(&text) {
        let above = lines
            .iter()
            .rev()
            .filter(|line| {
                line.y1 <= best.cy
                    && best.y0 - line.y1 < best.height
                    && line.x0 < best.x1
                    && line.x1 > best.x0
            })
            .max_by(|a, b| fcmp(a.y1, b.y1));
        if let Some(line) = above {
            return format!("{} {text}", clean_issuer(&line.text));
        }
    }
    text
}

fn issuer_clean(text: &str) -> Option<String> {
    let text = clean_issuer(text);
    let first = CLEAN_SEGMENT.split(&text).next().unwrap();
    present(
        first
            .trim_matches([' ', ',', ';', ':', '-', '"', '\'', '*'])
            .to_owned(),
    )
}

fn brand_scores<'a>(rows: &'a [Row], height: f64, excluded: &[bool]) -> Vec<(&'a Row, f64)> {
    let median = median_height(rows);
    rows.iter()
        .enumerate()
        .filter_map(|(rank, row)| {
            let text = trim(&row.text);
            let alpha = letters(text);
            let words = split_words(text).count();
            if excluded[rank]
                || alpha < 2
                || ISSUER_BAD.is_match(text)
                || !base_dates(text).is_empty()
                || (alpha as f64) < 0.5 * non_space_len(text) as f64
                || words > 8
            {
                return None;
            }
            let top = row.cy <= 0.25 * height;
            let bottom = row.cy >= 0.85 * height;
            let legal = LEGAL_END.is_match(text);
            if !(top || (bottom && legal)) {
                return None;
            }
            let mut score = (row.height / median).min(3.0) + 1.2 * unit(legal)
                - 0.25 * rank.min(8) as f64 / 2.0
                - 0.6 * unit(has_digit(text))
                - unit(bottom)
                - 0.4 * unit(words > 5);
            if is_streetlike(text) && !legal {
                score -= 1.0;
            }
            Some((row, score))
        })
        .collect()
}

struct LegalName<'a> {
    text: &'a str,
    key: String,
    count: usize,
    row: &'a Row,
}

fn legal_names<'a>(rows: &'a [Row], excluded: &[bool]) -> Vec<LegalName<'a>> {
    let mut found: Vec<LegalName<'_>> = Vec::new();
    for (row, &skip) in rows.iter().zip(excluded) {
        if skip {
            continue;
        }
        for segment in SEGMENT_SPLIT.split(&row.text) {
            let segment =
                segment.trim_matches([' ', ',', ':', ';', '"', '\'', '„', '“', '”', '(', ')']);
            if !(2..=7).contains(&split_words(segment).count())
                || letters(segment) < 4
                || has_digit(without_last_chars(segment, 6))
            {
                continue;
            }
            let legal_end = LEGAL_END.is_match(segment);
            if !(legal_end || LEGAL_START.is_match(segment)) {
                continue;
            }
            if ISSUER_BAD.is_match(segment) || (is_streetlike(segment) && !legal_end) {
                continue;
            }
            let key = fold(segment);
            if let Some(entry) = found.iter_mut().find(|entry| entry.key == key) {
                entry.count += 1;
            } else {
                found.push(LegalName {
                    text: segment,
                    key,
                    count: 1,
                    row,
                });
            }
        }
    }
    found
}

fn name_words(folded: &str) -> HashSet<&str> {
    NAME_WORD
        .matches(folded)
        .map(|word| word.as_str())
        .filter(|word| {
            !LEGAL_END.is_match(&format!(" x {word}"))
                && !matches!(*word, "the" | "und" | "des" | "del" | "der" | "and")
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Receipt,
    Brand,
    Legal,
}

fn feature(
    text: String,
    row: &Row,
    height: f64,
    score: f64,
    kind: Kind,
    count: usize,
    related: bool,
) -> IssuerCandidate {
    let features = vec![
        unit(kind == Kind::Receipt) as f32,
        unit(kind == Kind::Brand) as f32,
        unit(kind == Kind::Legal) as f32,
        count as f32,
        unit(related) as f32,
        (row.cy / height) as f32,
        unit(LEGAL_END.is_match(&text)) as f32,
    ];
    IssuerCandidate {
        text,
        rule_score: score,
        features,
    }
}

fn rank(issuers: &mut [IssuerCandidate], chosen: Option<&str>) {
    issuers.sort_by(|a, b| {
        (Some(b.text.as_str()) == chosen)
            .cmp(&(Some(a.text.as_str()) == chosen))
            .then_with(|| fcmp(b.rule_score, a.rule_score))
    });
}

pub(super) fn receipt_candidates(
    lines: &[Row],
    height: f64,
    scored: &[(&Row, f64)],
    chosen: Option<&str>,
) -> Vec<IssuerCandidate> {
    // The baseline's initial candidate order is by vertical position. Keep it
    // for equal scores across sources and for duplicate text.
    let mut candidates: Vec<_> = scored
        .iter()
        .map(|&(row, score)| {
            feature(
                receipt_issuer_text(lines, row),
                row,
                height,
                score,
                Kind::Receipt,
                0,
                false,
            )
        })
        .collect();
    rank(&mut candidates, chosen);
    candidates
}

pub(super) fn issuer_of(
    rows: &[Row],
    height: f64,
    excluded: &[bool],
) -> (Option<String>, Vec<IssuerCandidate>) {
    let brands = brand_scores(rows, height, excluded);
    let brand_text = brands
        .iter()
        .rev()
        .filter(|(_, score)| *score > -9.0)
        .max_by(|a, b| fcmp(a.1, b.1))
        .and_then(|(row, _)| issuer_clean(&row.text));
    let legal = legal_names(rows, excluded);
    let folded_brand = brand_text.as_deref().map(fold).unwrap_or_default();
    let words = name_words(&folded_brand);
    let related: Vec<_> = legal
        .iter()
        .map(|entry| {
            name_words(&entry.key)
                .iter()
                .any(|word| words.contains(word))
        })
        .collect();
    let chosen = if let Some((entry, _)) = legal
        .iter()
        .zip(&related)
        .rev()
        .filter(|(_, related)| **related)
        .max_by(|(a, _), (b, _)| a.count.cmp(&b.count).then_with(|| fcmp(b.row.y0, a.row.y0)))
    {
        Some(entry.text.to_owned())
    } else if brand_text
        .as_deref()
        .is_some_and(|text| LEGAL_END.is_match(text) || words.len() >= 2)
    {
        brand_text
    } else {
        legal
            .iter()
            .rev()
            .filter(|entry| entry.row.cy <= 0.3 * height || entry.row.cy >= 0.8 * height)
            .max_by_key(|entry| (entry.count, entry.row.cy <= 0.3 * height))
            .map(|entry| entry.text.to_owned())
            .or(brand_text)
    };

    let mut candidates: Vec<_> = brands
        .into_iter()
        .filter_map(|(row, score)| {
            Some(feature(
                issuer_clean(&row.text)?,
                row,
                height,
                score,
                Kind::Brand,
                0,
                false,
            ))
        })
        .collect();
    candidates.extend(legal.into_iter().zip(related).map(|(entry, related)| {
        feature(
            entry.text.to_owned(),
            entry.row,
            height,
            entry.count as f64,
            Kind::Legal,
            entry.count,
            related,
        )
    }));
    rank(&mut candidates, chosen.as_deref());
    (chosen, candidates)
}
