// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

use super::normalize;
use crate::Language::{self, De, En};

fn en(s: &str) -> String {
    normalize(s, En)
}

fn de(s: &str) -> String {
    normalize(s, De)
}

const FORBIDDEN: &[char] = &[
    '%', '&', '@', '#', '+', '=', '/', '€', '$', '£', '*', '~', '<', '>',
];

fn assert_speakable(out: &str, input: &str, lang: Language) {
    assert!(
        !out.chars()
            .any(|c| c.is_ascii_digit() || FORBIDDEN.contains(&c)),
        "{lang}: {input:?} -> {out:?} still holds digits or symbols"
    );
}

#[test]
fn english_cardinals_and_decimals() {
    assert_eq!(en("I have 3 apples."), "I have three apples.");
    assert_eq!(en("0"), "zero");
    assert_eq!(en("105 items"), "one hundred five items");
    assert_eq!(
        en("1,234 and 1,234.5"),
        "one thousand two hundred thirty-four and one thousand two hundred thirty-four point five"
    );
    assert_eq!(en("3.14"), "three point one four");
    assert_eq!(en("-5 and +5"), "minus five and plus five");
    assert_eq!(en("1000000000000000"), "one quadrillion");
    assert_eq!(en("007"), "zero zero seven");
}

#[test]
fn german_cardinals_and_decimals() {
    assert_eq!(de("Ich habe 3 Äpfel."), "Ich habe drei Äpfel.");
    assert_eq!(
        de("21 und 100 und 1000"),
        "einundzwanzig und hundert und tausend"
    );
    assert_eq!(
        de("1.234 und 1.234,5"),
        "tausendzweihundertvierunddreißig und tausendzweihundertvierunddreißig Komma fünf"
    );
    assert_eq!(de("3,14"), "drei Komma eins vier");
    assert_eq!(
        de("1 Million und 2 Millionen"),
        "eine Million und zwei Millionen"
    );
    assert_eq!(de("-5"), "minus fünf");
    assert_eq!(
        de("Es ist 1 Uhr, Seite 1 und 2."),
        "Es ist ein Uhr, Seite eins und zwei."
    );
    assert_eq!(
        de("1 Haus, 1 Frau, 1 Stunde"),
        "ein Haus, eine Frau, eine Stunde"
    );
}

#[test]
fn years() {
    assert_eq!(
        en("In 1999 and in 2005 and since 2026."),
        "In nineteen ninety-nine and in two thousand five and since twenty twenty-six."
    );
    assert_eq!(en("2026 was busy."), "twenty twenty-six was busy.");
    assert_eq!(
        en("We sold 1500 units."),
        "We sold one thousand five hundred units."
    );
    assert_eq!(en("Q1 2026"), "Q one twenty twenty-six");
    assert_eq!(
        de("Im Jahr 1999 und seit 2005 bis 2026."),
        "Im Jahr neunzehnhundertneunundneunzig und seit zweitausendfünf bis zweitausendsechsundzwanzig."
    );
    assert_eq!(de("Das war 1905."), "Das war neunzehnhundertfünf.");
    assert_eq!(
        en("the 1990s and the 90s"),
        "the nineteen nineties and the nineties"
    );
    assert_eq!(
        de("die 90er und 1990er"),
        "die neunziger und neunzehnhundertneunziger"
    );
}

#[test]
fn english_ordinals() {
    assert_eq!(
        en("the 1st, 2nd, 3rd and 21st and 100th"),
        "the first, second, third and twenty-first and one hundredth"
    );
    assert_eq!(en("11th 12th 13th"), "eleventh twelfth thirteenth");
}

#[test]
fn german_ordinals() {
    assert_eq!(de("am 1. Mai"), "am ersten Mai");
    assert_eq!(de("Der 3. Mai ist schön."), "Der dritte Mai ist schön.");
    assert_eq!(
        de("am 3. Mai und zum 21. Mal"),
        "am dritten Mai und zum einundzwanzigsten Mal"
    );
    assert_eq!(de("Der 1. Platz"), "Der erste Platz");
    assert_eq!(
        de("im 7. Himmel, den 8. Platz, dem 20. Jahrhundert"),
        "im siebten Himmel, den achten Platz, dem zwanzigsten Jahrhundert"
    );
    assert_eq!(
        de("am 3. Dez. 2026"),
        "am dritten Dezember zweitausendsechsundzwanzig"
    );
    // A number that ends the sentence is a number, not an ordinal.
    assert_eq!(de("Die Antwort ist 42."), "Die Antwort ist zweiundvierzig.");
}

#[test]
fn percentages() {
    assert_eq!(
        en("25% and 12.5 % and 100%"),
        "twenty-five percent and twelve point five percent and one hundred percent"
    );
    assert_eq!(
        de("25 % und 25% und 1 %"),
        "fünfundzwanzig Prozent und fünfundzwanzig Prozent und ein Prozent"
    );
    assert_eq!(
        en("+10% and -3%"),
        "plus ten percent and minus three percent"
    );
}

#[test]
fn currency_english() {
    assert_eq!(en("$5"), "five dollars");
    assert_eq!(en("$1"), "one dollar");
    assert_eq!(en("$5.50"), "five dollars fifty cents");
    assert_eq!(en("$0.99"), "ninety-nine cents");
    assert_eq!(
        en("$1,234.50"),
        "one thousand two hundred thirty-four dollars fifty cents"
    );
    assert_eq!(
        en("£7 and €3.20"),
        "seven pounds and three euros twenty cents"
    );
    assert_eq!(
        en("$2.5M and $3K and $1.2bn"),
        "two point five million dollars and three thousand dollars and one point two billion dollars"
    );
    assert_eq!(en("$2 million"), "two million dollars");
    assert_eq!(
        en("CHF 12 and 5 EUR and 5 USD"),
        "twelve Swiss francs and five euros and five dollars"
    );
    assert_eq!(en("5 euros"), "five euros");
}

#[test]
fn currency_german() {
    assert_eq!(de("€3,20"), "drei Euro zwanzig");
    assert_eq!(de("3,20 €"), "drei Euro zwanzig");
    assert_eq!(de("5 €"), "fünf Euro");
    assert_eq!(de("1 €"), "ein Euro");
    assert_eq!(de("3,05 €"), "drei Euro fünf");
    assert_eq!(de("0,99 €"), "neunundneunzig Cent");
    assert_eq!(
        de("CHF 12 und 12 Fr. und Fr. 12.50"),
        "zwölf Franken und zwölf Franken und zwölf Franken fünfzig"
    );
    assert_eq!(de("12,50 Euro"), "zwölf Euro fünfzig");
    assert_eq!(de("5 Euro"), "fünf Euro");
    assert_eq!(de("1,2 Mrd. €"), "eins Komma zwei Milliarden Euro");
    assert_eq!(de("5 Mio. Euro"), "fünf Millionen Euro");
    assert_eq!(de("5,- €"), "fünf Euro");
}

#[test]
fn times() {
    assert_eq!(en("at 3:30 pm"), "at three thirty P M");
    assert_eq!(
        en("at 3:30pm and 8 a.m. and 8 pm"),
        "at three thirty P M and eight A M and eight P M"
    );
    assert_eq!(
        en("15:45 and 3:05 and 3:00"),
        "fifteen forty-five and three oh five and three o'clock"
    );
    assert_eq!(
        en("a ratio of 3:1 and 16:9"),
        "a ratio of three to one and sixteen to nine"
    );
    assert_eq!(de("um 15:45 Uhr"), "um fünfzehn Uhr fünfundvierzig");
    assert_eq!(
        de("um 9:00 Uhr und 9:05 und 9.30 Uhr"),
        "um neun Uhr und neun Uhr fünf und neun Uhr dreißig"
    );
    assert_eq!(de("Das Verhältnis 3:1"), "Das Verhältnis drei zu eins");
}

#[test]
fn dates() {
    assert_eq!(en("2026-12-03"), "December third, twenty twenty-six");
    assert_eq!(en("12/03/2026"), "December third, twenty twenty-six");
    assert_eq!(
        en("March 14th, 2026 and Dec 3"),
        "March fourteenth, twenty twenty-six and December third"
    );
    assert_eq!(en("on 03.12.2026"), "on December third, twenty twenty-six");
    assert_eq!(en("Sept. 5 and 5 May"), "September fifth and fifth of May");
    assert_eq!(
        de("03.12.2026"),
        "dritte Dezember zweitausendsechsundzwanzig"
    );
    assert_eq!(
        de("am 03.12.2026"),
        "am dritten Dezember zweitausendsechsundzwanzig"
    );
    assert_eq!(
        de("12/03/2026 und 2026-12-03"),
        "zwölfte März zweitausendsechsundzwanzig und dritte Dezember zweitausendsechsundzwanzig"
    );
    assert_eq!(
        de("am 14. März 2026"),
        "am vierzehnten März zweitausendsechsundzwanzig"
    );
}

#[test]
fn ranges_and_fractions() {
    assert_eq!(
        en("5-10 and 2020–2024 and 5 – 10"),
        "five to ten and twenty twenty to twenty twenty-four and five to ten"
    );
    assert_eq!(
        en("5-10 km and 3-5%"),
        "five to ten kilometers and three to five percent"
    );
    assert_eq!(
        en("1/2 and 3/4 and ½ and 2/3 and 1/10"),
        "one half and three quarters and one half and two thirds and one tenth"
    );
    assert_eq!(
        en("1 1/2 cups and 2½"),
        "one and a half cups and two and a half"
    );
    assert_eq!(
        de("5-10 und 2020–2024"),
        "fünf bis zehn und zweitausendzwanzig bis zweitausendvierundzwanzig"
    );
    assert_eq!(
        de("1/2 und 3/4 und ½ und 1/3"),
        "ein halb und drei Viertel und ein halb und ein Drittel"
    );
    assert_eq!(
        de("2 1/2 und 1 1/2 und 2 3/4"),
        "zweieinhalb und eineinhalb und zwei und drei Viertel"
    );
}

#[test]
fn units_english() {
    assert_eq!(
        en("5 km, 1 km and 2.5 km"),
        "five kilometers, one kilometer and two point five kilometers"
    );
    assert_eq!(
        en("5 km/h and 60 mph and 3 m/s"),
        "five kilometers per hour and sixty miles per hour and three meters per second"
    );
    assert_eq!(
        en("20°C and 68 °F and 5°"),
        "twenty degrees Celsius and sixty-eight degrees Fahrenheit and five degrees"
    );
    assert_eq!(
        en("100 kg, 3 g, 250 ml, 2 l, 5 mg"),
        "one hundred kilograms, three grams, two hundred fifty milliliters, two liters, five milligrams"
    );
    assert_eq!(
        en("10 MB, 5 GB, 3 KB, 2 kB"),
        "ten megabytes, five gigabytes, three kilobytes, two kilobytes"
    );
    assert_eq!(
        en("3.5GHz and 100 MHz and 50 Hz and 2 kHz"),
        "three point five gigahertz and one hundred megahertz and fifty hertz and two kilohertz"
    );
    assert_eq!(
        en("5 W, 2 kW, 230 V, 3 A"),
        "five watts, two kilowatts, two hundred thirty volts, three amperes"
    );
    assert_eq!(
        en("10 ms, 1 s, 5 min, 2 h"),
        "ten milliseconds, one second, five minutes, two hours"
    );
    assert_eq!(
        en("50 m² and 3 m³"),
        "fifty square meters and three cubic meters"
    );
}

#[test]
fn units_german() {
    assert_eq!(
        de("5 km/h und 1 km und 2,5 km"),
        "fünf Kilometer pro Stunde und ein Kilometer und zwei Komma fünf Kilometer"
    );
    assert_eq!(
        de("20°C und -5 °C und 1°C"),
        "zwanzig Grad Celsius und minus fünf Grad Celsius und ein Grad Celsius"
    );
    assert_eq!(
        de("100 kg, 3 g, 2 l"),
        "hundert Kilogramm, drei Gramm, zwei Liter"
    );
    assert_eq!(
        de("1 s, 2 s, 1 min, 5 min, 1 h, 3 h"),
        "eine Sekunde, zwei Sekunden, eine Minute, fünf Minuten, eine Stunde, drei Stunden"
    );
    assert_eq!(
        de("100 Mbit/s und 5 GHz und 3 Std."),
        "hundert Megabit pro Sekunde und fünf Gigahertz und drei Stunden."
    );
    assert_eq!(
        de("50 m² und 3 m³"),
        "fünfzig Quadratmeter und drei Kubikmeter"
    );
}

#[test]
fn symbols_english() {
    assert_eq!(en("Tom & Jerry"), "Tom and Jerry");
    assert_eq!(en("2 + 2 = 4"), "two plus two equals four");
    assert_eq!(en("a @ b"), "a at b");
    assert_eq!(
        en("Item #3 and #hashtag"),
        "Item number three and hashtag hashtag"
    );
    assert_eq!(en("and/or and he/she"), "and or and he slash she");
    assert_eq!(
        en("~5 and < 3 and > 2"),
        "about five and less than three and greater than two"
    );
    assert_eq!(
        en("3 x 4 and 3 * 4 and 2x"),
        "three times four and three times four and two times"
    );
    assert_eq!(en("A → B"), "A, B");
    assert_eq!(en("© 2026 Acme ™"), "copyright twenty twenty-six Acme");
    assert_eq!(en("Wow... really?!"), "Wow… really?");
    assert_eq!(
        en("±5 and 3 × 4"),
        "plus or minus five and three times four"
    );
}

#[test]
fn symbols_german() {
    assert_eq!(de("Tom & Jerry"), "Tom und Jerry");
    assert_eq!(de("2 + 2 = 4"), "zwei plus zwei gleich vier");
    assert_eq!(de("Raum #3"), "Raum Nummer drei");
    assert_eq!(
        de("Katze/Hund und und/oder"),
        "Katze oder Hund und und oder"
    );
    assert_eq!(
        de("~5 und < 3 und > 2"),
        "etwa fünf und kleiner als drei und größer als zwei"
    );
    assert_eq!(de("A/B"), "A Schrägstrich B");
    assert_eq!(de("© 2026"), "Copyright zweitausendsechsundzwanzig");
}

#[test]
fn abbreviations_english() {
    assert_eq!(
        en("Dr. Smith, Mr. Jones, Mrs. Lee, Ms. Kim and Prof. Ng."),
        "Doctor Smith, Mister Jones, Missus Lee, Miz Kim and Professor Ng."
    );
    assert_eq!(en("cats vs. dogs, etc."), "cats versus dogs, et cetera.");
    assert_eq!(
        en("e.g. apples, i.e. fruit"),
        "for example apples, that is fruit"
    );
    assert_eq!(
        en("No. 5, approx. 3 kg, Fig. 2"),
        "number five, approximately three kilograms, figure two"
    );
    assert_eq!(
        en("Acme Inc. and Beta Ltd. and Sam Jr. and Tim Sr."),
        "Acme Incorporated and Beta Limited and Sam Junior and Tim Senior."
    );
    assert_eq!(
        en("123 Main St. and St. Louis"),
        "one hundred twenty-three Main Street and Saint Louis"
    );
    assert_eq!(en("the U.S. and the U.K."), "the U S and the U K.");
    assert_eq!(en("J. K. Rowling and Ph.D."), "J K Rowling and P H D.");
    assert_eq!(en("p. 5 and pp. 5-10"), "page five and pages five to ten");
}

#[test]
fn abbreviations_german() {
    assert_eq!(
        de("z. B. und z.B. und d. h. und u. a."),
        "zum Beispiel und zum Beispiel und das heißt und unter anderem."
    );
    assert_eq!(
        de("bzw. ca. 5, usw., Nr. 5"),
        "beziehungsweise circa fünf, und so weiter, Nummer fünf"
    );
    assert_eq!(
        de("Dr. Müller, Prof. Weber, Hr. Maier, Fr. Schulz"),
        "Doktor Müller, Professor Weber, Herr Maier, Frau Schulz"
    );
    assert_eq!(
        de("Hauptstr. 3, Bahnhofstr. 5"),
        "Hauptstraße drei, Bahnhofstraße fünf"
    );
    assert_eq!(
        de("inkl. ggf. evtl. Tel. 5"),
        "inklusive gegebenenfalls eventuell Telefon fünf"
    );
    assert_eq!(
        de("z. T., v. a., o. ä., sog. Abb. 3, Kap. 2, S. 12"),
        "zum Teil, vor allem, oder ähnliches, sogenannte Abbildung drei, Kapitel zwei, Seite zwölf"
    );
    assert_eq!(
        de("5 Mio. und 2 Mrd."),
        "fünf Millionen und zwei Milliarden."
    );
    assert_eq!(de("St. Gallen"), "Sankt Gallen");
}

#[test]
fn acronyms() {
    assert_eq!(
        en("The API, USB, CPU, PDF, URL and HTML."),
        "The A P I, U S B, C P U, P D F, U R L and H T M L."
    );
    assert_eq!(
        en("NASA, UNESCO, LASER, RAM, GIF, PIN and ASAP stay words."),
        "NASA, UNESCO, LASER, RAM, GIF, PIN and ASAP stay words."
    );
    assert_eq!(
        en("The USA, EU, UK and AI."),
        "The U S A, E U, U K and A I."
    );
    assert_eq!(
        en("A TV and a PC, no vowels: XYZ? NYC!"),
        "A T V and a P C, no vowels: XYZ? N Y C!"
    );
    assert_eq!(
        en("The CEO's APIs and PDFs."),
        "The C E O's A P Is and P D Fs."
    );
    assert_eq!(en("OK"), "okay");
    assert_eq!(
        de("Die KI, die EU, die USA, NATO und FIFA."),
        "Die K I, die E U, die U S A, NATO und FIFA."
    );
    assert_eq!(de("Die ZDF und BMW GmbH"), "Die Z D F und B M W G m b H");
    // A line in capitals keeps its words but still spells the explicit list.
    assert_eq!(
        en("WHY IT MATTERS: THE API IS FAST"),
        "WHY IT MATTERS: THE A P I IS FAST"
    );
    assert_eq!(de("WARUM KI WICHTIG IST"), "WARUM K I WICHTIG IST");
}

#[test]
fn versions_urls_emails_and_phones() {
    assert_eq!(en("v1.2.3"), "version one point two point three");
    assert_eq!(de("v1.2.3"), "Version eins Punkt zwei Punkt drei");
    assert_eq!(
        en("1.2.3.4.5"),
        "one point two point three point four point five"
    );
    assert_eq!(en("name@example.com"), "name at example dot com");
    assert_eq!(de("name@example.com"), "name at example Punkt com");
    assert_eq!(
        en("https://example.com/a/b"),
        "example dot com slash a slash b"
    );
    assert_eq!(en("www.example.org."), "www dot example dot org.");
    assert_eq!(en("main.rs and file.txt"), "main dot rs and file dot txt");
    assert_eq!(
        en("+41 79 123 45 67"),
        "plus four one, seven nine, one two three, four five, six seven"
    );
    assert_eq!(
        en("555-1234 and (555) 123-4567"),
        "five five five, one two three four and five five five, one two three, four five six seven"
    );
    assert_eq!(
        de("0049 170 1234567"),
        "null null vier neun hundertsiebzig eine Million zweihundertvierunddreißigtausendfünfhundertsiebenundsechzig"
    );
}

#[test]
fn small_token_table() {
    assert_eq!(
        en("24/7, 3D, 4K, 5G, Q3, H1, 2x, x2"),
        "twenty-four seven, three D, four K, five G, Q three, H one, two times, x two"
    );
    assert_eq!(
        de("24/7, 3D, 4K, 5G, Q3, 2x, 10x"),
        "vierundzwanzig sieben, drei D, vier K, fünf G, Q drei, zweimal, zehnmal"
    );
    assert_eq!(
        en("C++ and C# and AT&T and R&D"),
        "C plus plus and C sharp and A T and T and R and D"
    );
    assert_eq!(
        en("COVID-19, MP3, 3-day, 5-year-old"),
        "COVID-nineteen, M P three, three-day, five-year-old"
    );
    assert_eq!(
        de("3-jährige und 5-Euro-Schein"),
        "dreijährige und fünf-Euro-Schein"
    );
}

#[test]
fn markup_and_punctuation() {
    assert_eq!(
        en("**bold** and `code` and _it_ and [link](http://x.com)"),
        "bold and code and it and link"
    );
    assert_eq!(en("## Title"), "Title");
    assert_eq!(
        en("“Smart” ‘quotes’ and it’s"),
        "\"Smart\" 'quotes' and it's"
    );
    assert_eq!(
        en("Really?!?! Yes!!! Well,,, ok;;"),
        "Really? Yes! Well, ok;"
    );
    assert_eq!(en("Hello 😀 world 🎉"), "Hello world");
    assert_eq!(en("A [note] here {too}"), "A (note) here (too)");
    assert_eq!(en("a -- b --- c"), "a — b — c");
    assert_eq!(
        en("keep (parentheses) and a — dash"),
        "keep (parentheses) and a — dash"
    );
    assert_eq!(en("well-known e-mail"), "well-known e-mail");
    assert_eq!(en("yes,no"), "yes, no");
}

#[test]
fn idempotent_on_spoken_text() {
    let spoken_en = [
        "Hello, world.",
        "The quick brown fox jumps over the lazy dog.",
        "I have twenty-five apples and three oranges!",
        "Is this really the A P I?",
        "She said \"hello\" to him, and he said 'hi'.",
        "At three thirty P M on December third, twenty twenty-six.",
        "It costs five dollars fifty cents.",
        "Wait… what?",
        "NASA launched it — twice.",
    ];
    let spoken_de = [
        "Hallo, Welt.",
        "Am dritten Mai zweitausendsechsundzwanzig um fünfzehn Uhr fünfundvierzig.",
        "Es kostet drei Euro zwanzig.",
        "Das ist die K I und die E U.",
        "Er sagte \"hallo\" zu ihr — zweimal.",
        "Wie bitte?",
    ];
    for s in spoken_en {
        assert_eq!(en(s), s, "english text changed");
    }
    for s in spoken_de {
        assert_eq!(de(s), s, "german text changed");
    }
}

const SLIDES_EN: &[&str] = &[
    "Q3 2026 Results",
    "Revenue grew 12.5% to $4.2M",
    "3 Key Takeaways",
    "Launch date: March 14th, 2026",
    "Dr. Jane Smith joined Acme Inc. in 2019, e.g. as head of R&D.",
    "Our API handles 10,000 requests/second at 99.9% uptime.",
    "Meeting at 3:30 pm on 12/03/2026 in Room #204.",
    "Step 1: install v2.4.1 from https://example.com/download.",
    "Why 5G matters for 4K video and 3D worlds",
    "Cost: $1,299.99 vs. $999 last year (-23%).",
    "The U.S. market is ~40% of sales; Europe is 25%.",
    "Call +1 555 123 4567 or mail sales@example.com.",
    "Speed: 120 km/h, weight: 1.5 kg, power: 75 kW.",
    "Who is this for? Teams of 5-10 people.",
    "Top 3 priorities: speed, quality, cost.",
    "We grew from 2020–2024 by 3x.",
    "Pages 5-10 cover the 21st century.",
    "Temperatures reached 35°C (95°F) on the 3rd.",
    "Use the CLI to run 24/7 jobs with 8 GB of RAM.",
    "Pricing starts at £7 or €8 per month.",
    "Email: first.last@example.co.uk",
    "1) Plan 2) Build 3) Ship",
    "Tom & Jerry + friends = fun",
    "About 1/2 of users and 3/4 of revenue.",
    "Version 1.0 shipped on 2026-12-03 at 09:00.",
    "100% organic, 0% sugar.",
    "A 60-word paragraph follows. Our platform brings together data from over 200 sources, cleans it, and delivers insights in under 5 seconds. Teams at 1,500 companies rely on it every day, from startups with 2 people to enterprises with 50,000 employees, and satisfaction stays above 98%.",
];

const SLIDES_DE: &[&str] = &[
    "Ergebnisse Q3 2026",
    "Umsatz stieg um 12,5 % auf 4,2 Mio. €",
    "3 wichtige Erkenntnisse",
    "Startdatum: 14. März 2026",
    "Dr. Anna Müller kam 2019 zu Acme GmbH, z. B. als Leiterin F&E.",
    "Unsere API verarbeitet 10.000 Anfragen/Sekunde bei 99,9 % Verfügbarkeit.",
    "Treffen um 15:30 Uhr am 03.12.2026 in Raum Nr. 204.",
    "Schritt 1: v2.4.1 von https://beispiel.de/download installieren.",
    "Warum 5G für 4K-Video und 3D wichtig ist",
    "Kosten: 1.299,99 € statt 999 € im Vorjahr (-23 %).",
    "Der Markt in den USA macht ca. 40 % des Umsatzes aus.",
    "Tel. +41 79 123 45 67 oder info@beispiel.ch",
    "Tempo: 120 km/h, Gewicht: 1,5 kg, Leistung: 75 kW.",
    "Für wen? Teams mit 5-10 Personen.",
    "Die 3 wichtigsten Ziele: Tempo, Qualität, Kosten.",
    "Wir wuchsen von 2020–2024 um das 3-Fache.",
    "Seite 5-10 behandeln das 21. Jahrhundert.",
    "Bis zu 35 °C am 3. Mai, d. h. sehr warm.",
    "Preise ab 7 £ oder 8 € pro Monat.",
    "1. Planen 2. Bauen 3. Liefern",
    "Hälfte: 1/2, Dreiviertel: 3/4 und 1½ Stunden.",
    "Version 1.0 erschien am 2026-12-03 um 09:00 Uhr.",
    "100 % Bio, 0 % Zucker.",
    "Ein Absatz mit etwa sechzig Wörtern folgt. Unsere Plattform verbindet Daten aus über 200 Quellen, bereinigt sie und liefert in unter 5 Sekunden Einblicke. Teams in 1.500 Unternehmen nutzen sie täglich, von Start-ups mit 2 Personen bis zu Konzernen mit 50.000 Mitarbeitern.",
];

#[test]
fn slide_corpus_is_fully_spoken_and_stable() {
    for s in SLIDES_EN {
        let out = en(s);
        assert_speakable(&out, s, En);
        assert!(!out.is_empty(), "{s:?}");
        assert_eq!(en(&out), out, "english not idempotent for {s:?}");
    }
    for s in SLIDES_DE {
        let out = de(s);
        assert_speakable(&out, s, De);
        assert!(!out.is_empty(), "{s:?}");
        assert_eq!(de(&out), out, "german not idempotent for {s:?}");
    }
}

#[test]
fn slide_corpus_spot_checks() {
    assert_eq!(
        en("Revenue grew 12.5% to $4.2M"),
        "Revenue grew twelve point five percent to four point two million dollars"
    );
    assert_eq!(
        en("Cost: $1,299.99 vs. $999 last year (-23%)."),
        "Cost: one thousand two hundred ninety-nine dollars ninety-nine cents versus nine hundred ninety-nine dollars last year (minus twenty-three percent)."
    );
    assert_eq!(
        de("Treffen um 15:30 Uhr am 03.12.2026 in Raum Nr. 204."),
        "Treffen um fünfzehn Uhr dreißig am dritten Dezember zweitausendsechsundzwanzig in Raum Nummer zweihundertvier."
    );
    assert_eq!(
        de("Umsatz stieg um 12,5 % auf 4,2 Mio. €"),
        "Umsatz stieg um zwölf Komma fünf Prozent auf vier Komma zwei Millionen Euro"
    );
    assert_eq!(
        en("Version 1.0 shipped on 2026-12-03 at 09:00."),
        "Version one point zero shipped on December third, twenty twenty-six at nine o'clock."
    );
}

#[test]
fn never_panics_on_odd_input() {
    let long_digits = "9".repeat(5000);
    let xs = "x".repeat(3000);
    let ones = "1.".repeat(2000);
    let aas = "a.".repeat(2000);
    let odd = [
        "",
        " ",
        "\t\n",
        "%",
        "€",
        "$",
        "£",
        "&",
        "@",
        "#",
        "+",
        "-",
        "/",
        "*",
        "~",
        "...",
        "…",
        "\"",
        "'",
        "(",
        ")",
        "((((",
        "99999999999999999999999",
        "1.2.3.4.5",
        "1,2,3",
        "0.0.0.0",
        "-",
        "--",
        "+-+-",
        "$$$$5",
        "€€€",
        "5%%%",
        "%5",
        "1/0",
        "0/0",
        "99/100/101/102",
        "12:99",
        "99:99:99",
        "00:00:00",
        "::::",
        "3:",
        ":3",
        "1.",
        ".1",
        "...5",
        "5...",
        "😀",
        "😀😀😀 😀",
        "e\u{301}",
        "\u{0}",
        "a\u{0}b",
        "\u{200B}",
        "\u{FEFF}x",
        "ß",
        "İ.",
        "Straße 5.",
        "ǅ",
        "٣٤٥",
        "１２３",
        xs.as_str(),
        long_digits.as_str(),
        ones.as_str(),
        aas.as_str(),
        "12:30:45:10",
        "http://",
        "https://",
        "www.",
        "@@@",
        "a@b",
        "a@b.c",
        "@x.com",
        ".com",
        "z. B.",
        "z. B",
        "S.",
        "St.",
        "No.",
        "Fr.",
        "Fr. 5",
        "CHF",
        "CHF 5",
        "CHF .",
        "Mio.",
        "5 Mio",
        "5 Mio.",
        "$5K",
        "$5 million",
        "£0.00",
        "€0,00",
        "0,00 €",
        "1/2/3",
        "1½½",
        "½½",
        "2020-2024-2025",
        "5-",
        "-5-",
        "5–",
        "3x4",
        "x",
        "×",
        "AM",
        "3 am",
        "am 3",
        "1st",
        "st",
        "th",
        "0th",
        "00000000000000000000000000001th",
        "1e5",
        "v",
        "v1",
        "v.",
        "V1.2",
        "#1",
        "#",
        "##",
        "# ",
        "[]()",
        "[](",
        "](",
        "[a](b",
        "**",
        "*",
        "_",
        "`",
    ];
    for s in odd {
        for lang in [En, De] {
            let out = normalize(s, lang);
            assert_speakable(&out, s.get(..s.len().min(40)).unwrap_or(""), lang);
        }
    }
}

#[test]
fn never_panics_on_random_text() {
    let atoms = [
        "1", "2", "0", "9", ".", ",", ":", ";", "/", "-", "–", "—", "%", "€", "$", "£", "+", "=",
        "@", "#", " ", " ", " ", "a", "Z", "é", "ß", "km", "kg", "°C", "pm", "a.m.", "Dr.",
        "z. B.", "Uhr", "Mio.", "Fr.", "CHF", "http://", "x.com", "a@b.c", "3rd", "1st", "½", "¾",
        "😀", "(", ")", "\"", "'", "*", "_", "`", "[", "]", "|", "\\", "…", "!", "?", "&", "<",
        ">", "~", "\u{301}", "\n", "\t", "I", "AI", "API", "USB", "May", "March", "Dec", "2026",
        "1999", "v1.2.3", "24/7", "4K",
    ];
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    for _ in 0..6000 {
        let mut s = String::new();
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let n = 1 + (seed >> 33) as usize % 14;
        for _ in 0..n {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            s.push_str(atoms[(seed >> 33) as usize % atoms.len()]);
        }
        for lang in [En, De] {
            let out = normalize(&s, lang);
            assert_speakable(&out, &s, lang);
            assert!(
                !out.starts_with(' ') && !out.ends_with(' '),
                "{s:?} -> {out:?}"
            );
            assert!(!out.contains("  "), "{s:?} -> {out:?}");
        }
    }
}

#[test]
fn dump_scratch() {
    let Ok(path) = std::env::var("NORM_IN") else {
        return;
    };
    let text = std::fs::read_to_string(path).unwrap();
    for line in text.lines() {
        let Some((lang, s)) = line.split_once('|') else {
            continue;
        };
        let l = if lang == "de" { De } else { En };
        let out = normalize(s, l);
        let again = normalize(&out, l);
        println!(
            "{lang}| {s}\n   => {out}{}",
            if again != out {
                format!("\n   !! NOT IDEMPOTENT: {again}")
            } else {
                String::new()
            }
        );
    }
}

#[test]
fn idem_scratch() {
    if std::env::var("NORM_IDEM").is_err() {
        return;
    }
    let atoms = [
        "1", "2", "0", "9", ".", ",", ":", "/", "-", "—", "%", "€", "$", "+", "=", "@", "#", " ",
        " ", " ", " ", " ", "a", "Z", "é", "km", "kg", "°C", "pm", "a.m.", "Dr.", "z. B.", "Uhr",
        "Mio.", "Fr.", "CHF", "x.com", "a@b.c", "3rd", "½", "(", ")", "\"", "'", "*", "…", "!",
        "?", "&", "<", ">", "~", "I", "AI", "API", "May", "March", "Dec", "2026", "1999", "v1.2.3",
        "24/7", "4K", "the", "in", "and", "to", "of",
    ];
    let mut seed = 0x1234_5678_9ABC_DEF0u64;
    let mut bad = 0;
    for _ in 0..20000 {
        let mut s = String::new();
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let n = 1 + (seed >> 33) as usize % 10;
        for _ in 0..n {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            s.push_str(atoms[(seed >> 33) as usize % atoms.len()]);
            s.push(' ');
        }
        for lang in [En, De] {
            let o1 = normalize(&s, lang);
            let o2 = normalize(&o1, lang);
            if o1 != o2 {
                bad += 1;
                if bad <= 400 {
                    println!("{lang} {s:?}\n   1: {o1:?}\n   2: {o2:?}");
                }
            }
        }
    }
    println!("non-idempotent: {bad}");
}
