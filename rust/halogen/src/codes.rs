use std::sync::LazyLock;

use laravel::time::tz::TimeZone;
use serde::Deserialize;

use crate::schema::{CodeKind, OptionsSource};

static LISTS: LazyLock<Lists> = LazyLock::new(|| {
    let mut lists: Lists =
        serde_json::from_str(include_str!("../resources/codes.json")).expect("the codes are lists of text");
    // The server's own database of time zones may be older than the list.
    for zones in [&mut lists.time_zones, &mut lists.time_zone_links] {
        zones.retain(|zone| TimeZone::get(zone).is_ok());
    }
    lists
});

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Lists {
    countries: Vec<String>,
    currencies: Vec<String>,
    languages: Vec<String>,
    time_zones: Vec<String>,
    time_zone_links: Vec<String>,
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
            CodeKind::Language => crate::i18n::tag_problem(code).is_some(),
            _ => !standard.accepts(code),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_codes_are_the_editions_common_ones() {
        assert_eq!(
            include_str!("../resources/codes.json"),
            include_str!("../../../conformance/vectors/codes.json"),
            "copy conformance/vectors/codes.json to rust/halogen/resources/codes.json"
        );
    }

    #[test]
    fn a_select_takes_the_codes_that_it_offers_and_a_time_zones_former_names() {
        let takes = |kind, code| CodeOptions::new(kind).accepts(code);

        for (kind, codes) in [
            (
                CodeKind::TimeZone,
                &["Asia/Ho_Chi_Minh", "Asia/Saigon", "Europe/Kiev", "UTC"][..],
            ),
            (CodeKind::Country, &["VN", "TL"]),
            (CodeKind::Currency, &["VND", "VED"]),
            (CodeKind::Language, &["vi", "en"]),
        ] {
            for code in codes {
                assert!(takes(kind, code), "{code}");
            }
        }
        for (kind, codes) in [
            (
                CodeKind::TimeZone,
                &["", "Mars/Olympus", "asia/ho_chi_minh", "Local", "Factory", "+07:00"][..],
            ),
            (CodeKind::Country, &["", "vn", "XX", "VNM", "Vietnam"]),
            (CodeKind::Currency, &["", "vnd", "XXX", "HRK"]),
            (CodeKind::Language, &["", "VI", "xx", "pt-BR"]),
        ] {
            for code in codes {
                assert!(!takes(kind, code), "{code}");
            }
        }
    }

    #[test]
    fn a_narrowed_select_takes_its_own_codes_alone() {
        let mut zones = CodeOptions::new(CodeKind::TimeZone);
        zones.set_only(vec!["Asia/Saigon".into()]);

        assert!(zones.accepts("Asia/Saigon"));
        assert!(!zones.accepts("Asia/Ho_Chi_Minh") && !zones.accepts("Asia/Calcutta"));
        assert_eq!(zones.unknown(), None);
    }

    #[test]
    fn a_narrowed_select_names_the_standards_codes() {
        let unknown = |kind, code: &str| {
            let mut codes = CodeOptions::new(kind);
            codes.set_only(vec![code.into()]);
            codes.unknown().is_some()
        };

        assert!(!unknown(CodeKind::Language, "pt-BR") && !unknown(CodeKind::Language, "fil"));
        assert!(unknown(CodeKind::Language, "pt_BR"));
        assert!(unknown(CodeKind::Country, "vn"));
        assert!(unknown(CodeKind::TimeZone, "Hanoi"));
    }
}
