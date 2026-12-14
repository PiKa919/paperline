use super::regex::compiled::TYPE_PATTERNS;

const BASE_WORDS: &[(&str, &str)] = &[
    (
        "tax_document",
        r###"steuerbescheid φορολογική ειδοποίηση fiscal belastingaanslag dimposition avis verotuspäätös skattatilkynning výměr rozhodnutie platební daňové rješenje porezno податкове tributario avviso skattevedtak nodokļu podatkowa notificación decyzja известие данъчно notificação skattebesked adóhatározat impunere decizie mokesčių maksuteade odločba davčna skatteafgørelse steuer impôt impots"###,
    ),
    (
        "government_letter",
        r###"dopis schreiben amtliches official letter brev επιστολή επίσημη officiel courrier officiële uradni ofício offisielt levél hivatalos urzędowe pismo opinbert bréf službeni oficială kiri ametlik oficialus laiškas officielt myndighetsbrev офіційний лист úřední писмо официално vēstule oficiāla úradný ufficiale viranomaiskirje oficial comunicación ministry ministère ministerium"###,
    ),
    (
        "residence_certificate",
        r###"residence certificate meldebescheinigung domicile certificado woonplaatsverklaring κατοικίασ potvrdenie pobyte bopælsattest residenza certificato zaświadczenie zameldowaniu residencia asuinpaikkatodistus проживання bostedsattest elukohatõend prebivalištu lakcímigazolás prebivališču domiciliu adeverință búsetuvottorð residência folkbokföringsintyg potvrzení dzīvesvietas bydlišti gyvenamosios"###,
    ),
    (
        "insurance",
        r###"versicherungsnachweis insurance verzekeringsbewijs seguro polica dassurance ασφάλισησ forsikringspolice vakuutuskirja polisas draudimo vátryggingarskírteini kötvény försäkringsbrev biztosítási страховий поліс zavarovalna póliza poistka ubezpieczeniowa poliță polisa asigurare kindlustuspoliis apólice полица застрахователна polise apdrošināšanas osiguranja pojistka forsikringsbevis polizza assicurativa versicherung assurance"###,
    ),
    (
        "other",
        r###"mitteilung correspondence ενημέρωση correspondance mededeling meddelande уведомление oznámení aviso obvestilo melding meddelelse értesítés zawiadomienie obavijest ilmoitus înștiințare tilkynning comunicação teade oznámenie"###,
    ),
    (
        "id_document",
        r###"identity identitätsnachweis justificatif didentité ταυτότητασ identiteitsbewijs totožnosti identitetsbevis doklad identitate identidad dovadă tõendav isikut identidade comprovativo identiteta auðkennisvottorð tożsamości identità henkilöllisyystodistus attestazione identitātes identitetsintyg особу istovetnosti самоличност személyazonossági tapatybės passport reisepass passeport personalausweis"###,
    ),
    (
        "utility_bill",
        r###"kwh versorgungsrechnung utility nutsfactuur ωφέλειασ λογαριασμόσ κοινήσ sąskaita paslaugų komunalinių kommunaalarve рахунок vyúčtovanie služieb számla közüzemi vyúčtování utilități služeb factură forsyningsregning bolletta suministro rēķins pakalpojumu kostnadsfaktura komunālo palvelulasku þjónustureikningur electricity strom energie électricité"###,
    ),
    (
        "bank_statement",
        r###"kontoauszug statement výpis relevé bancaire rekeningafschrift κίνηση izraksts извлечение банково išrašas izvadak bankovni väljavõte kontoutskrift extrato estratto bancário extras reikningsyfirlit виписка банківська kontoutdrag wyciąg bankowy tiliote bankszámlakivonat izpisek bančni extracto bancario kontoudtog"###,
    ),
    (
        "receipt",
        r###"receipt total subtotal cash change tunai kembali qty gst sst rounding kassenbon quittung beleg summe rückgeld bar mwst ticket ttc tva espèces rendu efectivo cambio iva totale contanti resto scontrino kassabon totaal contant wisselgeld paragon gotówka reszta cashier kasir item items tendered thank terima kasih merci danke gracias grazie payment visa mastercard debit tax invoice harga bayar kembalian diskon pajak ppn pb struk nota kartu svc"###,
    ),
];

use super::{
    rows::Row,
    text::{fcmp, split_words, unit, words_of},
    PageLine,
};
use std::{collections::HashSet, sync::LazyLock};

static BASE_TYPES: LazyLock<Vec<(&str, HashSet<&str>)>> = LazyLock::new(|| {
    BASE_WORDS
        .iter()
        .map(|&(kind, words)| (kind, words.split_whitespace().collect()))
        .collect()
});
pub(super) fn is_receipt_word(word: &str) -> bool {
    BASE_TYPES.last().unwrap().1.contains(word)
        || matches!(
            word,
            "table" | "meja" | "pax" | "guest" | "server" | "counter" | "pos" | "member"
        )
}

pub(super) fn baseline_receipt(lines: &[PageLine]) -> bool {
    let mut scores = [0; BASE_WORDS.len()];
    for line in lines {
        let seen: HashSet<_> = words_of(&line.text).collect();
        for (index, (_, words)) in BASE_TYPES.iter().enumerate() {
            scores[index] += seen
                .iter()
                .filter(|word| words.contains(word.as_str()))
                .count();
        }
    }
    let (&receipt, other) = scores.split_last().unwrap();
    let best = *other.iter().max().unwrap();
    receipt >= 2 * best && receipt >= if best == 0 { 1 } else { 2 }
}

fn type_scores(rows: &[Row], height: f64, median: f64, title: bool) -> [f64; TYPE_PATTERNS.len()] {
    let mut scores = [0.0; TYPE_PATTERNS.len()];
    let mut tallest: Vec<_> = rows
        .iter()
        .filter(|row| row.cy < 0.5 * height)
        .map(|row| row.height)
        .collect();
    tallest.sort_by(|a, b| fcmp(*b, *a));
    tallest.truncate(3);
    for row in rows {
        let mut weight =
            1.0 + unit(row.cy < 0.35 * height) * 0.5 + unit(row.height > 1.3 * median) * 1.5;
        weight += 1.5
            * unit(
                title
                    && row.cy < 0.5 * height
                    && tallest.last().is_some_and(|&size| row.height >= size)
                    && split_words(&row.text).count() <= 8,
            );
        for (index, (_, pattern)) in TYPE_PATTERNS.iter().enumerate() {
            let mut matches = pattern.matches(&row.folded);
            if let Some(first) = matches.next() {
                let count = 1 + usize::from(matches.any(|other| first.as_str() != other.as_str()));
                scores[index] += weight * count as f64;
            }
        }
    }
    scores
}

pub(super) fn has_letter_keywords(rows: &[Row], height: f64, median: f64) -> bool {
    type_scores(rows, height, median, false)
        .iter()
        .any(|&score| score >= 7.0)
}

pub(super) fn doc_type(rows: &[Row], height: f64, median: f64) -> String {
    let mut scores = type_scores(rows, height, median, true);
    scores[0] += 0.8; // utility bill
    scores[6] -= 1.0; // identity document
    let (index, _) = scores
        .into_iter()
        .enumerate()
        .rev()
        .max_by(|a, b| fcmp(a.1, b.1))
        .unwrap();
    TYPE_PATTERNS[index].0.to_owned()
}
