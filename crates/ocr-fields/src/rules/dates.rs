use super::regex::{regex, Regex};

regex!(
    BASE_DATE_NUMERIC,
    concat!(
        r###"(?<![\d.])(\d{4})\s?[-./]\s?(\d{1,2})\s?[-./]\s?(\d{1,2})\.?(?!\d)"###,
        r###"|(?<![\d.])(\d{1,2})\s?[-./]\s?(\d{1,2})\s?[-./]\s?(\d{4}|\d{2})(?![\d])"###,
    )
);
regex!(
    BASE_DATE_WORD,
    concat!(
        r###"(?i)(?<!\w)(\d{1,2})\.?\s*[-/ ]?\s*(października|septiembre|fevereiro|september|septembre|settembre"###,
        r###"|noviembre|listopada|diciembre|stycznia|february|febbraio|februari|augustus|sierpnia|setembro|września"###,
        r###"|november|novembre|novembro|december|dezember|décembre|decembre|dicembre|desember|dezembro|january"###,
        r###"|janvier|gennaio|januari|janeiro|februar|février|fevrier|febrero|czerwca|juillet|october|oktober"###,
        r###"|octobre|octubre|ottobre|outubro|grudnia|januar|aprile|maggio|giugno|luglio|august|agosto|enero|leden"###,
        r###"|march|maerz|marzo|maart|março|marca|april|avril|abril|junio|junho|julio|julho|lipca|luty|märz|mars"###,
        r###"|mayo|maio|maja|june|juni|juin|july|juli|août|aout|ogos|sept|jan|ιαν|feb|mar|mac|apr|may|mai|mei|jun"###,
        r###"|jul|aug|ago|sep|oct|okt|nov|dec|dis)\.?,?\s*[-/ ]?\s*(\d{4}|\d{2})(?!\d)|(?<!\w)(października"###,
        r###"|septiembre|fevereiro|september|septembre|settembre|noviembre|listopada|diciembre|stycznia|february"###,
        r###"|febbraio|februari|augustus|sierpnia|setembro|września|november|novembre|novembro|december|dezember"###,
        r###"|décembre|decembre|dicembre|desember|dezembro|january|janvier|gennaio|januari|janeiro|februar|février"###,
        r###"|fevrier|febrero|czerwca|juillet|october|oktober|octobre|octubre|ottobre|outubro|grudnia|januar|aprile"###,
        r###"|maggio|giugno|luglio|august|agosto|enero|leden|march|maerz|marzo|maart|março|marca|april|avril|abril"###,
        r###"|junio|junho|julio|julho|lipca|luty|märz|mars|mayo|maio|maja|june|juni|juin|july|juli|août|aout|ogos"###,
        r###"|sept|jan|ιαν|feb|mar|mac|apr|may|mai|mei|jun|jul|aug|ago|sep|oct|okt|nov|dec"###,
        r###"|dis)\.?\s+(\d{1,2}),?\s+(\d{4})(?!\d)"###,
    )
);
regex!(
    BASE_DATE_ANY,
    concat!(
        r###"(?i)(?<![\d.])(\d{4})\s?[-./]\s?(\d{1,2})\s?[-./]\s?(\d{1,2})\.?(?!\d)"###,
        r###"|(?<![\d.])(\d{1,2})\s?[-./]\s?(\d{1,2})\s?[-./]\s?(\d{4}|\d{2})(?![\d])"###,
        r###"|(?<!\w)(\d{1,2})\.?\s*[-/ ]?\s*(października|septiembre|fevereiro|september|septembre|settembre"###,
        r###"|noviembre|listopada|diciembre|stycznia|february|febbraio|februari|augustus|sierpnia|setembro|września"###,
        r###"|november|novembre|novembro|december|dezember|décembre|decembre|dicembre|desember|dezembro|january"###,
        r###"|janvier|gennaio|januari|janeiro|februar|février|fevrier|febrero|czerwca|juillet|october|oktober"###,
        r###"|octobre|octubre|ottobre|outubro|grudnia|januar|aprile|maggio|giugno|luglio|august|agosto|enero|leden"###,
        r###"|march|maerz|marzo|maart|março|marca|april|avril|abril|junio|junho|julio|julho|lipca|luty|märz|mars"###,
        r###"|mayo|maio|maja|june|juni|juin|july|juli|août|aout|ogos|sept|jan|ιαν|feb|mar|mac|apr|may|mai|mei|jun"###,
        r###"|jul|aug|ago|sep|oct|okt|nov|dec|dis)\.?,?\s*[-/ ]?\s*(\d{4}|\d{2})(?!\d)|(?<!\w)(października"###,
        r###"|septiembre|fevereiro|september|septembre|settembre|noviembre|listopada|diciembre|stycznia|february"###,
        r###"|febbraio|februari|augustus|sierpnia|setembro|września|november|novembre|novembro|december|dezember"###,
        r###"|décembre|decembre|dicembre|desember|dezembro|january|janvier|gennaio|januari|janeiro|februar|février"###,
        r###"|fevrier|febrero|czerwca|juillet|october|oktober|octobre|octubre|ottobre|outubro|grudnia|januar|aprile"###,
        r###"|maggio|giugno|luglio|august|agosto|enero|leden|march|maerz|marzo|maart|março|marca|april|avril|abril"###,
        r###"|junio|junho|julio|julho|lipca|luty|märz|mars|mayo|maio|maja|june|juni|juin|july|juli|août|aout|ogos"###,
        r###"|sept|jan|ιαν|feb|mar|mac|apr|may|mai|mei|jun|jul|aug|ago|sep|oct|okt|nov|dec"###,
        r###"|dis)\.?\s+(\d{1,2}),?\s+(\d{4})(?!\d)"###,
    )
);
regex!(
    BASE_DATE_LABEL,
    concat!(
        r###"(?i)\b(?:date|dated|datum|fecha|data|dato|päiväys|päivämäärä|kuupäev|dátum|datums|дата|ημερομηνία"###,
        r###"|tarikh|tanggal|tgl|issued|ausgestellt|émis|le)\b|日期"###,
    )
);
regex!(
    BASE_DATE_AVOID,
    concat!(
        r###"(?i)\b(?:due|fällig\w*|échéance|vencimiento|scadenza|vervaldatum|termin\w*|lejárat\w*|splatnost\w*"###,
        r###"|eräpäivä|maksetähtaeg|birth|born|geb\w*|naissance|nacimiento|nascita|expir\w*|valid\w*|gültig\w*|from"###,
        r###"|to|bis|von|du|au|period\w*|zeitraum|période)\b"###,
    )
);
regex!(
    DAY_FIRST_WORD,
    concat!(
        r###"(?<!\w)(\d{1,2})\.?\s*(?:de\s+|-|/)?\s*(pazdziernika|φεβρουαριου|φεβρουαριοσ|maaliskuuta|σεπτεμβριου"###,
        r###"|σεπτεμβριοσ|marraskuuta|tammikuuta|ιανουαριου|ιανουαριοσ|helmikuuta|huhtikuuta|toukokuuta|heinakuuta"###,
        r###"|septiembre|szeptember|septembrie|septembris|joulukuuta|δεκεμβριου|δεκεμβριοσ|fevereiro|februarja"###,
        r###"|februarie|februaris|maaliskuu|balandzio|kesakuuta|augusztus|rugpjucio|rugpjutis|αυγουστου|αυγουστοσ"###,
        r###"|september|septembre|settembre|septembra|syyskuuta|settembru|lokakuuta|listopada|octombrie|οκτωβριου"###,
        r###"|οκτωβριοσ|noviembre|listopadu|marraskuu|studenoga|noiembrie|novembris|lapkricio|lapkritis|νοεμβριου"###,
        r###"|νοεμβριοσ|diciembre|decembrie|detsember|decembris|stycznia|januarja|tammikuu|sijecanj|sijecnja"###,
        r###"|ianuarie|janvaris|february|febbraio|februari|februara|helmikuu|veebruar|kwietnia|huhtikuu|balandis"###,
        r###"|απριλιου|απριλιοσ|toukokuu|birzelio|birzelis|cervenec|cervence|heinakuu|augustus|sierpnia|elokuuta"###,
        r###"|kolovoza|setembro|wrzesnia|rugsejis|listopad|oktoober|oktobris|november|novembre|novembro|novembra"###,
        r###"|novembru|december|dezember|decembre|dicembre|desember|dezembro|prosinec|prosince|decembra|joulukuu"###,
        r###"|prosinac|prosinca|gruodzio|dicembru|january|janvier|gennaio|januari|janeiro|januara|jaanuar|janvara"###,
        r###"|februar|fevrier|febrero|veljaca|veljace|vasario|vasaris|marcius|μαρτιου|μαρτιοσ|aprilis|travanj"###,
        r###"|travnja|aprilie|svibanj|svibnja|geguzes|czerwca|kesakuu|ιουνιου|ιουνιοσ|juillet|ιουλιου|ιουλιοσ"###,
        r###"|augusta|kolovoz|augusts|awwissu|syyskuu|rugsejo|october|oktober|octobre|octubre|ottobre|outubro"###,
        r###"|oktobra|lokakuu|ottubru|studeni|grudnia|gruodis|januar|sausio|sausis|jannar|lutego|brezen|brezna"###,
        r###"|ozujak|ozujka|martie|aprile|aprila|aprill|maggio|kveten|kvetna|geguze|giugno|cerven|cervna|junius"###,
        r###"|lipanj|lipnja|junijs|junija|luglio|julius|srpanj|srpnja|julijs|julija|liepos|august|agosto|avgust"###,
        r###"|elokuu|spalio|spalis|enero|leden|ledna|unora|march|maerz|marzo|maart|marco|marca|marec|marts|marta"###,
        r###"|kovas|marzu|april|avril|abril|duben|dubna|majus|maijs|maija|μαιου|μαιοσ|mejju|junio|junho|junij|iunie"###,
        r###"|juuni|gunju|julio|julho|lipca|julij|iulie|juuli|liepa|lulju|srpen|srpna|agust|rujan|rujna|rijen|rijna"###,
        r###"|janv|febr|fevr|luty|unor|frar|marz|mars|kovo|mayo|maio|maja|june|juni|juin|juna|ιουν|juil|july|juli"###,
        r###"|jula|ιουλ|aout|ogos|sept|zari|jan|ene|gen|ιαν|feb|fev|φεβ|mar|mrt|μαρ|apr|avr|abr|απρ|may|mai|mei|maj"###,
        r###"|jun|jul|aug|ago|αυγ|sep|set|σεπ|oct|okt|ott|οκτ|nov|νοε|dec|dez|dic|δεκ)\.?,?\s*(?:de\s+|-"###,
        r###"|/)?\s*(\d{4}|\d{2})(?!\d)"###,
    )
);
regex!(
    MONTH_FIRST_WORD,
    concat!(
        r###"(?<!\w)(pazdziernika|φεβρουαριου|φεβρουαριοσ|maaliskuuta|σεπτεμβριου|σεπτεμβριοσ|marraskuuta|tammikuuta"###,
        r###"|ιανουαριου|ιανουαριοσ|helmikuuta|huhtikuuta|toukokuuta|heinakuuta|septiembre|szeptember|septembrie"###,
        r###"|septembris|joulukuuta|δεκεμβριου|δεκεμβριοσ|fevereiro|februarja|februarie|februaris|maaliskuu"###,
        r###"|balandzio|kesakuuta|augusztus|rugpjucio|rugpjutis|αυγουστου|αυγουστοσ|september|septembre|settembre"###,
        r###"|septembra|syyskuuta|settembru|lokakuuta|listopada|octombrie|οκτωβριου|οκτωβριοσ|noviembre|listopadu"###,
        r###"|marraskuu|studenoga|noiembrie|novembris|lapkricio|lapkritis|νοεμβριου|νοεμβριοσ|diciembre|decembrie"###,
        r###"|detsember|decembris|stycznia|januarja|tammikuu|sijecanj|sijecnja|ianuarie|janvaris|february|febbraio"###,
        r###"|februari|februara|helmikuu|veebruar|kwietnia|huhtikuu|balandis|απριλιου|απριλιοσ|toukokuu|birzelio"###,
        r###"|birzelis|cervenec|cervence|heinakuu|augustus|sierpnia|elokuuta|kolovoza|setembro|wrzesnia|rugsejis"###,
        r###"|listopad|oktoober|oktobris|november|novembre|novembro|novembra|novembru|december|dezember|decembre"###,
        r###"|dicembre|desember|dezembro|prosinec|prosince|decembra|joulukuu|prosinac|prosinca|gruodzio|dicembru"###,
        r###"|january|janvier|gennaio|januari|janeiro|januara|jaanuar|janvara|februar|fevrier|febrero|veljaca"###,
        r###"|veljace|vasario|vasaris|marcius|μαρτιου|μαρτιοσ|aprilis|travanj|travnja|aprilie|svibanj|svibnja"###,
        r###"|geguzes|czerwca|kesakuu|ιουνιου|ιουνιοσ|juillet|ιουλιου|ιουλιοσ|augusta|kolovoz|augusts|awwissu"###,
        r###"|syyskuu|rugsejo|october|oktober|octobre|octubre|ottobre|outubro|oktobra|lokakuu|ottubru|studeni"###,
        r###"|grudnia|gruodis|januar|sausio|sausis|jannar|lutego|brezen|brezna|ozujak|ozujka|martie|aprile|aprila"###,
        r###"|aprill|maggio|kveten|kvetna|geguze|giugno|cerven|cervna|junius|lipanj|lipnja|junijs|junija|luglio"###,
        r###"|julius|srpanj|srpnja|julijs|julija|liepos|august|agosto|avgust|elokuu|spalio|spalis|enero|leden|ledna"###,
        r###"|unora|march|maerz|marzo|maart|marco|marca|marec|marts|marta|kovas|marzu|april|avril|abril|duben|dubna"###,
        r###"|majus|maijs|maija|μαιου|μαιοσ|mejju|junio|junho|junij|iunie|juuni|gunju|julio|julho|lipca|julij|iulie"###,
        r###"|juuli|liepa|lulju|srpen|srpna|agust|rujan|rujna|rijen|rijna|janv|febr|fevr|luty|unor|frar|marz|mars"###,
        r###"|kovo|mayo|maio|maja|june|juni|juin|juna|ιουν|juil|july|juli|jula|ιουλ|aout|ogos|sept|zari|jan|ene|gen"###,
        r###"|ιαν|feb|fev|φεβ|mar|mrt|μαρ|apr|avr|abr|απρ|may|mai|mei|maj|jun|jul|aug|ago|αυγ|sep|set|σεπ|oct|okt"###,
        r###"|ott|οκτ|nov|νοε|dec|dez|dic|δεκ)\.?\s+(\d{1,2})(?:st|nd|rd|th)?,?\s+(\d{4})(?!\d)"###,
    )
);
regex!(
    YEAR_FIRST_WORD,
    concat!(
        r###"(?<!\d)(\d{4})\.?\s*(?:m\.|gada|г\.)?\s*(pazdziernika|φεβρουαριου|φεβρουαριοσ|maaliskuuta|σεπτεμβριου"###,
        r###"|σεπτεμβριοσ|marraskuuta|tammikuuta|ιανουαριου|ιανουαριοσ|helmikuuta|huhtikuuta|toukokuuta|heinakuuta"###,
        r###"|septiembre|szeptember|septembrie|septembris|joulukuuta|δεκεμβριου|δεκεμβριοσ|fevereiro|februarja"###,
        r###"|februarie|februaris|maaliskuu|balandzio|kesakuuta|augusztus|rugpjucio|rugpjutis|αυγουστου|αυγουστοσ"###,
        r###"|september|septembre|settembre|septembra|syyskuuta|settembru|lokakuuta|listopada|octombrie|οκτωβριου"###,
        r###"|οκτωβριοσ|noviembre|listopadu|marraskuu|studenoga|noiembrie|novembris|lapkricio|lapkritis|νοεμβριου"###,
        r###"|νοεμβριοσ|diciembre|decembrie|detsember|decembris|stycznia|januarja|tammikuu|sijecanj|sijecnja"###,
        r###"|ianuarie|janvaris|february|febbraio|februari|februara|helmikuu|veebruar|kwietnia|huhtikuu|balandis"###,
        r###"|απριλιου|απριλιοσ|toukokuu|birzelio|birzelis|cervenec|cervence|heinakuu|augustus|sierpnia|elokuuta"###,
        r###"|kolovoza|setembro|wrzesnia|rugsejis|listopad|oktoober|oktobris|november|novembre|novembro|novembra"###,
        r###"|novembru|december|dezember|decembre|dicembre|desember|dezembro|prosinec|prosince|decembra|joulukuu"###,
        r###"|prosinac|prosinca|gruodzio|dicembru|january|janvier|gennaio|januari|janeiro|januara|jaanuar|janvara"###,
        r###"|februar|fevrier|febrero|veljaca|veljace|vasario|vasaris|marcius|μαρτιου|μαρτιοσ|aprilis|travanj"###,
        r###"|travnja|aprilie|svibanj|svibnja|geguzes|czerwca|kesakuu|ιουνιου|ιουνιοσ|juillet|ιουλιου|ιουλιοσ"###,
        r###"|augusta|kolovoz|augusts|awwissu|syyskuu|rugsejo|october|oktober|octobre|octubre|ottobre|outubro"###,
        r###"|oktobra|lokakuu|ottubru|studeni|grudnia|gruodis|januar|sausio|sausis|jannar|lutego|brezen|brezna"###,
        r###"|ozujak|ozujka|martie|aprile|aprila|aprill|maggio|kveten|kvetna|geguze|giugno|cerven|cervna|junius"###,
        r###"|lipanj|lipnja|junijs|junija|luglio|julius|srpanj|srpnja|julijs|julija|liepos|august|agosto|avgust"###,
        r###"|elokuu|spalio|spalis|enero|leden|ledna|unora|march|maerz|marzo|maart|marco|marca|marec|marts|marta"###,
        r###"|kovas|marzu|april|avril|abril|duben|dubna|majus|maijs|maija|μαιου|μαιοσ|mejju|junio|junho|junij|iunie"###,
        r###"|juuni|gunju|julio|julho|lipca|julij|iulie|juuli|liepa|lulju|srpen|srpna|agust|rujan|rujna|rijen|rijna"###,
        r###"|janv|febr|fevr|luty|unor|frar|marz|mars|kovo|mayo|maio|maja|june|juni|juin|juna|ιουν|juil|july|juli"###,
        r###"|jula|ιουλ|aout|ogos|sept|zari|jan|ene|gen|ιαν|feb|fev|φεβ|mar|mrt|μαρ|apr|avr|abr|απρ|may|mai|mei|maj"###,
        r###"|jun|jul|aug|ago|αυγ|sep|set|σεπ|oct|okt|ott|οκτ|nov|νοε|dec|dez|dic|δεκ)\.?\s+(\d{1,2})(?!\d)"###,
    )
);
regex!(
    ISSUE_LABEL,
    concat!(
        r###"(?<!\w)(?:(?:invoice|bill|statement|issue|print|letter|document)\s*date|date\s*(?:of\s*)?(?:issue"###,
        r###"|invoice|statement)|date\s*(?:de\s*)?(?:la\s*)?(?:facture|d'emission|emission|edition|du\s*releve"###,
        r###"|d'etablissement)|fait\s*le|edite\s*le|emis\s*le|rechnungsdatum|ausstellungsdatum|ausgestellt"###,
        r###"|erstellt\s*am|druckdatum|belegdatum|datum\s*(?:der\s*)?(?:rechnung|ausstellung)|factuurdatum"###,
        r###"|datum\s*factuur|dagtekening|data\s*(?:di\s*)?(?:emissione|fattura|del\s*documento|documento|rilascio)"###,
        r###"|emessa\s*il|emesso\s*il|fecha\s*(?:de\s*)?(?:emision|factura|expedicion)|data\s*(?:de\s*)?(?:emissao"###,
        r###"|fatura)|fakturadatum|fakturadato|utskriftsdatum|udskrevet|utstedt|laskun\s*paivays|paivays"###,
        r###"|arve\s*kuupaev|kuupaev|datums|izrakstisanas|israsymo\s*data|kiallitas|kelt|szamla\s*kelte"###,
        r###"|datum\s*vystaveni|datum\s*vystavenia|data\s*wystawienia|datum\s*izdavanja|datum\s*racuna"###,
        r###"|datum\s*izstavitve|data\s*emiterii|data\s*facturii|ημερομηνια\s*(?:εκδοσης|εκδ)|utgafudagur|dagsetning"###,
        r###"|udstedelsesdato|date\s*issued|dated|issued\s*on|issued)"###,
    )
);
regex!(
    DATE_WORDS,
    r###"(?<!\w)(?:date|datum|fecha|data|dato|paivays|kuupaev|datums|дата|ημερομηνια|le|den|dne|dnia|il|el|am|on|op|d\.)(?!\w)"###
);
regex!(
    AVOID_LABEL,
    concat!(
        r###"(?<!\w)(?:(?:to|du|au|dal|al|end|fin|von|vom|bis|from|since|last|move|ende|nato|nata)(?!\w)|due"###,
        r###"|echeance|vencimiento|scadenza|vervaldatum|vervaldag|fallig|zahlbar|payable|pay\s*by|a\s*payer\s*avant"###,
        r###"|te\s*betalen\s*voor|termin|splatnost|lejarat|erapaiva|forfallsdato|forfaldsdato|forfallodag"###,
        r###"|maksetahtaeg|apmaksas|apmoketi|rok\s*placanja|dospijec|data\s*scadentei|birth|born|geb\.|geboren"###,
        r###"|geburt|naissance|nascita|nacimiento|nascimento|szuletes|urodzenia|narozeni|syntym|fodd|fodt|fodelse"###,
        r###"|γεννησης|period|zeitraum|periode|periodo|periodu|leistungszeitraum|valid|gultig|valable|valido|expir"###,
        r###"|until|jusqu|seit|depuis|desde|start|beginn|debut|inizio|letzte|dernier|ultimo|previous|vorherig"###,
        r###"|precedent|payment|zahlung|paiement|prelevement|lastschrift|abbuchung|addebito|incasso|domiciliation"###,
        r###"|reading|ablesung|releve\s*du|lettura|zahler|compteur|contract|vertrag|contrat|contratto|contrato"###,
        r###"|registered|eingetragen|anmeldung|einzug)"###,
    )
);
regex!(
    PLACE_DATE,
    r###"[a-z\u00c0-\u024f\u0370-\u03ff-]{3,},?\s*(?:le|den|dne|dnia|il|el|am|on|the)?\s*$"###
);
regex!(
    BROWSER_STAMP,
    r###"(?<![\d/])(\d{1,2})/(\d{1,2})/(\d{2}),?\s+\d{1,2}:\d{2}"###
);
const BASE_MONTHS: &[(&str, u32)] = &[
    ("abril", 4),
    ("ago", 8),
    ("agosto", 8),
    ("aout", 8),
    ("août", 8),
    ("apr", 4),
    ("april", 4),
    ("aprile", 4),
    ("aug", 8),
    ("august", 8),
    ("augustus", 8),
    ("avril", 4),
    ("czerwca", 6),
    ("dec", 12),
    ("december", 12),
    ("decembre", 12),
    ("desember", 12),
    ("dezember", 12),
    ("dezembro", 12),
    ("dicembre", 12),
    ("diciembre", 12),
    ("dis", 12),
    ("décembre", 12),
    ("enero", 1),
    ("feb", 2),
    ("febbraio", 2),
    ("febrero", 2),
    ("februar", 2),
    ("februari", 2),
    ("february", 2),
    ("fevereiro", 2),
    ("fevrier", 2),
    ("février", 2),
    ("gennaio", 1),
    ("giugno", 6),
    ("grudnia", 12),
    ("jan", 1),
    ("janeiro", 1),
    ("januar", 1),
    ("januari", 1),
    ("january", 1),
    ("janvier", 1),
    ("juillet", 7),
    ("juin", 6),
    ("jul", 7),
    ("julho", 7),
    ("juli", 7),
    ("julio", 7),
    ("july", 7),
    ("jun", 6),
    ("june", 6),
    ("junho", 6),
    ("juni", 6),
    ("junio", 6),
    ("leden", 1),
    ("lipca", 7),
    ("listopada", 11),
    ("luglio", 7),
    ("luty", 2),
    ("maart", 3),
    ("mac", 3),
    ("maerz", 3),
    ("maggio", 5),
    ("mai", 5),
    ("maio", 5),
    ("maja", 5),
    ("mar", 3),
    ("marca", 3),
    ("march", 3),
    ("mars", 3),
    ("marzo", 3),
    ("março", 3),
    ("may", 5),
    ("mayo", 5),
    ("mei", 5),
    ("märz", 3),
    ("nov", 11),
    ("november", 11),
    ("novembre", 11),
    ("novembro", 11),
    ("noviembre", 11),
    ("oct", 10),
    ("october", 10),
    ("octobre", 10),
    ("octubre", 10),
    ("ogos", 8),
    ("okt", 10),
    ("oktober", 10),
    ("ottobre", 10),
    ("outubro", 10),
    ("października", 10),
    ("sep", 9),
    ("sept", 9),
    ("september", 9),
    ("septembre", 9),
    ("septiembre", 9),
    ("setembro", 9),
    ("settembre", 9),
    ("sierpnia", 8),
    ("stycznia", 1),
    ("września", 9),
    ("ιαν", 1),
];
const FOLD_MONTHS: &[(&str, u32)] = &[
    ("abr", 4),
    ("abril", 4),
    ("ago", 8),
    ("agosto", 8),
    ("agust", 8),
    ("aout", 8),
    ("apr", 4),
    ("april", 4),
    ("aprila", 4),
    ("aprile", 4),
    ("aprilie", 4),
    ("aprilis", 4),
    ("aprill", 4),
    ("aug", 8),
    ("august", 8),
    ("augusta", 8),
    ("augusts", 8),
    ("augustus", 8),
    ("augusztus", 8),
    ("avgust", 8),
    ("avr", 4),
    ("avril", 4),
    ("awwissu", 8),
    ("balandis", 4),
    ("balandzio", 4),
    ("birzelio", 6),
    ("birzelis", 6),
    ("brezen", 3),
    ("brezna", 3),
    ("cerven", 6),
    ("cervence", 7),
    ("cervenec", 7),
    ("cervna", 6),
    ("czerwca", 6),
    ("dec", 12),
    ("december", 12),
    ("decembra", 12),
    ("decembre", 12),
    ("decembrie", 12),
    ("decembris", 12),
    ("desember", 12),
    ("detsember", 12),
    ("dez", 12),
    ("dezember", 12),
    ("dezembro", 12),
    ("dic", 12),
    ("dicembre", 12),
    ("dicembru", 12),
    ("diciembre", 12),
    ("duben", 4),
    ("dubna", 4),
    ("elokuu", 8),
    ("elokuuta", 8),
    ("ene", 1),
    ("enero", 1),
    ("feb", 2),
    ("febbraio", 2),
    ("febr", 2),
    ("febrero", 2),
    ("februar", 2),
    ("februara", 2),
    ("februari", 2),
    ("februarie", 2),
    ("februaris", 2),
    ("februarja", 2),
    ("february", 2),
    ("fev", 2),
    ("fevereiro", 2),
    ("fevr", 2),
    ("fevrier", 2),
    ("frar", 2),
    ("geguze", 5),
    ("geguzes", 5),
    ("gen", 1),
    ("gennaio", 1),
    ("giugno", 6),
    ("grudnia", 12),
    ("gruodis", 12),
    ("gruodzio", 12),
    ("gunju", 6),
    ("heinakuu", 7),
    ("heinakuuta", 7),
    ("helmikuu", 2),
    ("helmikuuta", 2),
    ("huhtikuu", 4),
    ("huhtikuuta", 4),
    ("ianuarie", 1),
    ("iulie", 7),
    ("iunie", 6),
    ("jaanuar", 1),
    ("jan", 1),
    ("janeiro", 1),
    ("jannar", 1),
    ("januar", 1),
    ("januara", 1),
    ("januari", 1),
    ("januarja", 1),
    ("january", 1),
    ("janv", 1),
    ("janvara", 1),
    ("janvaris", 1),
    ("janvier", 1),
    ("joulukuu", 12),
    ("joulukuuta", 12),
    ("juil", 7),
    ("juillet", 7),
    ("juin", 6),
    ("jul", 7),
    ("jula", 7),
    ("julho", 7),
    ("juli", 7),
    ("julij", 7),
    ("julija", 7),
    ("julijs", 7),
    ("julio", 7),
    ("julius", 7),
    ("july", 7),
    ("jun", 6),
    ("juna", 6),
    ("june", 6),
    ("junho", 6),
    ("juni", 6),
    ("junij", 6),
    ("junija", 6),
    ("junijs", 6),
    ("junio", 6),
    ("junius", 6),
    ("juuli", 7),
    ("juuni", 6),
    ("kesakuu", 6),
    ("kesakuuta", 6),
    ("kolovoz", 8),
    ("kolovoza", 8),
    ("kovas", 3),
    ("kovo", 3),
    ("kveten", 5),
    ("kvetna", 5),
    ("kwietnia", 4),
    ("lapkricio", 11),
    ("lapkritis", 11),
    ("leden", 1),
    ("ledna", 1),
    ("liepa", 7),
    ("liepos", 7),
    ("lipanj", 6),
    ("lipca", 7),
    ("lipnja", 6),
    ("listopad", 11),
    ("listopada", 11),
    ("listopadu", 11),
    ("lokakuu", 10),
    ("lokakuuta", 10),
    ("luglio", 7),
    ("lulju", 7),
    ("lutego", 2),
    ("luty", 2),
    ("maaliskuu", 3),
    ("maaliskuuta", 3),
    ("maart", 3),
    ("maerz", 3),
    ("maggio", 5),
    ("mai", 5),
    ("maija", 5),
    ("maijs", 5),
    ("maio", 5),
    ("maj", 5),
    ("maja", 5),
    ("majus", 5),
    ("mar", 3),
    ("marca", 3),
    ("march", 3),
    ("marcius", 3),
    ("marco", 3),
    ("marec", 3),
    ("marraskuu", 11),
    ("marraskuuta", 11),
    ("mars", 3),
    ("marta", 3),
    ("martie", 3),
    ("marts", 3),
    ("marz", 3),
    ("marzo", 3),
    ("marzu", 3),
    ("may", 5),
    ("mayo", 5),
    ("mei", 5),
    ("mejju", 5),
    ("mrt", 3),
    ("noiembrie", 11),
    ("nov", 11),
    ("november", 11),
    ("novembra", 11),
    ("novembre", 11),
    ("novembris", 11),
    ("novembro", 11),
    ("novembru", 11),
    ("noviembre", 11),
    ("oct", 10),
    ("october", 10),
    ("octobre", 10),
    ("octombrie", 10),
    ("octubre", 10),
    ("ogos", 8),
    ("okt", 10),
    ("oktober", 10),
    ("oktobra", 10),
    ("oktobris", 10),
    ("oktoober", 10),
    ("ott", 10),
    ("ottobre", 10),
    ("ottubru", 10),
    ("outubro", 10),
    ("ozujak", 3),
    ("ozujka", 3),
    ("pazdziernika", 10),
    ("prosinac", 12),
    ("prosinca", 12),
    ("prosince", 12),
    ("prosinec", 12),
    ("rijen", 10),
    ("rijna", 10),
    ("rugpjucio", 8),
    ("rugpjutis", 8),
    ("rugsejis", 9),
    ("rugsejo", 9),
    ("rujan", 9),
    ("rujna", 9),
    ("sausio", 1),
    ("sausis", 1),
    ("sep", 9),
    ("sept", 9),
    ("september", 9),
    ("septembra", 9),
    ("septembre", 9),
    ("septembrie", 9),
    ("septembris", 9),
    ("septiembre", 9),
    ("set", 9),
    ("setembro", 9),
    ("settembre", 9),
    ("settembru", 9),
    ("sierpnia", 8),
    ("sijecanj", 1),
    ("sijecnja", 1),
    ("spalio", 10),
    ("spalis", 10),
    ("srpanj", 7),
    ("srpen", 8),
    ("srpna", 8),
    ("srpnja", 7),
    ("studeni", 11),
    ("studenoga", 11),
    ("stycznia", 1),
    ("svibanj", 5),
    ("svibnja", 5),
    ("syyskuu", 9),
    ("syyskuuta", 9),
    ("szeptember", 9),
    ("tammikuu", 1),
    ("tammikuuta", 1),
    ("toukokuu", 5),
    ("toukokuuta", 5),
    ("travanj", 4),
    ("travnja", 4),
    ("unor", 2),
    ("unora", 2),
    ("vasario", 2),
    ("vasaris", 2),
    ("veebruar", 2),
    ("veljaca", 2),
    ("veljace", 2),
    ("wrzesnia", 9),
    ("zari", 9),
    ("απρ", 4),
    ("απριλιοσ", 4),
    ("απριλιου", 4),
    ("αυγ", 8),
    ("αυγουστοσ", 8),
    ("αυγουστου", 8),
    ("δεκ", 12),
    ("δεκεμβριοσ", 12),
    ("δεκεμβριου", 12),
    ("ιαν", 1),
    ("ιανουαριοσ", 1),
    ("ιανουαριου", 1),
    ("ιουλ", 7),
    ("ιουλιοσ", 7),
    ("ιουλιου", 7),
    ("ιουν", 6),
    ("ιουνιοσ", 6),
    ("ιουνιου", 6),
    ("μαιοσ", 5),
    ("μαιου", 5),
    ("μαρ", 3),
    ("μαρτιοσ", 3),
    ("μαρτιου", 3),
    ("νοε", 11),
    ("νοεμβριοσ", 11),
    ("νοεμβριου", 11),
    ("οκτ", 10),
    ("οκτωβριοσ", 10),
    ("οκτωβριου", 10),
    ("σεπ", 9),
    ("σεπτεμβριοσ", 9),
    ("σεπτεμβριου", 9),
    ("φεβ", 2),
    ("φεβρουαριοσ", 2),
    ("φεβρουαριου", 2),
];

use super::regex::Captures;
use super::{
    rows::Row,
    text::{fcmp, has_digit, number, suffix_chars, unit},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Date {
    year: u32,
    month: u32,
    day: u32,
}

impl Date {
    fn new(year: u32, month: u32, day: u32) -> Option<Self> {
        if !(1..=9999).contains(&year) || !(1..=12).contains(&month) {
            return None;
        }
        let date = Self { year, month, day };
        (day > 0 && day <= date.month_length(month)).then_some(date)
    }

    fn month_length(self, month: u32) -> u32 {
        match month {
            2 if self.year % 4 == 0 && (self.year % 100 != 0 || self.year % 400 == 0) => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        }
    }

    fn ordinal(self) -> u32 {
        let prior = self.year - 1;
        365 * prior + prior / 4 - prior / 100
            + prior / 400
            + (1..self.month)
                .map(|month| self.month_length(month))
                .sum::<u32>()
            + self.day
    }

    fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    fn in_range(self) -> bool {
        (1990..=2049).contains(&self.year)
    }
}

fn month_of(months: &[(&str, u32)], word: &str) -> Option<u32> {
    months
        .binary_search_by_key(&word, |&(name, _)| name)
        .ok()
        .map(|index| months[index].1)
}

pub(super) fn base_month(word: &str) -> Option<u32> {
    month_of(BASE_MONTHS, word)
}

fn group(captures: &Captures<'_>, index: usize) -> Option<u32> {
    number(captures.get(index)?.as_str())
}

fn year(captures: &Captures<'_>, index: usize) -> Option<u32> {
    let year = captures.get(index)?.as_str();
    Some(number(year)? + if year.chars().count() == 2 { 2000 } else { 0 })
}

fn numeric_date(m: &Captures<'_>) -> Option<Date> {
    if let Some(year) = group(m, 1) {
        Date::new(year, group(m, 2)?, group(m, 3)?)
    } else {
        let (a, b, y) = (group(m, 4)?, group(m, 5)?, year(m, 6)?);
        Date::new(y, b, a).or_else(|| Date::new(y, a, b))
    }
}

fn word_date(m: &Captures<'_>, order: [usize; 3], months: &[(&str, u32)]) -> Option<Date> {
    let [day, month, y] = order;
    let month = month_of(months, &m.get(month)?.as_str().to_lowercase())?;
    Date::new(year(m, y)?, month, group(m, day)?)
}

pub(super) fn base_dates(text: &str) -> Vec<(usize, Date)> {
    if !text.chars().any(crate::features::is_decimal) {
        return Vec::new();
    }
    let numeric = BASE_DATE_NUMERIC
        .captures(text)
        .filter_map(|m| Some((m.get(0)?.start(), numeric_date(&m)?)));
    let words = BASE_DATE_WORD.captures(text).filter_map(|m| {
        let order = if m.get(1).is_some() {
            [1, 2, 3]
        } else {
            [5, 4, 6]
        };
        Some((m.get(0)?.start(), word_date(&m, order, BASE_MONTHS)?))
    });
    let mut found: Vec<_> = numeric
        .chain(words)
        .filter(|(_, value)| value.in_range())
        .collect();
    found.sort_by_key(|&(position, _)| position);
    found
}

pub(super) fn without_dates(text: &str) -> String {
    BASE_DATE_ANY.replace_all(text, " ")
}

fn dates_folded(text: &str) -> Vec<(usize, Date)> {
    if !text.chars().any(crate::features::is_decimal) {
        return Vec::new();
    }
    let stamps: Vec<_> = BROWSER_STAMP
        .captures(text)
        .map(|m| {
            let date = group(&m, 3)
                .zip(group(&m, 1))
                .zip(group(&m, 2))
                .and_then(|((y, month), day)| Date::new(2000 + y, month, day));
            (m.get(0).unwrap().start(), date)
        })
        .collect();
    let mut found: Vec<_> = base_dates(text)
        .into_iter()
        .filter_map(|(position, value)| {
            let override_date = stamps.iter().find(|&&(start, _)| start == position);
            override_date
                .map_or(Some(value), |&(_, date)| date)
                .map(|date| (position, date))
        })
        .collect();
    for (pattern, order) in [
        (&DAY_FIRST_WORD, [1, 2, 3]),
        (&MONTH_FIRST_WORD, [2, 1, 3]),
        (&YEAR_FIRST_WORD, [3, 2, 1]),
    ] {
        for m in pattern.captures(text) {
            let start = m.get(0).unwrap().start();
            if let Some(value) = word_date(&m, order, FOLD_MONTHS).filter(|date| date.in_range()) {
                if found.iter().all(|&(pos, _)| {
                    text[pos.min(start)..pos.max(start)].chars().take(3).count() > 2
                }) {
                    found.push((start, value));
                }
            }
        }
    }
    found.sort_by_key(|&(position, _)| position);
    found
}

pub(super) fn receipt_date(lines: &[Row], height: f64) -> Option<String> {
    let mut best = None;
    for line in lines {
        let found = base_dates(&line.text);
        let Some(&(position, value)) = found.first() else {
            continue;
        };
        let mut context = vec![&line.text[..position]];
        context.extend(
            lines
                .iter()
                .filter(|other| {
                    other.id != line.id && other.same_row(line) && other.x1 <= line.x0 + line.height
                })
                .map(|other| other.text.as_str()),
        );
        let label = context.join(" ");
        let above = lines.iter().rev().find(|other| is_above(line, other));
        let heading = above.map_or_else(|| label.clone(), |row| format!("{label} {}", row.text));
        let score = 3.0 * unit(BASE_DATE_LABEL.is_match(&heading))
            - 4.0 * unit(BASE_DATE_AVOID.is_match(&label))
            - 2.0 * unit(found.len() > 1)
            - line.cy / height;
        if best.is_none_or(|(prior, _)| score > prior) {
            best = Some((score, value));
        }
    }
    best.map(|(_, value)| value.iso())
}

fn is_above(line: &Row, other: &Row) -> bool {
    other.y1 <= line.y0 + 2.0
        && line.y0 - other.y1 < 1.5 * line.height
        && other.x0 < line.x1
        && other.x1 > line.x0
}

pub(super) fn document_date(lines: &[Row], height: f64) -> Option<String> {
    let items: Vec<_> = lines
        .iter()
        .filter_map(|line| {
            let found = dates_folded(&line.folded);
            (!found.is_empty()).then_some((line, found))
        })
        .collect();
    let mut dates: Vec<_> = items
        .iter()
        .flat_map(|(_, dates)| dates.iter().map(|&(_, date)| date))
        .collect();
    dates.sort_unstable();
    let middle = *dates.get(dates.len() / 2)?;
    let mut best = None;
    for (line, found) in items {
        let left = lines.iter().rev().find(|other| {
            other.id != line.id
                && other.same_row(line)
                && other.x1 <= line.x0 + line.height
                && line.x0 - other.x1 < 12.0 * line.height
        });
        let above = lines
            .iter()
            .rev()
            .filter(|other| is_above(line, other))
            .max_by(|a, b| fcmp(a.y1, b.y1))
            .map_or("", |row| row.folded.as_str());
        for (index, &(position, value)) in found.iter().enumerate() {
            let before = suffix_chars(&line.folded[..position], 40);
            let label = if index == 0 {
                left.map_or_else(
                    || before.to_owned(),
                    |row| format!("{} {before}", row.folded),
                )
            } else {
                before.to_owned()
            };
            let mut score = if ISSUE_LABEL.is_match(&label) {
                4.0
            } else if index == 0 && ISSUE_LABEL.is_match(above) {
                3.0
            } else if DATE_WORDS.is_match(&label) || (index == 0 && DATE_WORDS.is_match(above)) {
                2.0
            } else {
                0.0
            };
            if PLACE_DATE.is_match(before) && index == 0 && !has_digit(before) {
                score += 1.5;
            }
            if AVOID_LABEL.is_match(suffix_chars(&label, 30))
                || (index == 0 && AVOID_LABEL.is_match(above) && !ISSUE_LABEL.is_match(above))
            {
                score -= 3.5;
            }
            if found.len() > 1 {
                score -= 1.5;
            }
            if middle.ordinal().abs_diff(value.ordinal()) > 400 {
                score -= 3.0;
            }
            score -= 1.5 * line.cy / height;
            if best.is_none_or(|(prior, _)| score > prior) {
                best = Some((score, value));
            }
        }
    }
    best.map(|(_, date)| date.iso())
}
