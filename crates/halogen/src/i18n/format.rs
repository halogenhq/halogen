/// The context key of the request's formatting locale, a BCP 47 tag. It is hidden, as the locale is,
/// and the jobs that the request dispatches inherit it.
const FORMATTING_LOCALE: &str = "halogen.formatting_locale";

/// The BCP 47 locale that the current panel request writes its numbers, amounts of money and dates
/// in, such as `vi` or `en-GB`: the one that
/// [`Panel::formatting_locale`](crate::Panel::formatting_locale) or
/// [`Panel::formatting_locale_using`](crate::Panel::formatting_locale_using) chose, or else the
/// request's locale, whose messages the page shows. Outside a panel's request, as in a console
/// command, it is `en`.
///
/// The renderer passes it to `Intl.NumberFormat` and `Intl.DateTimeFormat`, so a host's component
/// writes a value as the panel's columns do. An export writes numbers and dates as values, which a
/// spreadsheet shows in its own locale.
pub fn formatting_locale() -> String {
    super::hidden(FORMATTING_LOCALE).unwrap_or_else(super::locale)
}

pub(crate) fn set_formatting_locale(tag: &str) {
    laravel::context::add_hidden(FORMATTING_LOCALE, tag);
}

/// The problem with `tag`, when it isn't a Unicode BCP 47 locale identifier, such as `vi` or
/// `pt-BR`, which `Intl` reads: a language, then a script, a region, variants and extensions in
/// their places, each after a `-`. `Intl` refuses any other, such as `vi_VN`, `en-US-US` or `en-a`.
pub(crate) fn tag_problem(tag: &str) -> Option<String> {
    icu_locale_core::Locale::try_from_str(tag)
        .is_err()
        .then(|| format!("{tag:?} isn't a BCP 47 language tag, such as \"vi\" or \"vi-VN\""))
}

/// Whether `code` reads as an ISO 4217 currency code, three letters such as `VND`.
pub(crate) fn is_currency(code: &str) -> bool {
    code.len() == 3 && code.bytes().all(|byte| byte.is_ascii_alphabetic())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outside_a_request_numbers_are_written_in_english() {
        assert_eq!(formatting_locale(), "en");
    }

    #[test]
    fn a_tag_is_a_language_and_its_subtags() {
        let tags = [
            "vi",
            "vi-VN",
            "en-GB",
            "pt-BR",
            "zh-Hant-TW",
            "de-CH-1996",
            "fil",
            "es-419",
            "th-TH-u-nu-thai",
        ];
        for tag in tags {
            assert_eq!(tag_problem(tag), None, "{tag}");
        }
        let malformed = [
            "",
            "v",
            "vi_VN",
            "vi-",
            "-VN",
            "vi-VN-toolongsubtag",
            "v1",
            "vi VN",
            "en-a",
            "en-abc",
            "en-US-US",
            "en-u",
            "en-x",
        ];
        for tag in malformed {
            assert!(tag_problem(tag).is_some(), "{tag:?}");
        }
        assert_eq!(
            tag_problem("vi_VN").unwrap(),
            "\"vi_VN\" isn't a BCP 47 language tag, such as \"vi\" or \"vi-VN\""
        );
    }

    #[test]
    fn a_currency_is_three_letters() {
        assert!(is_currency("VND"));
        assert!(is_currency("eur"));
        assert!(!is_currency("₫"));
        assert!(!is_currency("EURO"));
    }
}
