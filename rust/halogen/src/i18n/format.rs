// Hidden, as the locale is, and the jobs that the request dispatches inherit it.
const FORMATTING_LOCALE: &str = "halogen.formatting_locale";

/// The BCP 47 locale that the current panel request writes its numbers, amounts of money and dates
/// in, such as `vi` or `en-GB`: the one that
/// [`Panel::formatting_locale`](crate::Panel::formatting_locale) or
/// [`Panel::formatting_locale_with`](crate::Panel::formatting_locale_with) chose, or else the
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

/// `locale` as the tag that `Intl` reads, from Laravel's spelling of it too, such as `pt_BR`. `Intl` refuses any other,
/// such as `en-US-US` or `en-a`.
pub(crate) fn tag_of(locale: &str) -> Result<String, String> {
    let tag = locale.replace('_', "-");
    match icu_locale_core::Locale::try_from_str(&tag) {
        Ok(_) => Ok(tag),
        Err(_) => Err(format!(
            "{locale:?} isn't a BCP 47 language tag, such as \"vi\" or \"vi-VN\""
        )),
    }
}

pub(crate) fn is_currency(code: &str) -> bool {
    code.len() == 3 && code.bytes().all(|byte| byte.is_ascii_alphabetic())
}

// None for a code that isn't three letters too, which `Intl.NumberFormat` fails on.
pub(crate) fn currency_of(code: Option<String>) -> Option<String> {
    code.filter(|code| is_currency(code))
        .map(|code| code.to_ascii_uppercase())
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
            assert_eq!(tag_of(tag).as_deref(), Ok(tag));
        }
        assert_eq!(tag_of("pt_BR").as_deref(), Ok("pt-BR"));
        assert_eq!(tag_of("zh_Hant_TW").as_deref(), Ok("zh-Hant-TW"));
        let malformed = [
            "",
            "v",
            "vi-",
            "vi_",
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
            assert!(tag_of(tag).is_err(), "{tag:?}");
        }
        assert_eq!(
            tag_of("en_US_US").unwrap_err(),
            "\"en_US_US\" isn't a BCP 47 language tag, such as \"vi\" or \"vi-VN\""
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
