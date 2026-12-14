use super::regex::{regex, Regex};

regex!(
    NOT_LOCALITY,
    concat!(
        r###"eur|euro|euros|kwh|mwh|kw|chf|gbp|huf|pln|czk|sek|dkk|nok|ron|isk|m3|m²|kg|ttc|ht|tage|tag|days?|jours?"###,
        r###"|giorni|dias|días|dagen|dage|dagar|paivaa|napot|dni|dnu|zile|mois|monate?|months?|mesi|meses|jahre?"###,
        r###"|years?|ans?|anni|anos|anos|stuck|stk|pcs|min|minutes?|sms|mb|gb|go|mo|ko|kb|liter|litres?|l|x|ust|mwst"###,
        r###"|tva|vat|iva|btw|moms|alv|afa|dph|pvm|πμ|μμ|ευρω|ευρώ|lei|kn|ft|zl|zł|kc|kč|kr"###,
    )
);
regex!(
    CITY_AFTER,
    r###"^\s*,?\s*(?:[A-ZÀ-ÖØ-ÞĀ-ŽΑ-ΩΆ-Ώ][\w'’.-]+)"###
);
regex!(
    CITY_BEFORE,
    r###"(?:[A-ZÀ-ÖØ-ÞĀ-ŽΑ-ΩΆ-Ώ][\w'’.-]+)\s*,?\s*$"###
);
regex!(
    STREET_WORDS,
    concat!(
        r###"(?<!\w)(?:urbanizacion|appartement|lotissement|bulevardul|mieszkanie|prospekts|residence|boulevard"###,
        r###"|apartment|carretera|lakotelep|lieu\-dit|contrada|postfach|puiestee|quartier|escalier|p\.o\.\ box"###,
        r###"|crescent|chaussee|siedlung|localita|batiment|bulvaris|piazzale|nabrezje|frazione|lieu\ dit|travessa"###,
        r###"|λεωφοροσ|building|village|πλατεια|impasse|osiedle|domaine|lieudit|namesti|avenida|passage|estrada"###,
        r###"|maantee|sentier|interno|terrace|soseaua|gardens|strasse|nabrezi|vicolo|hameau|avenue|piazza|gracht"###,
        r###"|estate|bairro|stræde|stigur|camino|puerta|aikste|straat|singel|bloque|ruelle|pjazza|po\ box|square"###,
        r###"|torget|carrer|emelet|stiege|street|chemin|portal|vænget|strada|etage|court|gasse|vchod|plein|trida"###,
        r###"|gatan|kaari|aukio|plaza|praca|scala|korut|rinne|aleea|place|calea|viale|drive|polku|grove|steig|vagen"###,
        r###"|veien|steeg|ulica|largo|vegur|calle|gatve|allee|paseo|plads|boite|corso|route|braut|grand|platz|plats"###,
        r###"|aleja|cesta|obala|cours|backe|cedex|house|floor|andar|close|fasor|ulice|gate|kade|laan|kuja|hill|ajto"###,
        r###"|poik|katu|alle|cote|triq|blok|pfad|dijk|quai|gata|cite|mews|chez|voie|unit|park|plac|lane|ufer|stig"###,
        r###"|lote|ring|odos|gade|damm|road|flat|tori|οδοσ|piso|walk|vjal|utca|iela|ter|rue|vei|rez|vag|weg|c/o|tie"###,
        r###"|via|trg|koz|rua|vej|tee|ut)(?!\w)"###,
    )
);
regex!(
    STREET_ABBR,
    concat!(
        r###"(?i)(?<!\w)(?:av|ave|bd|bld|blvd|imp|pl|res|bat|bât|esc|apt|appt|app|etg|ét|ch|rte|str|st|rd|ln|dr|ct"###,
        r###"|ul|al|os|g|pr|u|krt|ltp|em|nám|sc|bl|ap|et|sos|nr|no|n°|nº|int|fraz|loc|c|avda|dto|esq|bte|bus|λεωφ|οδ"###,
        r###"|αρ|m|lok|kel|bp|cs|tsa)\.(?=\s|\w|$)|(?<!\w)(?:bp|cs|tsa)\s?\d|^\s*(?:ave?|bd|bld|blvd|rte|imp|chem|sq"###,
        r###"|r)\s+(?:d[eu]s?\s|la\s|l'|[A-Z]{3,})"###,
    )
);
regex!(
    STREET_NUMBER,
    r###"(?<![\d.,/])\d{1,4}\s?[a-zA-Z]?(?:\s?[-/]\s?[a-zA-Z]?\d{1,4}[a-zA-Z]?)*(?![\d.,/])"###
);
regex!(
    COUNTRIES,
    concat!(
        r###"(?<!\w)(?:guyane\ francaise|ceska\ republika|united\ kingdom|czech\ republic|liechtenstein"###,
        r###"|great\ britain|french\ guiana|saint\-martin|magyarorszag|saint\ martin|switzerland|netherlands"###,
        r###"|deutschland|osterreich|martinique|la\ reunion|luxembourg|guadeloupe|slovensko|nederland|lithuania"###,
        r###"|gibraltar|slovenija|luxemburg|allemagne|slovenia|pays\-bas|slovakia|hrvatska|autriche|belgique"###,
        r###"|portugal|svizzera|sverige|austria|schweiz|latvija|ireland|lietuva|czechia|finland|germany|reunion"###,
        r###"|espagne|danmark|iceland|estonia|hungary|denmark|romania|croatia|mayotte|belgium|sweden|polska|hellas"###,
        r###"|guyane|norway|suisse|italia|italie|greece|latvia|belgie|poland|cyprus|france|island|espana|κυπροσ"###,
        r###"|ελλαδα|norge|malta|spain|eesti|italy|suomi|eire|uk)(?!\w)"###,
    )
);
regex!(
    NOISE,
    concat!(
        r###"(?i)\b(?:iban|bic|swift|konto\w*|account|compte|cuenta|conto|rekening|tili|konts|sąskaita|számla"###,
        r###"|kunden\w*|customer|client|cliente|klant\w*|asiakas\w*|kund\w*|nr\b|no\.|n°|nº|numéro|numero|nummer"###,
        r###"|ref\w*|réf\w*|rif\w*|tel\w*|tél\w*|phone|fax|mobile|gsm|e-?mail|www|http|page|seite|pagina|página"###,
        r###"|datum|date|fecha|data|invoice|facture|rechnung|fattura|factura|faktura|bill|period\w*|siret|siren|tva"###,
        r###"|vat|ust|mwst|btw|uid|cif|nif|p\.?\s?iva|kvk|hrb|rcs|code|kod|kód|vs|ks|ss|id)\b|@"###,
        r###"|\d{2}[./]\d{2}[./]\d{2,4}|\d{2}:\d{2}|[A-Z]{2}\d{2}\s?(?:[A-Z0-9]{4}\s?){2,}|\+\d{2,3}\s?\d"###,
    )
);
regex!(LABEL_VALUE, r###"^[^:]{2,40}:\s*\S"###);
regex!(SENDER, r###"\s[·•|]\s|\s[-–]\s\S.*\d|,\s.*,\s.*\d{4}"###);
regex!(
    ISSUER_SIGNS,
    concat!(
        r###"(?i)www\.|https?:|@|\.(?:com|de|fr|it|es|nl|be|lu|at|ch|uk|ie|eu|pt|pl|gr|se|dk|no|fi|is|cz|sk|si|hr|hu"###,
        r###"|ro|lv|lt|ee|mt|cy|li|gi)\b|\b(?:tel|tél|phone|fax|telefon|téléphone|telefono|teléfono|iban|bic|swift"###,
        r###"|siret|siren|rcs|hrb|hra|kvk|vat|tva|btw|ust|mwst|uid|cif|nif|p\.?\s?iva|registered|capital|société"###,
        r###"|handelsregister|firmenbuch|amtsgericht|registro|kbo|cvr|org\.?\s?nr|y-tunnus|ico|ičo|dič|nip|regon|krs"###,
        r###"|codice fiscale|partita|sede|siège|head office|share capital|cap\.\s?soc)\b"###,
    )
);
regex!(
    LEGAL_FORM,
    concat!(
        r###"(?i)(?<![\w.])(?:gmbh|ag|kg|ohg|e\.?\s?v|se|s\.?\s?a\.?\s?s\.?|s\.?\s?a\.?|sa|sas|sasu|sarl"###,
        r###"|s\.?\s?à\s?r\.?\s?l|sàrl|eurl|scs|snc|b\.?\s?v\.?|n\.?\s?v\.?|bvba|vzw|asbl|cvba|ltd|limited|plc|llp"###,
        r###"|llc|inc|spa|s\.?p\.?a|s\.?r\.?l|srl|s\.?l\.?|sl|slu|lda|uab|ab|as|asa|a/s|aps|oy|oyj|hf|ehf|ohf"###,
        r###"|sp\.?\s?z\s?o\.?\s?o|s\.?r\.?o|a\.?s|d\.?o\.?o|d\.?d|kft|zrt|nyrt|bt|sia|as|aktsiaselts|oü|ou|aps|ae"###,
        r###"|α\.?ε\.?|ε\.?π\.?ε|ike|ι\.?κ\.?ε|ltd\.?|co\.?)(?![\w])\.?"###,
    )
);
regex!(
    ADDRESS_LABEL,
    concat!(
        r###"(?<!\w)(?:correspondence\ address|folkbokforingsadress|mailing\ address|postal\ address|bostedsadresse"###,
        r###"|wohnanschrift|hauptwohnsitz|meldeadresse|zamieszkania|trvaly\ pobyt|fakturovacia|heimilisfang"###,
        r###"|wohnadresse|postadresse|residencia|postadress|διευθυνση|anschrift|indirizzo|domicilie|demeurant"###,
        r###"|domicilio|residenza|direccion|lives\ at|domicile|bydliste|wohnsitz|resident|endereco|residing|address"###,
        r###"|adresas|wohnort|aadress|adresse|lakcim|adrese|adresa|osoite|naslov|morada|bopæl|adres|cim)(?!\w)"###,
    )
);
regex!(
    BAD_ADDRESS_LABEL,
    concat!(
        r###"(?<!\w)(?:en\ cas\ de\ non\ distribution|empfanger\ der\ zahlung|indirizzo\ precedente"###,
        r###"|registered\ office|previous\ address|ancienne\ adresse|return\ address|if\ undelivered|former\ address"###,
        r###"|geschaftssitz|beneficiaire|head\ office|old\ address|sede\ legale|expediteur|succursale|remitente"###,
        r###"|vorherige|mittente|absender|fruhere|filiale|agence|sender|retour|branch|payee|siege)(?!\w)"###,
    )
);
regex!(
    NOT_PERSON,
    concat!(
        r###"(?<!\w)(?:versicherungen|informationen|assicurazioni|kundenservice|vertrouwelijk|informations"###,
        r###"|confidential|confidentiel|destinataire|gouvernement|recouvrement|versicherung|vertraulich|persoonlijk"###,
        r###"|information|kontoauszug|assurances|udbetaling|personlich|mitteilung|department|innehavare|government"###,
        r###"|greiðandi|abteilung|personnel|statement|publiques|dettaglio|empfanger|titulaire|platitelj|assurance"###,
        r###"|agreement|ministere|moketojas|principal|recipient|ubersicht|riservato|szekhelye|courrier|gemeinde"###,
        r###"|overview|platitor|ministry|contract|personal|betaling|schedule|rechnung|finances|paiement|gavejas"###,
        r###"|payment|maksaja|details|facture|invoice|agentur|summary|behorde|council|veicolo|vertrag|contrat"###,
        r###"|zahlung|commune|płatnik|energie|releve|compte|office|platce|payeur|platca|mairie|banque|energy|center"###,
        r###"|cheque|centre|comune|public|agence|resume|notice|zahler|payer|stadt|banca|targa|pole|bank|avis|ceg"###,
        r###"|amt)(?!\w)"###,
    )
);
regex!(
    STREET_SUFFIX,
    concat!(
        r###"\w{3,}(?:strasse|str\.|gasse|weg|platz|allee|ring|damm|ufer|steig|straat|laan|gracht|plein|kade|dijk"###,
        r###"|gade|vej|gata|gatan|vagen|vag|veien|vei|katu|tie|kuja|iela|utca|ulica|ulice|cesta|vegur|braut)(?!\w)"###,
    )
);
regex!(
    STUCK_NUMBER,
    r###"(?<=[^\W\d_]{4})(?=\d{1,4}(?:[a-zA-Z]|[/-]\S*)?$)"###
);
regex!(
    STUCK_CITY,
    r###"^(\d{4,5})(?=[A-ZÀ-ÖØ-ÞĀ-ŽΑ-ΩΆ-Ώ][\w'’-]{2,}$)"###
);
regex!(
    POSTCODE_0,
    r###"(?<![\w-])(?:[A-Z]{1,2}\d[A-Z\d]?|GIR)\s?\d[A-Z]{2}(?!\w)"###
);
regex!(
    POSTCODE_1,
    r###"(?<![\w-])[AC-FHKNPRTV-Y]\d{2}\s?[AC-FHKNPRTV-Y\d]{4}(?!\w)"###
);
regex!(POSTCODE_2, r###"(?<![\w-])[A-Z]{3}\s?\d{4}(?!\w)"###);
regex!(
    POSTCODE_3,
    r###"(?<![\w-])[1-9]\d{3}\s?(?!SS|SD|SA)[A-Z]{2}(?![\w-])"###
);
regex!(POSTCODE_4, r###"(?<![\w.,-])\d{4}-\d{3}(?![\w.,-])"###);
regex!(POSTCODE_5, r###"(?<![\w.,-])\d{2}-\d{3}(?![\w.,-])"###);
regex!(
    POSTCODE_6,
    r###"(?<![\w-])(?:[A-Z]{1,3})\s?-\s?\d{3,5}(?![\w.,-])"###
);
regex!(POSTCODE_7, r###"(?<![\w.,/-])\d{5}(?![\w.,/-])"###);
regex!(POSTCODE_8, r###"(?<![\w.,/-])\d{3}\s\d{2}(?![\w.,/-])"###);
regex!(POSTCODE_9, r###"(?<![\w.,/-])\d{4}(?![\w.,/-])"###);
regex!(POSTCODE_10, r###"(?<![\w.,/-])\d{6}(?![\w.,/-])"###);
regex!(POSTCODE_11, r###"(?<![\w.,/-])\d{3}(?![\w.,/-])"###);
regex!(
    POSTCODE_12,
    r###"(?<![\w.,/-])\d{4,5}(?=[A-ZÀ-ÖØ-ÞĀ-ŽΑ-ΩΆ-Ώ][\w'’-]{2,})"###
);

use super::{
    dates::{base_dates, base_month},
    holder::{labelled_name, strip_name},
    rows::Row,
    text::{fcmp, fold, is_alpha, letters, split_words, trim, unit},
    AddressCandidate,
};

const POSTCODES: &[(f64, &Regex)] = &[
    (3.0, &POSTCODE_0),
    (3.0, &POSTCODE_1),
    (3.0, &POSTCODE_2),
    (3.0, &POSTCODE_3),
    (3.0, &POSTCODE_4),
    (3.0, &POSTCODE_5),
    (3.0, &POSTCODE_6),
    (2.0, &POSTCODE_7),
    (2.0, &POSTCODE_8),
    (1.5, &POSTCODE_9),
    (1.5, &POSTCODE_10),
    (1.5, &POSTCODE_12),
    (1.0, &POSTCODE_11),
];

regex!(CEDEX, r"(?i)cedex(?:\s*\d+)?");

fn postcode_strength(text: &str) -> Option<f64> {
    if !text.chars().any(crate::features::is_decimal) {
        return None;
    }
    let mut dates = None;
    for &(strength, pattern) in POSTCODES {
        for hit in pattern.matches(text) {
            let before = &text[..hit.start()];
            let after = &text[hit.end()..];
            let city = CITY_AFTER.find(after);
            let valid = if strength >= 3.0 {
                true
            } else if strength < 1.5 && split_words(text).count() > 4 {
                false
            } else if let Some(city) =
                city.filter(|_| !*dates.get_or_insert_with(|| !base_dates(text).is_empty()))
            {
                let word = city.as_str().trim_matches([' ', ',']).to_lowercase();
                base_month(&word).is_none() && !NOT_LOCALITY.full_match(&fold(&word))
            } else {
                strength >= 2.0 && CITY_BEFORE.is_match(before) && trim(after).is_empty()
            };
            if valid {
                return Some(strength);
            }
        }
    }
    None
}

fn is_noise(row: &Row) -> bool {
    (NOISE.is_match(&row.text) && postcode_strength(&row.text).is_none())
        || (LABEL_VALUE.is_match(&row.text)
            && !ADDRESS_LABEL.is_match(&fold(row.text.split(':').next().unwrap())))
}

pub(super) fn street_word(text: &str) -> bool {
    let folded = fold(text);
    STREET_WORDS.is_match(&folded) || STREET_SUFFIX.is_match(&folded) || STREET_ABBR.is_match(text)
}

pub(super) fn is_streetlike(text: &str) -> bool {
    street_word(text) || (STREET_NUMBER.is_match(text) && letters(text) >= 3)
}

fn is_country(text: &str) -> bool {
    let folded = fold(text);
    let country = folded.trim_matches([' ', '.', ',', '-']);
    !country.is_empty() && COUNTRIES.full_match(country)
}

fn neighbour(rows: &[Row], row: usize, above: bool, block_x0: f64) -> Option<usize> {
    let current = &rows[row];
    rows.iter()
        .enumerate()
        .filter(|&(index, other)| {
            let (distance, order) = if above {
                (
                    current.y0 - other.y1,
                    other.y1 <= current.y0 + 0.4 * current.height,
                )
            } else {
                (
                    other.y0 - current.y1,
                    other.y0 >= current.y1 - 0.4 * current.height,
                )
            };
            let height = current.height.max(other.height);
            let offset = (block_x0 - other.x0).abs();
            let aligned = offset <= 2.5 * height
                || (other.x0 >= block_x0 - height
                    && other.x0 <= block_x0 + 0.5 * (current.x1 - block_x0)
                    && offset <= 6.0 * height);
            let ratio = other.height
                / if current.height == 0.0 {
                    1.0
                } else {
                    current.height
                };
            index != row
                && order
                && distance <= 1.6 * height
                && aligned
                && (0.55..=1.8).contains(&ratio)
        })
        .min_by(|(_, a), (_, b)| {
            if above {
                fcmp(b.y1, a.y1)
            } else {
                fcmp(a.y0, b.y0)
            }
        })
        .map(|(index, _)| index)
}

pub(super) struct Candidate {
    block: Vec<usize>,
    anchor: usize,
    strength: f64,
    name: Option<usize>,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Salutation,
    Name,
    Word,
    Street,
    Title,
}

fn grow(rows: &[Row], anchor: usize, strength: f64) -> Candidate {
    use super::holder::{is_namelike, name_stop, salutation, strip_salutation};

    let x0 = rows[anchor].x0;
    let mut window = Vec::new();
    let mut current = anchor;
    let mut skipped = 0;
    for _ in 0..6 {
        let Some(above) = neighbour(rows, current, true, x0) else {
            break;
        };
        let row = &rows[above];
        let text = trim(&row.text);
        if name_stop(text)
            || BAD_ADDRESS_LABEL.is_match(&row.folded)
            || split_words(text).count() > 10
        {
            break;
        }
        if (ADDRESS_LABEL.is_match(&row.folded) && !is_streetlike(text)) || text.ends_with(':') {
            break;
        }
        if is_noise(row) {
            if skipped >= 2 {
                break;
            }
            skipped += 1;
            current = above;
            continue;
        }
        if postcode_strength(text).is_some() && !street_word(text) {
            break;
        }
        let kind = if is_namelike(text) && !is_country(text) {
            if salutation(text) {
                Kind::Salutation
            } else {
                let stripped = strip_salutation(text);
                if split_words(&stripped).count() >= 2 && !NOT_PERSON.is_match(&fold(&stripped)) {
                    Kind::Name
                } else {
                    Kind::Word
                }
            }
        } else if is_streetlike(text) {
            Kind::Street
        } else {
            break;
        };
        window.push((above, kind));
        current = above;
    }
    for i in 1..window.len() {
        if window[i].1 == Kind::Salutation && strip_name(&rows[window[i].0].text).is_none() {
            window[i - 1].1 = Kind::Salutation;
            window[i].1 = Kind::Title;
        }
    }
    let name = window
        .iter()
        .position(|&(_, kind)| kind == Kind::Salutation)
        .or_else(|| {
            let first_street = window.iter().position(|&(_, kind)| kind == Kind::Street);
            window.iter().enumerate().rposition(|(i, &(_, kind))| {
                kind == Kind::Name && first_street.is_none_or(|street| i > street)
            })
        });
    let above = window[..name.unwrap_or(window.len())].iter().rev();
    let first_street = above
        .clone()
        .position(|&(_, kind)| kind == Kind::Street)
        .unwrap_or(0);
    let mut block: Vec<_> = above.skip(first_street).map(|&(index, _)| index).collect();
    block.push(anchor);
    extend_down(rows, &mut block, x0);
    Candidate {
        block,
        anchor,
        strength,
        name: name.map(|i| window[i].0),
    }
}

fn extend_down(rows: &[Row], block: &mut Vec<usize>, x0: f64) {
    for _ in 0..2 {
        let current = *block.last().unwrap();
        let Some(below) = neighbour(rows, current, false, x0) else {
            break;
        };
        let row = &rows[below];
        let previous = &rows[current];
        let text = trim(&row.text);
        let mut no_separator = text
            .chars()
            .filter(|ch| !matches!(ch, ' ' | '-'))
            .peekable();
        let is_upper =
            text.chars().any(char::is_uppercase) && !text.chars().any(char::is_lowercase);
        if is_country(text)
            || CEDEX.full_match(text)
            || (no_separator.peek().is_some()
                && no_separator.all(is_alpha)
                && split_words(text).count() <= 2
                && is_upper
                && row.y0 - previous.y1 < 0.8 * previous.height
                && (row.x0 - x0).abs() < 1.2 * previous.height
                && !is_noise(row))
        {
            block.push(below);
        } else {
            break;
        }
    }
}

pub(super) fn candidates_of(rows: &[Row]) -> Vec<Candidate> {
    rows.iter()
        .enumerate()
        .filter_map(|(index, row)| {
            let strength = postcode_strength(&row.text)?;
            (split_words(&row.text).count() <= 12 && base_dates(&row.text).is_empty())
                .then(|| grow(rows, index, strength))
        })
        .collect()
}

fn label_near(rows: &[Row], cand: &Candidate, pattern: &Regex) -> bool {
    let first = &rows[cand.name.unwrap_or(cand.block[0])];
    rows.iter().any(|row| {
        ((row.y1 <= first.y0 + 0.3 * first.height
            && first.y0 - row.y1 <= 2.5 * first.height
            && row.x0 < first.x1
            && row.x1 > first.x0 - 3.0 * first.height)
            || (first.same_row(row) && row.x1 <= first.x0 + first.height))
            && pattern.is_match(&row.folded)
    }) || pattern.is_match(&rows[cand.block[0]].folded)
}

const ADDRESS_WEIGHTS: [f64; 16] = [
    1.0, 2.0, 1.0, 1.5, -2.5, 1.0, -1.5, -1.0, -2.0, -2.0, -1.5, -1.5, -1.0, -1.0, -1.0, -0.75,
];

fn features(
    rows: &[Row],
    cand: &Candidate,
    height: f64,
    median: f64,
    issuer: Option<usize>,
) -> [f64; 16] {
    let block = || cand.block.iter().map(|&index| &rows[index]);
    let first = &rows[cand.block[0]];
    let last = &rows[*cand.block.last().unwrap()];
    let anchor = &rows[cand.anchor];
    let top = cand.name.map_or(first.y0, |index| rows[index].y0);
    let right = block().map(|row| row.x1).reduce(f64::max).unwrap();
    let signs = rows
        .iter()
        .enumerate()
        .filter(|&(index, row)| {
            (cand.block.contains(&index)
                || (Some(index) != cand.name
                    && (row.cy - anchor.cy).abs() <= 3.5 * anchor.height + (anchor.y0 - top)
                    && row.x1 > first.x0 - anchor.height
                    && row.x0 < right + anchor.height))
                && ISSUER_SIGNS.is_match(&row.text)
        })
        .count();
    let tallest = block().map(|row| row.height).reduce(f64::max).unwrap();
    [
        cand.strength,
        unit(cand.name.is_some()),
        unit(
            cand.block
                .iter()
                .any(|&index| index != cand.anchor && is_streetlike(&rows[index].text)),
        ),
        unit(label_near(rows, cand, &ADDRESS_LABEL)),
        unit(label_near(rows, cand, &BAD_ADDRESS_LABEL)),
        unit(top < 0.45 * height),
        unit(last.y1 > 0.82 * height),
        signs.min(3) as f64,
        unit(
            cand.name.is_some_and(|index| {
                Some(index) == issuer || LEGAL_FORM.is_match(&rows[index].text)
            }),
        ),
        unit(issuer.is_some_and(|index| cand.block.contains(&index))),
        unit(block().any(|row| LEGAL_FORM.is_match(&row.text))),
        unit(cand.block.len() == 1 && SENDER.is_match(&first.text)),
        unit(tallest > 1.7 * median),
        unit(tallest < 0.75 * median && cand.block.len() == 1),
        unit(split_words(&anchor.text).count() > 7),
        unit(block().any(|row| row.text.contains(':'))),
    ]
}

fn score(values: [f64; 16]) -> f64 {
    ADDRESS_WEIGHTS
        .into_iter()
        .zip(values)
        .map(|(weight, value)| weight * value)
        .sum()
}

pub(super) fn strong_named(
    rows: &[Row],
    candidates: &[Candidate],
    height: f64,
    median: f64,
) -> bool {
    candidates
        .iter()
        .any(|cand| cand.name.is_some() && score(features(rows, cand, height, median, None)) >= 7.0)
}

pub(super) fn clean_address_line(text: &str) -> String {
    let mut cleaned = Vec::new();
    for word in split_words(text) {
        let spaced = STUCK_NUMBER.replace_all(word, " ");
        let spaced = STUCK_CITY.replace_all(&spaced, "${1} ");
        cleaned.extend(split_words(&spaced).map(str::to_owned));
    }
    cleaned.join(" ")
}

pub(super) fn ranked_addresses(
    rows: &[Row],
    candidates: &[Candidate],
    height: f64,
    median: f64,
    issuer: Option<usize>,
) -> (Option<String>, Option<Vec<String>>, Vec<AddressCandidate>) {
    let mut ranked: Vec<_> = candidates
        .iter()
        .map(|cand| {
            let values = features(rows, cand, height, median, issuer);
            let output = AddressCandidate {
                lines: cand
                    .block
                    .iter()
                    .map(|&index| clean_address_line(&rows[index].text))
                    .collect(),
                name: cand.name.and_then(|index| strip_name(&rows[index].text)),
                rule_score: score(values),
                features: values.into_iter().map(|value| value as f32).collect(),
            };
            (cand.name.is_some(), rows[cand.anchor].y0, output)
        })
        .collect();
    ranked.sort_by(|a, b| fcmp(b.2.rule_score, a.2.rule_score).then_with(|| fcmp(a.1, b.1)));
    let (name, address) = match ranked.first() {
        Some((has_name, _, best)) if best.rule_score >= 3.0 => (
            if *has_name {
                best.name.clone()
            } else {
                labelled_name(rows)
            },
            Some(best.lines.clone()),
        ),
        _ => (labelled_name(rows), None),
    };
    (
        name,
        address,
        ranked.into_iter().map(|(_, _, cand)| cand).collect(),
    )
}
