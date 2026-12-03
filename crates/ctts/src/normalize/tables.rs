// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

//! Word tables: units, abbreviations, acronyms, months and currencies.

use crate::Language;

/// (symbol, English singular, English plural, German singular, German plural,
/// feminine in German).
type UnitRow = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    bool,
);

const UNITS: &[UnitRow] = &[
    (
        "mm",
        "millimeter",
        "millimeters",
        "Millimeter",
        "Millimeter",
        false,
    ),
    (
        "cm",
        "centimeter",
        "centimeters",
        "Zentimeter",
        "Zentimeter",
        false,
    ),
    (
        "dm",
        "decimeter",
        "decimeters",
        "Dezimeter",
        "Dezimeter",
        false,
    ),
    ("m", "meter", "meters", "Meter", "Meter", false),
    (
        "km",
        "kilometer",
        "kilometers",
        "Kilometer",
        "Kilometer",
        false,
    ),
    (
        "µm",
        "micrometer",
        "micrometers",
        "Mikrometer",
        "Mikrometer",
        false,
    ),
    (
        "μm",
        "micrometer",
        "micrometers",
        "Mikrometer",
        "Mikrometer",
        false,
    ),
    (
        "nm",
        "nanometer",
        "nanometers",
        "Nanometer",
        "Nanometer",
        false,
    ),
    ("ft", "foot", "feet", "Fuß", "Fuß", false),
    ("mi", "mile", "miles", "Meile", "Meilen", true),
    (
        "mm²",
        "square millimeter",
        "square millimeters",
        "Quadratmillimeter",
        "Quadratmillimeter",
        false,
    ),
    (
        "cm²",
        "square centimeter",
        "square centimeters",
        "Quadratzentimeter",
        "Quadratzentimeter",
        false,
    ),
    (
        "m²",
        "square meter",
        "square meters",
        "Quadratmeter",
        "Quadratmeter",
        false,
    ),
    (
        "km²",
        "square kilometer",
        "square kilometers",
        "Quadratkilometer",
        "Quadratkilometer",
        false,
    ),
    (
        "cm2",
        "square centimeter",
        "square centimeters",
        "Quadratzentimeter",
        "Quadratzentimeter",
        false,
    ),
    (
        "m2",
        "square meter",
        "square meters",
        "Quadratmeter",
        "Quadratmeter",
        false,
    ),
    (
        "km2",
        "square kilometer",
        "square kilometers",
        "Quadratkilometer",
        "Quadratkilometer",
        false,
    ),
    (
        "cm³",
        "cubic centimeter",
        "cubic centimeters",
        "Kubikzentimeter",
        "Kubikzentimeter",
        false,
    ),
    (
        "m³",
        "cubic meter",
        "cubic meters",
        "Kubikmeter",
        "Kubikmeter",
        false,
    ),
    (
        "cm3",
        "cubic centimeter",
        "cubic centimeters",
        "Kubikzentimeter",
        "Kubikzentimeter",
        false,
    ),
    (
        "m3",
        "cubic meter",
        "cubic meters",
        "Kubikmeter",
        "Kubikmeter",
        false,
    ),
    ("ha", "hectare", "hectares", "Hektar", "Hektar", false),
    (
        "mg",
        "milligram",
        "milligrams",
        "Milligramm",
        "Milligramm",
        false,
    ),
    ("g", "gram", "grams", "Gramm", "Gramm", false),
    (
        "kg",
        "kilogram",
        "kilograms",
        "Kilogramm",
        "Kilogramm",
        false,
    ),
    ("t", "metric ton", "metric tons", "Tonne", "Tonnen", true),
    ("lb", "pound", "pounds", "Pfund", "Pfund", false),
    ("lbs", "pound", "pounds", "Pfund", "Pfund", false),
    ("oz", "ounce", "ounces", "Unze", "Unzen", true),
    (
        "ml",
        "milliliter",
        "milliliters",
        "Milliliter",
        "Milliliter",
        false,
    ),
    (
        "cl",
        "centiliter",
        "centiliters",
        "Zentiliter",
        "Zentiliter",
        false,
    ),
    (
        "dl",
        "deciliter",
        "deciliters",
        "Deziliter",
        "Deziliter",
        false,
    ),
    ("l", "liter", "liters", "Liter", "Liter", false),
    ("L", "liter", "liters", "Liter", "Liter", false),
    (
        "µs",
        "microsecond",
        "microseconds",
        "Mikrosekunde",
        "Mikrosekunden",
        true,
    ),
    (
        "μs",
        "microsecond",
        "microseconds",
        "Mikrosekunde",
        "Mikrosekunden",
        true,
    ),
    (
        "ms",
        "millisecond",
        "milliseconds",
        "Millisekunde",
        "Millisekunden",
        true,
    ),
    ("s", "second", "seconds", "Sekunde", "Sekunden", true),
    ("sec", "second", "seconds", "Sekunde", "Sekunden", true),
    ("Sek", "second", "seconds", "Sekunde", "Sekunden", true),
    ("min", "minute", "minutes", "Minute", "Minuten", true),
    ("Min", "minute", "minutes", "Minute", "Minuten", true),
    ("h", "hour", "hours", "Stunde", "Stunden", true),
    ("Std", "hour", "hours", "Stunde", "Stunden", true),
    (
        "°C",
        "degree Celsius",
        "degrees Celsius",
        "Grad Celsius",
        "Grad Celsius",
        false,
    ),
    (
        "°F",
        "degree Fahrenheit",
        "degrees Fahrenheit",
        "Grad Fahrenheit",
        "Grad Fahrenheit",
        false,
    ),
    (
        "℃",
        "degree Celsius",
        "degrees Celsius",
        "Grad Celsius",
        "Grad Celsius",
        false,
    ),
    (
        "℉",
        "degree Fahrenheit",
        "degrees Fahrenheit",
        "Grad Fahrenheit",
        "Grad Fahrenheit",
        false,
    ),
    ("°", "degree", "degrees", "Grad", "Grad", false),
    (
        "mph",
        "mile per hour",
        "miles per hour",
        "Meile pro Stunde",
        "Meilen pro Stunde",
        true,
    ),
    (
        "kph",
        "kilometer per hour",
        "kilometers per hour",
        "Kilometer pro Stunde",
        "Kilometer pro Stunde",
        false,
    ),
    ("KB", "kilobyte", "kilobytes", "Kilobyte", "Kilobyte", false),
    ("kB", "kilobyte", "kilobytes", "Kilobyte", "Kilobyte", false),
    ("MB", "megabyte", "megabytes", "Megabyte", "Megabyte", false),
    ("GB", "gigabyte", "gigabytes", "Gigabyte", "Gigabyte", false),
    ("TB", "terabyte", "terabytes", "Terabyte", "Terabyte", false),
    ("PB", "petabyte", "petabytes", "Petabyte", "Petabyte", false),
    (
        "KiB",
        "kibibyte",
        "kibibytes",
        "Kibibyte",
        "Kibibyte",
        false,
    ),
    (
        "MiB",
        "mebibyte",
        "mebibytes",
        "Mebibyte",
        "Mebibyte",
        false,
    ),
    (
        "GiB",
        "gibibyte",
        "gibibytes",
        "Gibibyte",
        "Gibibyte",
        false,
    ),
    (
        "TiB",
        "tebibyte",
        "tebibytes",
        "Tebibyte",
        "Tebibyte",
        false,
    ),
    ("kbit", "kilobit", "kilobits", "Kilobit", "Kilobit", false),
    ("Kbit", "kilobit", "kilobits", "Kilobit", "Kilobit", false),
    ("Mbit", "megabit", "megabits", "Megabit", "Megabit", false),
    ("Gbit", "gigabit", "gigabits", "Gigabit", "Gigabit", false),
    (
        "kbps",
        "kilobit per second",
        "kilobits per second",
        "Kilobit pro Sekunde",
        "Kilobit pro Sekunde",
        false,
    ),
    (
        "Mbps",
        "megabit per second",
        "megabits per second",
        "Megabit pro Sekunde",
        "Megabit pro Sekunde",
        false,
    ),
    (
        "Gbps",
        "gigabit per second",
        "gigabits per second",
        "Gigabit pro Sekunde",
        "Gigabit pro Sekunde",
        false,
    ),
    ("Hz", "hertz", "hertz", "Hertz", "Hertz", false),
    (
        "kHz",
        "kilohertz",
        "kilohertz",
        "Kilohertz",
        "Kilohertz",
        false,
    ),
    (
        "MHz",
        "megahertz",
        "megahertz",
        "Megahertz",
        "Megahertz",
        false,
    ),
    (
        "GHz",
        "gigahertz",
        "gigahertz",
        "Gigahertz",
        "Gigahertz",
        false,
    ),
    (
        "THz",
        "terahertz",
        "terahertz",
        "Terahertz",
        "Terahertz",
        false,
    ),
    (
        "mW",
        "milliwatt",
        "milliwatts",
        "Milliwatt",
        "Milliwatt",
        false,
    ),
    ("W", "watt", "watts", "Watt", "Watt", false),
    ("kW", "kilowatt", "kilowatts", "Kilowatt", "Kilowatt", false),
    ("MW", "megawatt", "megawatts", "Megawatt", "Megawatt", false),
    ("GW", "gigawatt", "gigawatts", "Gigawatt", "Gigawatt", false),
    (
        "mV",
        "millivolt",
        "millivolts",
        "Millivolt",
        "Millivolt",
        false,
    ),
    ("V", "volt", "volts", "Volt", "Volt", false),
    ("kV", "kilovolt", "kilovolts", "Kilovolt", "Kilovolt", false),
    (
        "mA",
        "milliampere",
        "milliamperes",
        "Milliampere",
        "Milliampere",
        false,
    ),
    ("A", "ampere", "amperes", "Ampere", "Ampere", false),
    (
        "mAh",
        "milliampere hour",
        "milliampere hours",
        "Milliamperestunde",
        "Milliamperestunden",
        true,
    ),
    (
        "Wh",
        "watt hour",
        "watt hours",
        "Wattstunde",
        "Wattstunden",
        true,
    ),
    (
        "kWh",
        "kilowatt hour",
        "kilowatt hours",
        "Kilowattstunde",
        "Kilowattstunden",
        true,
    ),
    (
        "MWh",
        "megawatt hour",
        "megawatt hours",
        "Megawattstunde",
        "Megawattstunden",
        true,
    ),
    ("Ω", "ohm", "ohms", "Ohm", "Ohm", false),
    ("kΩ", "kilohm", "kilohms", "Kiloohm", "Kiloohm", false),
    ("MΩ", "megohm", "megohms", "Megaohm", "Megaohm", false),
    ("J", "joule", "joules", "Joule", "Joule", false),
    (
        "kJ",
        "kilojoule",
        "kilojoules",
        "Kilojoule",
        "Kilojoule",
        false,
    ),
    ("cal", "calorie", "calories", "Kalorie", "Kalorien", true),
    (
        "kcal",
        "kilocalorie",
        "kilocalories",
        "Kilokalorie",
        "Kilokalorien",
        true,
    ),
    ("Pa", "pascal", "pascals", "Pascal", "Pascal", false),
    (
        "hPa",
        "hectopascal",
        "hectopascals",
        "Hektopascal",
        "Hektopascal",
        false,
    ),
    (
        "kPa",
        "kilopascal",
        "kilopascals",
        "Kilopascal",
        "Kilopascal",
        false,
    ),
    ("bar", "bar", "bars", "Bar", "Bar", false),
    (
        "mbar",
        "millibar",
        "millibars",
        "Millibar",
        "Millibar",
        false,
    ),
    ("dB", "decibel", "decibels", "Dezibel", "Dezibel", false),
    (
        "rpm",
        "revolution per minute",
        "revolutions per minute",
        "Umdrehung pro Minute",
        "Umdrehungen pro Minute",
        true,
    ),
    ("px", "pixel", "pixels", "Pixel", "Pixel", false),
    (
        "dpi",
        "dot per inch",
        "dots per inch",
        "Punkt pro Zoll",
        "Punkte pro Zoll",
        false,
    ),
    (
        "fps",
        "frame per second",
        "frames per second",
        "Bild pro Sekunde",
        "Bilder pro Sekunde",
        false,
    ),
    ("¢", "cent", "cents", "Cent", "Cent", false),
];

/// Symbols of units whose written form ends in an abbreviation dot.
pub fn unit_takes_dot(sym: &str) -> bool {
    matches!(sym, "Std" | "Sek" | "Min")
}

fn unit_row(sym: &str) -> Option<&'static UnitRow> {
    UNITS.iter().find(|r| r.0 == sym)
}

/// The spoken form of the unit written `sym` (`km`, `km/h`, `°C`): singular
/// or plural, and whether it is feminine in German.
pub fn unit_phrase(sym: &str, lang: Language, singular: bool) -> Option<(String, bool)> {
    let pick = |r: &UnitRow| -> String {
        match (lang, singular) {
            (Language::En, true) => r.1,
            (Language::En, false) => r.2,
            (Language::De, true) => r.3,
            (Language::De, false) => r.4,
        }
        .to_string()
    };
    if let Some(r) = unit_row(sym) {
        return Some((pick(r), r.5));
    }
    let (a, b) = sym.split_once('/')?;
    let (ra, rb) = (unit_row(a)?, unit_row(b)?);
    let per = if lang == Language::En { "per" } else { "pro" };
    let denom = match lang {
        Language::En => rb.1,
        Language::De => rb.3,
    };
    Some((format!("{} {per} {denom}", pick(ra)), ra.5))
}

pub fn is_unit(sym: &str) -> bool {
    unit_phrase(sym, Language::En, true).is_some()
}

// ---------------------------------------------------------------- currencies

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cur {
    Usd,
    Eur,
    Gbp,
    Chf,
    Jpy,
}

impl Cur {
    pub fn major(self, lang: Language, singular: bool) -> &'static str {
        match (lang, self, singular) {
            (Language::En, Cur::Usd, true) => "dollar",
            (Language::En, Cur::Usd, false) => "dollars",
            (Language::En, Cur::Eur, true) => "euro",
            (Language::En, Cur::Eur, false) => "euros",
            (Language::En, Cur::Gbp, true) => "pound",
            (Language::En, Cur::Gbp, false) => "pounds",
            (Language::En, Cur::Chf, true) => "Swiss franc",
            (Language::En, Cur::Chf, false) => "Swiss francs",
            (Language::En, Cur::Jpy, _) => "yen",
            (Language::De, Cur::Usd, _) => "Dollar",
            (Language::De, Cur::Eur, _) => "Euro",
            (Language::De, Cur::Gbp, _) => "Pfund",
            (Language::De, Cur::Chf, _) => "Franken",
            (Language::De, Cur::Jpy, _) => "Yen",
        }
    }

    pub fn minor(self, lang: Language, singular: bool) -> Option<&'static str> {
        Some(match (lang, self, singular) {
            (_, Cur::Jpy, _) => return None,
            (Language::En, Cur::Gbp, true) => "penny",
            (Language::En, Cur::Gbp, false) => "pence",
            (Language::En, Cur::Chf, _) => "rappen",
            (Language::En, _, true) => "cent",
            (Language::En, _, false) => "cents",
            (Language::De, Cur::Gbp, true) => "Penny",
            (Language::De, Cur::Gbp, false) => "Pence",
            (Language::De, Cur::Chf, _) => "Rappen",
            (Language::De, _, _) => "Cent",
        })
    }
}

/// A currency symbol or ISO code.
pub fn currency_symbol(s: &str) -> Option<Cur> {
    Some(match s {
        "$" | "USD" => Cur::Usd,
        "€" | "EUR" => Cur::Eur,
        "£" | "GBP" => Cur::Gbp,
        "CHF" | "SFr" | "sFr" => Cur::Chf,
        "¥" | "JPY" => Cur::Jpy,
        _ => return None,
    })
}

/// A currency written as a word after an amount.
pub fn currency_word(s: &str) -> Option<Cur> {
    Some(match s {
        "Euro" | "euro" | "Euros" | "euros" => Cur::Eur,
        "Dollar" | "dollar" | "Dollars" | "dollars" => Cur::Usd,
        "Franken" | "francs" | "Francs" => Cur::Chf,
        "Pfund" | "pounds" | "Pounds" => Cur::Gbp,
        _ => return None,
    })
}

/// Order of magnitude after a number: `5K`, `2.5M`, `3 Mio.`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scale {
    Thousand,
    Million,
    Billion,
    Trillion,
}

impl Scale {
    pub fn name(self, lang: Language, singular: bool) -> &'static str {
        match (lang, self, singular) {
            (Language::En, Scale::Thousand, _) => "thousand",
            (Language::En, Scale::Million, _) => "million",
            (Language::En, Scale::Billion, _) => "billion",
            (Language::En, Scale::Trillion, _) => "trillion",
            (Language::De, Scale::Thousand, _) => "Tausend",
            (Language::De, Scale::Million, true) => "Million",
            (Language::De, Scale::Million, false) => "Millionen",
            (Language::De, Scale::Billion, true) => "Milliarde",
            (Language::De, Scale::Billion, false) => "Milliarden",
            (Language::De, Scale::Trillion, true) => "Billion",
            (Language::De, Scale::Trillion, false) => "Billionen",
        }
    }
}

/// A scale letter glued to a number (`5K`, `2.5M`, `$3bn`).
pub fn scale_attached(s: &str) -> Option<Scale> {
    Some(match s {
        "k" | "K" => Scale::Thousand,
        "M" | "mn" | "Mn" => Scale::Million,
        "B" | "bn" | "Bn" => Scale::Billion,
        "T" | "tn" | "Tn" => Scale::Trillion,
        _ => return None,
    })
}

/// A scale written as a separate word after an amount.
pub fn scale_word(s: &str, lang: Language) -> Option<Scale> {
    let lower = s.to_lowercase();
    match (lang, lower.as_str()) {
        (Language::En, "thousand") => Some(Scale::Thousand),
        (Language::En, "million") => Some(Scale::Million),
        (Language::En, "billion") => Some(Scale::Billion),
        (Language::En, "trillion") => Some(Scale::Trillion),
        (Language::De, "tausend") | (Language::De, "tsd") => Some(Scale::Thousand),
        (Language::De, "million") | (Language::De, "millionen") | (Language::De, "mio") => {
            Some(Scale::Million)
        }
        (Language::De, "milliarde") | (Language::De, "milliarden") | (Language::De, "mrd") => {
            Some(Scale::Billion)
        }
        (Language::De, "billion") | (Language::De, "billionen") => Some(Scale::Trillion),
        (_, "bn") => Some(Scale::Billion),
        (_, "mn") => Some(Scale::Million),
        _ => None,
    }
}

// -------------------------------------------------------------------- months

const MONTHS_EN: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const MONTHS_DE: [&str; 12] = [
    "Januar",
    "Februar",
    "März",
    "April",
    "Mai",
    "Juni",
    "Juli",
    "August",
    "September",
    "Oktober",
    "November",
    "Dezember",
];

pub fn month_name(lang: Language, month: u32) -> &'static str {
    let i = (month.clamp(1, 12) - 1) as usize;
    match lang {
        Language::En => MONTHS_EN[i],
        Language::De => MONTHS_DE[i],
    }
}

/// English month, full or abbreviated, capitalised: 1..=12.
pub fn month_en(s: &str, allow_abbr: bool) -> Option<u32> {
    if let Some(p) = MONTHS_EN.iter().position(|m| *m == s) {
        return Some(p as u32 + 1);
    }
    if !allow_abbr {
        return None;
    }
    Some(match s {
        "Jan" => 1,
        "Feb" => 2,
        "Mar" => 3,
        "Apr" => 4,
        "Jun" => 6,
        "Jul" => 7,
        "Aug" => 8,
        "Sep" | "Sept" => 9,
        "Oct" => 10,
        "Nov" => 11,
        "Dec" => 12,
        _ => return None,
    })
}

/// German month, full name: 1..=12.
pub fn month_de(s: &str) -> Option<u32> {
    MONTHS_DE.iter().position(|m| *m == s).map(|p| p as u32 + 1)
}

/// German month abbreviation without its dot: 1..=12.
pub fn month_de_abbr(s: &str) -> Option<u32> {
    Some(match s {
        "Jan" => 1,
        "Feb" => 2,
        "Mär" | "Mrz" => 3,
        "Apr" => 4,
        "Jun" => 6,
        "Jul" => 7,
        "Aug" => 8,
        "Sep" | "Sept" => 9,
        "Okt" => 10,
        "Nov" => 11,
        "Dez" => 12,
        _ => return None,
    })
}

// -------------------------------------------------------------- abbreviations

/// English abbreviations, keyed by the lower-cased written form with its dots.
pub const EN_ABBR: &[(&str, &str)] = &[
    ("mr.", "Mister"),
    ("mrs.", "Missus"),
    ("ms.", "Miz"),
    ("dr.", "Doctor"),
    ("prof.", "Professor"),
    ("vs.", "versus"),
    ("etc.", "et cetera"),
    ("e.g.", "for example"),
    ("i.e.", "that is"),
    ("cf.", "compare"),
    ("viz.", "namely"),
    ("approx.", "approximately"),
    ("inc.", "Incorporated"),
    ("ltd.", "Limited"),
    ("jr.", "Junior"),
    ("sr.", "Senior"),
    ("co.", "Company"),
    ("corp.", "Corporation"),
    ("fig.", "figure"),
    ("ave.", "Avenue"),
    ("blvd.", "Boulevard"),
    ("rd.", "Road"),
    ("mt.", "Mount"),
    ("gen.", "General"),
    ("sgt.", "Sergeant"),
    ("capt.", "Captain"),
    ("lt.", "Lieutenant"),
    ("col.", "Colonel"),
    ("rev.", "Reverend"),
    ("hon.", "Honorable"),
    ("dept.", "department"),
    ("govt.", "government"),
    ("ext.", "extension"),
    ("a.m.", "A M"),
    ("p.m.", "P M"),
    ("mon.", "Monday"),
    ("tue.", "Tuesday"),
    ("tues.", "Tuesday"),
    ("wed.", "Wednesday"),
    ("thu.", "Thursday"),
    ("thur.", "Thursday"),
    ("thurs.", "Thursday"),
    ("fri.", "Friday"),
    ("sat.", "Saturday"),
    ("sun.", "Sunday"),
];

/// German abbreviations, keyed the same way (spaces removed).
pub const DE_ABBR: &[(&str, &str)] = &[
    ("z.b.", "zum Beispiel"),
    ("d.h.", "das heißt"),
    ("u.a.", "unter anderem"),
    ("z.t.", "zum Teil"),
    ("v.a.", "vor allem"),
    ("o.ä.", "oder ähnliches"),
    ("s.o.", "siehe oben"),
    ("s.u.", "siehe unten"),
    ("u.u.", "unter Umständen"),
    ("i.d.r.", "in der Regel"),
    ("m.e.", "meines Erachtens"),
    ("n.chr.", "nach Christus"),
    ("v.chr.", "vor Christus"),
    ("u.ä.", "und Ähnliches"),
    ("e.v.", "eingetragener Verein"),
    ("u.v.m.", "und vieles mehr"),
    ("i.a.", "im Auftrag"),
    ("z.h.", "zu Händen"),
    ("d.j.", "dieses Jahres"),
    ("usw.", "und so weiter"),
    ("etc.", "et cetera"),
    ("bzw.", "beziehungsweise"),
    ("ca.", "circa"),
    ("inkl.", "inklusive"),
    ("ggf.", "gegebenenfalls"),
    ("evtl.", "eventuell"),
    ("sog.", "sogenannte"),
    ("abb.", "Abbildung"),
    ("kap.", "Kapitel"),
    ("vgl.", "vergleiche"),
    ("bspw.", "beispielsweise"),
    ("bsp.", "Beispiel"),
    ("zzgl.", "zuzüglich"),
    ("exkl.", "exklusive"),
    ("max.", "maximal"),
    ("ggü.", "gegenüber"),
    ("fa.", "Firma"),
    ("ing.", "Ingenieur"),
    ("dipl.", "Diplom"),
    ("hrsg.", "Herausgeber"),
    ("aufl.", "Auflage"),
    ("bd.", "Band"),
    ("jh.", "Jahrhundert"),
    ("jhd.", "Jahrhundert"),
    ("geb.", "geboren"),
    ("gest.", "gestorben"),
    ("anm.", "Anmerkung"),
    ("tsd.", "Tausend"),
    ("pkt.", "Punkt"),
    ("dr.", "Doktor"),
    ("prof.", "Professor"),
    ("nr.", "Nummer"),
    ("str.", "Straße"),
    ("st.", "Sankt"),
    ("hr.", "Herr"),
    ("fr.", "Frau"),
    ("tel.", "Telefon"),
    ("mio.", "Millionen"),
    ("mrd.", "Milliarden"),
    ("std.", "Stunden"),
    ("abs.", "Absatz"),
    ("art.", "Artikel"),
    ("bzgl.", "bezüglich"),
    ("o.g.", "oben genannt"),
    ("i.v.m.", "in Verbindung mit"),
    ("u.s.w.", "und so weiter"),
];

pub fn abbreviation(key: &str, lang: Language) -> Option<&'static str> {
    let table = match lang {
        Language::En => EN_ABBR,
        Language::De => DE_ABBR,
    };
    table.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

// ------------------------------------------------------------------ acronyms

/// Acronyms that are spelled letter by letter.
const SPELL: &[&str] = &[
    "API", "USB", "CPU", "GPU", "PDF", "URL", "URI", "HTML", "CSS", "SQL", "JSON", "XML", "HTTP",
    "HTTPS", "SSD", "HDD", "LAN", "WAN", "VPN", "DNS", "TCP", "UDP", "IP", "OS", "PC", "TV", "DVD",
    "CD", "ID", "FAQ", "CEO", "CFO", "CTO", "COO", "USA", "UK", "EU", "UN", "US", "AI", "KI", "ML",
    "UI", "UX", "IT", "HR", "PR", "QA", "ROI", "KPI", "SEO", "AWS", "GCP", "IBM", "BBC", "CNN",
    "FBI", "CIA", "NSA", "GDP", "GPS", "HD", "UHD", "LED", "LCD", "OLED", "VR", "AR", "ETA", "FYI",
    "DIY", "NYC", "SAP", "AG", "EZB", "CDU", "CSU", "ARD", "KMU", "IHK", "ADAC", "SUV", "MIT",
    "LTE", "NFC", "RGB", "DNA", "RNA", "HIV", "UFO", "VIP", "ATM", "OCR", "CRM", "ERP",
];

/// Pronounceable acronyms and interjections that stay words.
const KEEP: &[&str] = &[
    "NASA", "UNESCO", "LASER", "RAM", "ROM", "GIF", "PIN", "ASAP", "NATO", "FIFA", "UEFA", "OPEC",
    "SCUBA", "RADAR", "SIM", "JPEG", "COVID", "AIDS", "ISO", "DAX", "WLAN", "TÜV", "HMM", "SHH",
    "PST", "BRR", "TSK", "MMM", "PFFT", "ZIP", "UNO", "OK",
];

/// Spelled acronyms that are also ordinary words in an all-capitals line.
const AMBIGUOUS: &[&str] = &["IT", "US", "ID", "OS"];

pub fn is_spelled(w: &str) -> bool {
    SPELL.contains(&w)
}

pub fn is_kept(w: &str) -> bool {
    KEEP.contains(&w)
}

pub fn is_ambiguous(w: &str) -> bool {
    AMBIGUOUS.contains(&w)
}

/// Top-level domains and file extensions that make `name.tld` a web or file
/// name.
pub const TLDS: &[&str] = &[
    "com", "org", "net", "io", "ch", "de", "edu", "gov", "uk", "eu", "info", "dev", "app", "ai",
    "co", "me", "tv", "us", "fr", "it", "nl", "at", "ru", "cn", "jp", "rs", "py", "js", "ts",
    "txt", "pdf", "png", "jpg", "json", "toml", "yaml", "md", "html", "css", "sh",
];
