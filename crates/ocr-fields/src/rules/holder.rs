use super::regex::{regex, Regex};

regex!(
    NAME_LABEL,
    concat!(
        r###"(?i)^\s*(?:name|nom|nom et prénom|prénom et nom|nombre|nome|naam|navn|namn|nimi|nafn|név"###,
        r###"|imię i nazwisko|vardas|vārds|ime|jméno|meno|nume|όνομα|ονοματεπώνυμο|titular|titulaire|intestatario"###,
        r###"|kontoinhaber|inhaber|account holder|account name|customer name|holder|cliente|client|kunde|klant"###,
        r###"|abonné|abonnato|destinataire|empfänger|addressee|policy holder|versicherungsnehmer|assuré|assicurato"###,
        r###"|contraente|beneficiario|contribuente|contribuable|steuerpflichtige\w*|bewohner"###,
        r###"|résident)\b[^:]{0,20}[:]\s*(.+)$"###,
    )
);
regex!(
    SALUTATION,
    concat!(
        r###"(?i)^\s*(?:(?:herrn?|frau|fräulein|familie|fam\.?|eheleute|m\.|mr\.?|mrs\.?|ms\.?|miss|mx\.?|dr\.?"###,
        r###"|prof\.?|m(?=\s+[A-Z]{2,}\s+[A-Z]{2,})|mme\.?|mlle\.?|madame|monsieur|messieurs|mm\.?|m\s+et\s+mme"###,
        r###"|m\.\s*et\s*mme|m\.\s*ou\s*mme|sig\.?|sig\.ra|sig\.a|signor|signora|sr\.?|sra\.?|srta\.?|don|doña"###,
        r###"|dhr\.?|mevr\.?|mevrouw|de heer|heer|mw\.?|pan|pani|p\.|hr\.?|fru|hra\.?|úr|asszony|κ\.?|κος|κα|κυρία"###,
        r###"|κύριο|κύριος|dna\.?|dl\.?|domnul|doamna|gerbiamas|gerbiamoji|godp\.?|ga\.?|g\.|sr\.|exmo\.?|exma\.?"###,
        r###"|ilmo\.?|sir|madam|to|an|à|a|för|til|aan|al|alla)(?:\s+|$))+"###,
    )
);
regex!(
    NAME_STOP,
    concat!(
        r###"(?i)\b(?:dear|sehr geehrte|madame, monsieur|bonjour|liebe|gentile|estimad|geachte|hyvä|kedves|szanowny"###,
        r###"|vážen|draga|stimat|αγαπητ)\w*|\b(?:post\s?ag|deutsche post|la poste|port pay|p\.\s?p\.|entgelt bezahlt"###,
        r###"|eco\s?brief|info\.?\s?mail|prioritaire|lettre verte|timbrage|postnl|poste italiane|bpost|priority"###,
        r###"|a-post|b-post|économique|economy|retour|zurück|retour à|if undeliverable)"###,
    )
);
regex!(
    KEPT_TITLE,
    r###"(?i)^\s*(?:mr|mrs|miss|ms|dr|prof)\b\.?\s+\S"###
);
regex!(
    BASE_PAGE_OR_ID,
    r###"(?i)\b(?:page|seite|side|sida|strona|stran|pagina|página|sivu|oldal|lk)\b|\d+\s*/\s*\d+\s*$|[:#]"###
);
regex!(BASE_SENDER, r###"\s[·•|]\s?|\s[-–]\s?\S"###);
regex!(BASE_LABEL_NUMBER, r###"\s*\S+[.:]\s*[\d/ .-]+"###);
regex!(
    FALLBACK_POSTCODE,
    concat!(
        r###"(?i)\b(?:[A-Z]{1,2}\d[A-Z\d]?\s+\d[A-Z]{2}|[AC-FHKNPRTV-Y]\d[\dW]\s+[A-Z\d]{4}"###,
        r###"|(?:[A-Z]{1,2}-)?\d{3}(?:\s\d{2})?|\d{2}-\d{3}|\d{4}\s?[A-Z]{2}|\d{4,5})\b"###,
    )
);
regex!(
    FALLBACK_EXCLUDE,
    concat!(
        r###"(?i)\b(?:iban|account|acct|reference|référence|ref|date|due|kontonummer|konto|datum|total)\b"###,
        r###"|\b[A-Z]{2}\s?\d{2}(?:\s?[A-Z0-9]){11,30}\b|\b\d{1,4}[-./]\d{1,2}[-./]\d{2,4}\b|^\s*[\d.,+\- /]+\s*$"###,
    )
);

use super::{
    address::street_word,
    rows::Row,
    text::{fcmp, has_digit, is_alpha, letters, non_space_len, present, split_words, trim, unit},
    RulesPage,
};
use crate::features::{page_features, PageLine as FeatureLine};

regex!(PERSON_PUNCTUATION, r"[:()+=/@]|\w\.\w{2,}");
regex!(MULTIPLE_HOLDERS, r"&|,|\band\b");
regex!(FALLBACK_LOCALITY, r"\d.{0,4}\s+[^\W\d_]");

pub(super) fn name_stop(text: &str) -> bool {
    NAME_STOP.is_match(text)
}

pub(super) fn salutation(text: &str) -> bool {
    SALUTATION.is_match(text)
}

pub(super) fn strip_salutation(text: &str) -> String {
    SALUTATION.replace_all(text, "")
}

pub(super) fn is_namelike(text: &str) -> bool {
    let text = trim(text);
    let alpha = letters(text);
    (1..=7).contains(&split_words(text).count())
        && !has_digit(text)
        && !PERSON_PUNCTUATION.is_match(text)
        && alpha as f64 >= 0.8 * non_space_len(text) as f64
        && alpha >= 3
        && !street_word(&strip_salutation(text))
}

pub(super) fn strip_name(text: &str) -> Option<String> {
    let text = trim(text);
    if KEPT_TITLE.is_match(text) && MULTIPLE_HOLDERS.is_match(text) {
        return Some(text.trim_matches([' ', ',', ';']).to_owned());
    }
    present(
        strip_salutation(text)
            .trim_matches([' ', ',', ';'])
            .to_owned(),
    )
}

pub(super) fn labelled_name(rows: &[Row]) -> Option<String> {
    for row in rows {
        if let Some(text) = NAME_LABEL.captures(&row.text).next().and_then(|m| m.get(1)) {
            if is_namelike(text.as_str()) {
                return strip_name(text.as_str());
            }
        }
    }
    None
}

struct TokenRow {
    id: usize,
    text: String,
    x: f64,
    y: f64,
    bottom: f64,
}

fn fallback_chain(page: &RulesPage) -> Vec<usize> {
    let raw: Vec<_> = page
        .lines
        .iter()
        .map(|line| FeatureLine {
            text: &line.text,
            quad: line.quad,
            conf: line.confidence,
            script: None,
        })
        .collect();
    let Ok(tokens) = page_features(
        f64::from(page.image_size.0),
        f64::from(page.image_size.1),
        &page.script,
        &raw,
    ) else {
        return Vec::new();
    };
    let mut token_rows = Vec::new();
    for group in tokens.chunk_by(|left, right| left.line_id == right.line_id) {
        token_rows.push(TokenRow {
            id: group[0].line_id,
            text: group
                .iter()
                .map(|token| token.text.as_str())
                .collect::<Vec<_>>()
                .join(" "),
            x: group
                .iter()
                .map(|token| token.numeric[5])
                .reduce(f64::min)
                .unwrap(),
            y: group
                .iter()
                .map(|token| token.numeric[6])
                .reduce(f64::min)
                .unwrap(),
            bottom: group
                .iter()
                .map(|token| token.numeric[8])
                .reduce(f64::max)
                .unwrap(),
        });
    }
    token_rows.sort_by(|a, b| fcmp(a.y, b.y).then_with(|| fcmp(a.x, b.x)));

    let mut best: Option<(f64, Vec<usize>)> = None;
    for (index, row) in token_rows.iter().enumerate() {
        if !FALLBACK_POSTCODE.is_match(&row.text) || FALLBACK_EXCLUDE.is_match(&row.text) {
            continue;
        }
        let mut chain = vec![index];
        let mut last_y = row.y;
        for (j, previous) in token_rows[..index].iter().enumerate().rev() {
            if last_y - previous.bottom > 0.035 || row.y - previous.y > 0.12 {
                break;
            }
            if (previous.x - row.x).abs() > 0.045 || FALLBACK_EXCLUDE.is_match(&previous.text) {
                continue;
            }
            chain.push(j);
            last_y = previous.y;
            if chain.len() == 6 {
                break;
            }
        }
        let score = chain.len().min(4) as f64 - 0.5 * row.y
            + 0.4 * unit(FALLBACK_LOCALITY.is_match(&row.text));
        chain.reverse();
        if best.as_ref().is_none_or(|(current, path)| {
            fcmp(score, *current).then_with(|| chain.cmp(path)).is_gt()
        }) {
            best = Some((score, chain));
        }
    }
    best.into_iter()
        .flat_map(|(_, chain)| chain)
        .map(|i| token_rows[i].id)
        .collect()
}

pub(super) fn fallback_holder(
    page: &RulesPage,
    lines: &[Row],
) -> (Option<String>, Option<Vec<String>>) {
    let chosen = fallback_chain(page);
    let mut block: Vec<_> = lines
        .iter()
        .filter(|line| chosen.contains(&line.id))
        .collect();
    block.sort_by(|a, b| {
        fcmp(a.y0, b.y0)
            .then_with(|| fcmp(a.x0, b.x0))
            .then_with(|| a.id.cmp(&b.id))
    });
    block.retain(|line| {
        !(BASE_SENDER.is_match(&line.text) && has_digit(&line.text))
            && !BASE_LABEL_NUMBER.full_match(&line.text)
            && !BASE_PAGE_OR_ID.is_match(&line.text)
    });
    while block.len() > 2
        && split_words(&block[0].text).count() == 1
        && trim(&block[0].text).chars().all(is_alpha)
    {
        block.remove(0);
    }
    let mut name = None;
    if block.len() > 1 {
        let head = trim(&block[0].text);
        if (2..=4).contains(&split_words(head).count()) && !has_digit(head) {
            name = Some(head.to_owned());
            block.remove(0);
        }
    }
    if let Some(last) = block.last() {
        let below = lines
            .iter()
            .filter(|line| {
                line.y0 > last.cy
                    && line.y0 - last.y1 < 0.8 * last.height
                    && (line.x0 - last.x0).abs() < 1.2 * last.height
                    && !block.iter().any(|chosen| chosen.id == line.id)
            })
            .min_by(|a, b| fcmp(a.y0, b.y0));
        if let Some(next) = below {
            if trim(&next.text)
                .chars()
                .filter(|&ch| ch != ' ')
                .all(is_alpha)
                && split_words(&next.text).count() <= 2
            {
                block.push(next);
            }
        }
    }
    (
        name,
        (!block.is_empty()).then(|| block.iter().map(|row| trim(&row.text).to_owned()).collect()),
    )
}
