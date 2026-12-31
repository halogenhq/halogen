use std::collections::HashMap;
use std::sync::LazyLock;

use icu_locale_core::extensions::unicode::key;
use icu_locale_core::{LanguageIdentifier, Locale};
use laravel::time::Weekday;
use serde::Deserialize;

use crate::i18n;
use crate::schema::{CodeKind, OptionsSource};

static LISTS: LazyLock<Lists> = LazyLock::new(|| {
    let mut lists: Lists =
        serde_json::from_str(include_str!("../resources/codes.json")).expect("the codes are lists of text");
    // The databases of time zones may be older than the list.
    for zones in [&mut lists.time_zones, &mut lists.time_zone_links] {
        zones.retain(|zone| i18n::time_zone(zone).is_ok());
    }
    lists
});

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Lists {
    countries: Vec<String>,
    currencies: Vec<String>,
    languages: Vec<String>,
    // Those of three letters, the last two of each under its first, with a space between two languages.
    longer_languages: HashMap<String, String>,
    // The digits of each currency's that aren't two.
    minor_units: HashMap<String, u8>,
    time_zones: Vec<String>,
    time_zone_links: Vec<String>,
    // The regions and languages whose weeks start on each day, from 0 for Sunday, with a space between two. The others
    // start on Monday.
    week_starts: HashMap<i8, String>,
}

impl Lists {
    fn has_language(&self, code: &str) -> bool {
        let is_longer = || {
            let (first, others) = code.split_at(1);
            let known = self.longer_languages.get(first);
            known.is_some_and(|known| known.split(' ').any(|known| known == others))
        };
        self.languages.iter().any(|known| known == code) || is_longer()
    }
}

// The digits of the minor unit that ISO 4217 gives `currency`.
pub(crate) fn minor_units(currency: &str) -> u8 {
    LISTS.minor_units.get(currency).copied().unwrap_or(2)
}

// An amount in the minor unit of `currency`, such as "19.99 USD" for 1999, or none for what isn't a plain number.
pub(crate) fn amount(value: &str, currency: &str) -> Option<String> {
    let (sign, digits) = value.strip_prefix('-').map_or(("", value), |digits| ("-", digits));
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    let is_digits = |text: &str| text.bytes().all(|byte| byte.is_ascii_digit());
    if whole.is_empty() || !is_digits(whole) || !is_digits(fraction) {
        return None;
    }
    let places = usize::from(minor_units(currency));
    let padded = format!("{whole:0>width$}", width = places + 1);
    let (major, minor) = padded.split_at(padded.len() - places);
    let decimals = format!("{minor}{}", fraction.trim_end_matches('0'));
    let point = if decimals.is_empty() { "" } else { "." };
    Some(format!("{sign}{major}{point}{decimals} {currency}"))
}

// `amount`, a plain number such as "19.99", in the minor unit of `currency`, such as "1999", or none for what is no exact
// amount of it.
pub(crate) fn in_minor_units(amount: &str, currency: &str) -> Option<String> {
    let (sign, digits) = amount.strip_prefix('-').map_or(("", amount), |digits| ("-", digits));
    let (whole, decimals) = match digits.split_once('.') {
        Some((_, "")) => return None,
        Some((whole, decimals)) => (whole, decimals.trim_end_matches('0')),
        None => (digits, ""),
    };
    let places = usize::from(minor_units(currency));
    let is_digits = |text: &str| text.bytes().all(|byte| byte.is_ascii_digit());
    if whole.is_empty() || !is_digits(whole) || !is_digits(decimals) || decimals.len() > places {
        return None;
    }
    let value = format!("{whole}{decimals:0<places$}");
    Some(match value.trim_start_matches('0') {
        "" => "0".to_owned(),
        value => format!("{sign}{value}"),
    })
}

// The day that the calendars of a formatting locale start a week on: that of its region, or of the likely region of its
// language.
pub(crate) fn week_start(locale: &str) -> Weekday {
    let Ok(locale) = Locale::try_from_str(locale) else {
        return Weekday::Monday;
    };
    if let Some(day) = locale.extensions.unicode.keywords.get(&key!("fw")) {
        let days = (0..).zip(["sun", "mon", "tue", "wed", "thu", "fri", "sat"]);
        for (offset, name) in days {
            if day.to_string() == name {
                return weekday(offset);
            }
        }
    }
    let id = &locale.id;
    let codes = match (id.region, id.script) {
        (Some(region), _) => vec![region.to_string()],
        (None, Some(script)) => vec![format!("{}-{script}", id.language), id.language.to_string()],
        (None, None) => vec![id.language.to_string()],
    };
    let start = |code: &String| {
        let mut days = LISTS.week_starts.iter();
        days.find(|(_, known)| known.split(' ').any(|known| known == code))
            .map(|(day, _)| *day)
    };
    codes.iter().find_map(start).map_or(Weekday::Monday, weekday)
}

fn weekday(day: i8) -> Weekday {
    Weekday::from_sunday_zero_offset(day).unwrap_or(Weekday::Monday)
}

/// The codes of a standard that a select offers: all of them, or those that the host names.
#[derive(Debug, Clone)]
pub(crate) struct CodeOptions {
    kind: CodeKind,
    only: Option<Vec<String>>,
    preferred: Vec<String>,
}

impl CodeOptions {
    pub(crate) fn new(kind: CodeKind) -> Self {
        Self {
            kind,
            only: None,
            preferred: Vec::new(),
        }
    }

    pub(crate) fn set_only(&mut self, codes: Vec<String>) {
        self.only = Some(codes);
    }

    pub(crate) fn set_preferred(&mut self, codes: Vec<String>) {
        self.preferred = codes;
    }

    /// The codes that the host narrows the options to.
    pub(crate) fn only(&self) -> Option<&[String]> {
        self.only.as_deref()
    }

    pub(crate) fn offered(&self) -> &[String] {
        self.only.as_deref().unwrap_or_else(|| match self.kind {
            CodeKind::TimeZone => &LISTS.time_zones,
            CodeKind::Country => &LISTS.countries,
            CodeKind::Currency => &LISTS.currencies,
            CodeKind::Language => &LISTS.languages,
        })
    }

    /// Whether a write may choose `code`: one that the select offers, or the former name of a time zone, which a
    /// browser may still report as its own.
    pub(crate) fn accepts(&self, code: &str) -> bool {
        self.offered().iter().any(|offered| offered == code) || self.only.is_none() && self.is_link(code)
    }

    fn is_link(&self, code: &str) -> bool {
        self.kind == CodeKind::TimeZone && LISTS.time_zone_links.iter().any(|link| link == code)
    }

    /// The first code that `only` names and the standard doesn't have.
    pub(crate) fn unknown(&self) -> Option<&String> {
        let standard = Self::new(self.kind);
        self.only.iter().flatten().find(|code| match self.kind {
            CodeKind::Language => !is_language(code),
            _ => !standard.accepts(code),
        })
    }

    /// The first code that `only` or `preferred` names twice, with the setter's name.
    pub(crate) fn repeated(&self) -> Option<(&'static str, &String)> {
        let lists = [
            ("only", self.only().unwrap_or_default()),
            ("preferred", &self.preferred),
        ];
        lists.into_iter().find_map(|(setter, codes)| {
            let mut named = codes.iter().enumerate();
            let (_, code) = named.find(|(index, code)| codes[..*index].contains(code))?;
            Some((setter, code))
        })
    }

    pub(crate) fn preferred(&self) -> &[String] {
        &self.preferred
    }

    pub(crate) fn standard(&self) -> &'static str {
        match self.kind {
            CodeKind::TimeZone => "a time zone of the IANA database",
            CodeKind::Country => "an ISO 3166-1 country code",
            CodeKind::Currency => "an ISO 4217 currency code",
            CodeKind::Language => "a BCP 47 language tag",
        }
    }

    /// What the value is, for a program that fills in the field.
    pub(crate) fn description(&self) -> &'static str {
        match self.kind {
            CodeKind::TimeZone => "A time zone of the IANA database, such as Asia/Ho_Chi_Minh.",
            CodeKind::Country => "An ISO 3166-1 country code, such as VN.",
            CodeKind::Currency => "An ISO 4217 currency code, such as VND.",
            CodeKind::Language => "A BCP 47 language tag, such as vi.",
        }
    }

    pub(crate) fn to_schema(&self) -> OptionsSource {
        OptionsSource {
            kind: self.kind,
            codes: self.offered().to_vec(),
            preferred: self.preferred.clone(),
        }
    }
}

// A tag in the case that BCP 47 writes it in, of a language that the IANA registry holds.
fn is_language(code: &str) -> bool {
    LanguageIdentifier::try_from_str(code)
        .is_ok_and(|tag| tag.to_string() == code && LISTS.has_language(tag.language.as_str()))
}

#[cfg(test)]
mod tests {
    use laravel::time::Weekday;

    use serde_json::Value;

    use super::{amount, in_minor_units, week_start};

    #[test]
    fn a_locale_may_name_its_own_first_day() {
        assert_eq!(week_start("en-GB-u-fw-sun"), Weekday::Sunday);
        assert_eq!(week_start("en-u-nu-thai"), Weekday::Sunday);
        assert_eq!(week_start(""), Weekday::Monday);
    }

    #[test]
    fn an_amount_in_minor_units_has_its_currencys_digits() {
        let vector = include_str!("../../../conformance/vectors/minor-amounts.json");
        let vector: Value = serde_json::from_str(vector).unwrap();
        for case in vector["cases"].as_array().unwrap() {
            let (currency, expected) = (case["currency"].as_str().unwrap(), case["amount"].as_str().unwrap());
            let value = case["value"]
                .as_str()
                .map_or_else(|| case["value"].to_string(), str::to_owned);
            assert_eq!(amount(&value, currency), Some(format!("{expected} {currency}")));
            assert_eq!(in_minor_units(expected, currency), Some(value));
        }
        assert_eq!(amount("1999.50", "USD").as_deref(), Some("19.995 USD"));
        assert_eq!(amount("1e3", "USD"), None);
        assert_eq!(amount("abc", "USD"), None);
    }

    #[test]
    fn the_codes_are_the_shared_ones() {
        assert_eq!(
            include_str!("../resources/codes.json"),
            include_str!("../../../conformance/vectors/codes.json"),
            "copy conformance/vectors/codes.json to rust/halogen/resources/codes.json"
        );
    }
}
