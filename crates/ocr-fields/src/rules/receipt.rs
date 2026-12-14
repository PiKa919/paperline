use super::regex::{regex, Regex};

regex!(
    AMOUNT,
    concat!(
        r###"(?<![\w.,])[-+]?\d{1,3}(?:(?:[.,]| (?=\d{3}\b))\d{3})*(?:[.,]\d{1,2})?(?![\w]|[.,]\d)"###,
        r###"|(?<![\w.,])[-+]?\d+(?:[.,]\d{1,2})?(?![\w]|[.,]\d)"###,
    )
);
regex!(
    TOTAL_STRONG,
    concat!(
        r###"(?i)grand\s*total|total\s*(?:amount|amt)?\s*(?:payable|due|to\s*pay)|amount\s*(?:due|payable)"###,
        r###"|net\s*total|total\s*(?:rounded|after)|rounded\s*total|total\s*à\s*payer|zu\s*zahlen|gesamtbetrag"###,
        r###"|total\s*a\s*pagar|totale\s*(?:complessivo|da\s*pagare)|te\s*betalen|do\s*zapłaty|jumlah\s*(?:bayar"###,
        r###"|keseluruhan)|total\s*bayar"###,
    )
);
regex!(
    TOTAL_WORD,
    concat!(
        r###"(?i)\btotal(?=rm|\$|€)|\b(?:total|totale|totaal|summe|gesamt|montant|importe|jumlah|suma|razem|celkem"###,
        r###"|yhteensä|totalt|i alt|итого|σύνολο|amount)\b"###,
    )
);
regex!(
    TOTAL_EXCLUDE,
    concat!(
        r###"(?i)sub\s*-?\s*total|\bqty\b|quantity|\bitems?\b|item\(s\)|discount|saving|\bexcl|exclusive|before"###,
        r###"|\bgst\s*(?:amt|amount|summary)?\s*$|total\s*(?:gst|tax|vat|sst|ppn|mwst|tva)\b|\b(?:tax|vat|mwst|tva"###,
        r###"|iva|ppn)\b(?!.*\b(?:incl|inclusive)\w*)|\bpoints?\b|\bunits?\b|\bchange\b|\bcash\b|\btunai\b"###,
        r###"|\bkembali\b|tender|\bpaid\b"###,
    )
);
regex!(
    CASH,
    concat!(
        r###"(?i)\bcash\b|\bchange\b|\btunai\b|\bkembali\b|tender|\bpaid\b|rückgeld|\bbar\b|espèces|rendu|efectivo"###,
        r###"|cambio|contanti|resto|\bvisa\b|card|kartu"###,
    )
);
regex!(
    ADDRESS_STOP,
    concat!(
        r###"(?i)\b(?:tel|telp|telephone|phone|fax|roc|e-?mail|www|http|gst|sst|vat|tax|invoice|receipt|cashier"###,
        r###"|kasir|date|datum|bill|table|order|no\.\s*\d|ph)\b|@|[:#]\s*$|\d{2}:\d{2}"###,
    )
);
regex!(
    POSTCODE_LIKE,
    r###"(?<!\d)\d{5}(?!\d)|(?<!\d)\d{4}(?!\d)"###
);
regex!(
    REGISTRATION,
    r###"(?i)^\W*\(?\s*(?:co\.?\s*)?(?:reg|no|company)?[\w .:-]*\d+[\w-]*\s*\)?\W*$"###
);

use super::{
    dates::{base_dates, without_dates},
    rows::Row,
    text::{decimal_ascii, fcmp, is_space, letters, trim},
};
use std::cmp::Ordering;

regex!(GROUPED_SPACE, r"(?<=\d) (?=\d{3}\b)");
regex!(PRINTED_AMOUNT, r"-?\d[\d.,]*");
regex!(TIME, r"\b\d{1,2}:\d{2}(?::\d{2})?\b");

struct Amount {
    cents: String,
    display: String,
    decimal_mark: bool,
    positive: bool,
}

impl Amount {
    fn compare(&self, other: &Self) -> Ordering {
        self.cents
            .len()
            .cmp(&other.cents.len())
            .then_with(|| self.cents.cmp(&other.cents))
    }

    /// Whether the selected maximum is at most five cents above this amount.
    fn close_to(&self, maximum: &Self) -> bool {
        let mut limit = self.cents.as_bytes().to_vec();
        let mut carry = 5;
        for digit in limit.iter_mut().rev() {
            let sum = *digit - b'0' + carry;
            *digit = b'0' + sum % 10;
            carry = sum / 10;
            if carry == 0 {
                break;
            }
        }
        if carry != 0 {
            limit.insert(0, b'1');
        }
        limit
            .len()
            .cmp(&maximum.cents.len())
            .then_with(|| limit.as_slice().cmp(maximum.cents.as_bytes()))
            .is_ge()
    }
}

fn parse_amount(text: &str) -> Option<Amount> {
    let decimal_mark = text.contains(['.', ',']);
    let compact = GROUPED_SPACE.replace_all(trim(text), "");
    let compact = compact.trim_start_matches('+');
    if !PRINTED_AMOUNT.full_match(compact) || compact.ends_with(['.', ',']) {
        return None;
    }
    let negative = compact.starts_with('-');
    let compact = decimal_ascii(compact.trim_start_matches('-'))?;
    let number = if compact.contains('.') && compact.contains(',') {
        let (index, mark) = compact
            .char_indices()
            .rev()
            .find(|&(_, ch)| matches!(ch, '.' | ','))
            .unwrap();
        let grouping = if mark == '.' { ',' } else { '.' };
        let mut head = compact[..index].split(grouping);
        if !(1..=3).contains(&head.next().unwrap().len()) || head.any(|part| part.len() != 3) {
            return None;
        }
        format!(
            "{}.{}",
            compact[..index].replace(grouping, ""),
            &compact[index + 1..]
        )
    } else if let Some(mark) = compact.chars().find(|&ch| matches!(ch, '.' | ',')) {
        let parts: Vec<_> = compact.split(mark).collect();
        let tail = parts.last().unwrap();
        if parts.len() > 2 || tail.len() == 3 {
            if parts[0].len() > 3 || parts[1..].iter().any(|part| part.len() != 3) {
                return None;
            }
            parts.concat()
        } else if matches!(tail.len(), 1 | 2) {
            parts.join(".")
        } else {
            return None;
        }
    } else {
        compact
    };
    let (whole, fraction) = number
        .split_once('.')
        .map_or((number.as_str(), ""), |(whole, frac)| (whole, frac));
    let whole = whole.trim_start_matches('0');
    let fraction_padding = "00".get(..2_usize.saturating_sub(fraction.len())).unwrap();
    let cents = format!("{whole}{fraction}{fraction_padding}")
        .trim_start_matches('0')
        .to_owned();
    let whole = if whole.is_empty() { "0" } else { whole };
    let display = if fraction.is_empty() {
        whole.to_owned()
    } else {
        format!("{whole}.{fraction}")
    };
    Some(Amount {
        positive: !negative && !cents.is_empty(),
        cents,
        display,
        decimal_mark,
    })
}

fn amounts_in(text: &str) -> Vec<(usize, Amount)> {
    if !text.chars().any(crate::features::is_decimal) {
        return Vec::new();
    }
    let text = TIME.replace_all(&without_dates(text), " ");
    // The reference compares char offsets after removing date/time matches.
    AMOUNT
        .matches(&text)
        .filter_map(|found| {
            let after = &text[found.end()..];
            let lookahead = &after[..after
                .char_indices()
                .nth(2)
                .map_or(after.len(), |(index, _)| index)];
            let before = &text[..found.start()];
            if lookahead.trim_start_matches(is_space).starts_with('%') || before.ends_with('@') {
                return None;
            }
            Some((before.chars().count(), parse_amount(found.as_str())?))
        })
        .collect()
}

fn amount_after(lines: &[Row], line: &Row, keyword_end: usize) -> Option<Amount> {
    if let Some((_, found)) = amounts_in(&line.text)
        .into_iter()
        .rev()
        .find(|&(start, _)| start >= keyword_end)
    {
        return found.positive.then_some(found);
    }
    let mut right: Vec<_> = lines
        .iter()
        .filter(|other| {
            other.id != line.id && line.same_row(other) && other.x0 >= line.x1 - 0.2 * line.height
        })
        .collect();
    right.sort_by(|a, b| fcmp(a.x0, b.x0));
    for other in right.into_iter().rev() {
        if let Some((_, found)) = amounts_in(&other.text).pop() {
            return found.positive.then_some(found);
        }
    }
    let mut below: Vec<_> = lines
        .iter()
        .filter(|other| {
            other.y0 >= line.cy && other.y0 - line.y1 < 1.5 * line.height && other.x1 > line.x0
        })
        .collect();
    below.sort_by(|a, b| fcmp(a.y0, b.y0));
    for other in below {
        if !TOTAL_WORD.is_match(&other.text) {
            if let Some((_, found)) = amounts_in(&other.text).pop() {
                return found.positive.then_some(found);
            }
        }
    }
    None
}

pub(super) fn total(lines: &[Row]) -> Option<String> {
    let mut candidates = Vec::new();
    for line in lines {
        let strong = TOTAL_STRONG.find(&line.text);
        let Some(word) = strong.or_else(|| TOTAL_WORD.find(&line.text)) else {
            continue;
        };
        if strong.is_none() && TOTAL_EXCLUDE.is_match(&line.text) {
            continue;
        }
        if let Some(value) = amount_after(lines, line, line.text[..word.end()].chars().count()) {
            candidates.push((if strong.is_some() { 2 } else { 1 }, value, line.cy));
        }
    }
    if candidates.iter().any(|(_, value, _)| value.decimal_mark) {
        candidates.retain(|(_, value, _)| value.decimal_mark);
    }
    if let Some((priority, maximum, _)) = candidates
        .iter()
        .rev()
        .max_by(|(a, left, _), (b, right, _)| a.cmp(b).then_with(|| left.compare(right)))
    {
        return candidates
            .iter()
            .rev()
            .filter(|(rank, value, _)| rank == priority && value.close_to(maximum))
            .max_by(|(_, _, a), (_, _, b)| fcmp(*a, *b))
            .map(|(_, value, _)| value.display.clone());
    }
    let mut loose = None::<Amount>;
    for line in lines {
        if !CASH.is_match(&line.text) {
            for (_, value) in amounts_in(&line.text) {
                if value.positive
                    && value.decimal_mark
                    && loose
                        .as_ref()
                        .is_none_or(|current| value.compare(current).is_gt())
                {
                    loose = Some(value);
                }
            }
        }
    }
    loose.map(|value| value.display)
}

pub(super) fn address(lines: &[Row], issuer: Option<&Row>) -> Option<Vec<String>> {
    let issuer = issuer?;
    let mut ordered: Vec<_> = lines.iter().collect();
    ordered.sort_by(|a, b| fcmp(a.y0, b.y0).then_with(|| fcmp(a.x0, b.x0)));
    let start = ordered
        .iter()
        .position(|line| line.id == issuer.id)
        .unwrap()
        + 1;
    let mut block = Vec::new();
    let mut last = issuer;
    for line in ordered.into_iter().skip(start).take(8) {
        if line.same_row(last) && line.id != issuer.id {
            continue;
        }
        if line.y0 - last.y1 > 1.6 * last.height.max(line.height) {
            break;
        }
        let stop = ADDRESS_STOP.find(&line.text);
        if stop.is_some() || !base_dates(&line.text).is_empty() {
            if let Some(stop) = stop {
                let head = line.text[..stop.start()].trim_matches([' ', ',', ';', ':', '(']);
                if !block.is_empty() && letters(head) >= 4 {
                    block.push(head);
                }
            }
            break;
        }
        if block.is_empty() && REGISTRATION.full_match(&line.text) && letters(&line.text) < 8 {
            last = line;
            continue;
        }
        block.push(&line.text);
        last = line;
    }
    (!block.is_empty() && POSTCODE_LIKE.is_match(&block.join(" "))).then(|| {
        block
            .into_iter()
            .map(|line| trim(line).to_owned())
            .collect()
    })
}
