use std::sync::{Arc, LazyLock};

use laravel::validation::Rule;

use super::RuleKind;
use crate::i18n::{self, Translator};

static ENGLISH: LazyLock<Arc<Translator>> = LazyLock::new(Arc::default);

/// The words of a request's validation messages: core's catalog as the request's panel translates
/// it, in the request's locale.
#[derive(Clone)]
pub(crate) struct Wording {
    translator: Arc<Translator>,
    locale: String,
}

impl Wording {
    /// The request's, or Halogen's own English outside a booted application.
    pub(crate) async fn current() -> Self {
        Self {
            translator: crate::panel::translator()
                .await
                .unwrap_or_else(|_| Arc::clone(&ENGLISH)),
            locale: i18n::locale(),
        }
    }

    /// Halogen's own English, as outside a panel.
    pub(crate) fn english() -> Self {
        Self {
            translator: Arc::clone(&ENGLISH),
            locale: i18n::FALLBACK.to_owned(),
        }
    }

    pub(crate) fn message(&self, key: &str) -> String {
        self.translator.message(&self.locale, key)
    }

    /// `rule`, whose failure reads `key`'s message.
    pub(crate) fn rule(&self, key: &str, rule: Rule) -> Rule {
        rule.message(self.message(key))
    }

    /// The form of `key`'s counted message that the locale's plural rules give `count`.
    pub(crate) fn count_message(&self, key: &str, count: u64) -> String {
        self.translator.plural_message(&self.locale, key, count)
    }
}

/// `message` with `attribute` in place of its `:attribute`, and of `:Attribute` and `:ATTRIBUTE` in their cases, as
/// Laravel's validator replaces them.
pub(crate) fn with_attribute(message: &str, attribute: &str) -> String {
    let mut chars = attribute.chars();
    let capitalized: String = chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default();
    message
        .replace(":attribute", attribute)
        .replace(":Attribute", &capitalized)
        .replace(":ATTRIBUTE", &attribute.to_uppercase())
}

/// The message of `key` in the request's locale, which a rule of Halogen's own words its failure
/// with.
pub(crate) async fn word(key: &'static str) -> String {
    crate::panel::message(key)
        .await
        .unwrap_or_else(|_| Wording::english().message(key))
}

/// The key of core's catalog that words the framework's rule of `kind`, as
/// `conformance/vectors/validation-messages.json` names it, or none for a kind whose rules Halogen
/// words itself.
pub(crate) fn key_of(kind: RuleKind) -> Option<&'static str> {
    Some(match kind {
        RuleKind::Required => "validation.required",
        RuleKind::Unique => "validation.unique",
        RuleKind::MaxLength => "validation.max.string",
        RuleKind::MinLength => "validation.min.string",
        RuleKind::Regex => "validation.regex",
        RuleKind::NotRegex => "validation.not_regex",
        RuleKind::StartsWith => "validation.starts_with",
        RuleKind::EndsWith => "validation.ends_with",
        RuleKind::DoesntStartWith => "validation.doesnt_start_with",
        RuleKind::DoesntEndWith => "validation.doesnt_end_with",
        RuleKind::Ascii => "validation.ascii",
        RuleKind::Ulid => "validation.ulid",
        RuleKind::MacAddress => "validation.mac_address",
        RuleKind::Ipv4 => "validation.ipv4",
        RuleKind::Ipv6 => "validation.ipv6",
        RuleKind::Email => "validation.email",
        RuleKind::Url => "validation.url",
        RuleKind::Numeric => "validation.numeric",
        RuleKind::Integer => "validation.integer",
        RuleKind::MinValue => "validation.min.numeric",
        RuleKind::MaxValue => "validation.max.numeric",
        RuleKind::MultipleOf => "validation.multiple_of",
        RuleKind::OneOf => "validation.in",
        RuleKind::MinItems => "validation.min.array",
        RuleKind::MaxItems => "validation.max.array",
        RuleKind::NotOneOf => "validation.not_in",
        RuleKind::Alpha => "validation.alpha",
        RuleKind::AlphaNum => "validation.alpha_num",
        RuleKind::AlphaDash => "validation.alpha_dash",
        RuleKind::Uuid => "validation.uuid",
        RuleKind::Ip => "validation.ip",
        RuleKind::Json => "validation.json",
        RuleKind::HexColor => "validation.hex_color",
        RuleKind::Confirmed => "validation.confirmed",
        RuleKind::Same => "validation.same",
        RuleKind::Different => "validation.different",
        RuleKind::Exists => "validation.exists",
        RuleKind::Gt => "validation.gt.numeric",
        RuleKind::Gte => "validation.gte.numeric",
        RuleKind::Lt => "validation.lt.numeric",
        RuleKind::Lte => "validation.lte.numeric",
        RuleKind::Date => "validation.date",
        RuleKind::After => "validation.after",
        RuleKind::AfterOrEqual => "validation.after_or_equal",
        RuleKind::Before => "validation.before",
        RuleKind::BeforeOrEqual => "validation.before_or_equal",
        RuleKind::Accepted => "validation.accepted",
        RuleKind::Declined => "validation.declined",
        RuleKind::Prohibited => "validation.prohibited",
        RuleKind::ProhibitedIf => "validation.prohibited_if",
        RuleKind::ProhibitedUnless => "validation.prohibited_unless",
        RuleKind::Prohibits => "validation.prohibits",
        RuleKind::Color
        | RuleKind::Phone
        | RuleKind::MinDate
        | RuleKind::MaxDate
        | RuleKind::AfterDate
        | RuleKind::BeforeDate
        | RuleKind::DisabledDates
        | RuleKind::MinTime
        | RuleKind::MaxTime
        | RuleKind::SliderBounds
        | RuleKind::Digits => return None,
    })
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use laravel::validation::{Rule, Rules, ValidationError};
    use serde_json::{Value, json};

    use super::*;

    fn vector() -> Value {
        serde_json::from_str(include_str!(
            "../../../../../conformance/vectors/validation-messages.json"
        ))
        .unwrap()
    }

    // A counted message has its forms under the key.
    fn has_message(key: &str) -> bool {
        let english = Wording::english();
        english.message(key) != key || english.message(&format!("{key}.other")) != format!("{key}.other")
    }

    #[test]
    fn the_catalog_holds_each_key_of_the_vector() {
        let vector = vector();
        let rules = vector["rules"].as_array().unwrap().iter().map(|rule| &rule["key"]);
        for key in rules.chain(vector["own"].as_array().unwrap()) {
            let key = key.as_str().unwrap();
            assert!(has_message(key), "core's catalog has no message of {key}");
        }
    }

    fn failure(rule: Rule, input: Value) -> String {
        let Value::Object(input) = input else {
            unreachable!("the input is an object");
        };
        let rules = Rules::new().field("x", [rule]).label("x", "headline");
        let mut validation = pin!(rules.validate(&input));
        let Poll::Ready(result) = validation.as_mut().poll(&mut Context::from_waker(Waker::noop())) else {
            panic!("validation waited");
        };
        match result {
            Err(ValidationError::Invalid(invalid)) => invalid.errors().values().flatten().cloned().collect(),
            other => panic!("the rule passed or failed to run: {other:?}"),
        }
    }

    // Each kind reads the vector's key, whose English is the framework's own message of the rule, word for word.
    #[test]
    fn each_rule_reads_the_frameworks_english_from_the_catalog() {
        let vector = vector();
        let keys: Vec<&str> = vector["rules"]
            .as_array()
            .unwrap()
            .iter()
            .map(|rule| rule["key"].as_str().unwrap())
            .collect();
        let date = |x: &str| json!({ "x": x, "other": "2026-02-01" });
        let cases = [
            (Some(RuleKind::Required), Rule::required(), json!({})),
            (None, Rule::required_with(["other"]), json!({ "other": "a" })),
            (Some(RuleKind::MaxLength), Rule::max_length(3), json!({ "x": "abcd" })),
            (Some(RuleKind::MinLength), Rule::min_length(5), json!({ "x": "abcd" })),
            (Some(RuleKind::MaxValue), Rule::max_value(3), json!({ "x": 4 })),
            (Some(RuleKind::MinValue), Rule::min_value(5), json!({ "x": 4 })),
            (Some(RuleKind::MaxItems), Rule::max_items(1), json!({ "x": ["a", "b"] })),
            (Some(RuleKind::MinItems), Rule::min_items(3), json!({ "x": ["a"] })),
            (Some(RuleKind::Regex), Rule::regex("^a$").unwrap(), json!({ "x": "b" })),
            (
                Some(RuleKind::NotRegex),
                Rule::not_regex("^a$").unwrap(),
                json!({ "x": "a" }),
            ),
            (
                Some(RuleKind::StartsWith),
                Rule::starts_with(["z"]),
                json!({ "x": "abc" }),
            ),
            (Some(RuleKind::EndsWith), Rule::ends_with(["z"]), json!({ "x": "abc" })),
            (
                Some(RuleKind::DoesntStartWith),
                Rule::doesnt_start_with(["a"]),
                json!({ "x": "abc" }),
            ),
            (
                Some(RuleKind::DoesntEndWith),
                Rule::doesnt_end_with(["c"]),
                json!({ "x": "abc" }),
            ),
            (Some(RuleKind::Ascii), Rule::ascii(), json!({ "x": "é" })),
            (Some(RuleKind::Alpha), Rule::alpha(), json!({ "x": "a1" })),
            (Some(RuleKind::AlphaNum), Rule::alpha_num(), json!({ "x": "a-1" })),
            (Some(RuleKind::AlphaDash), Rule::alpha_dash(), json!({ "x": "a b" })),
            (Some(RuleKind::Email), Rule::email(), json!({ "x": "nope" })),
            (Some(RuleKind::Url), Rule::url(["https"]), json!({ "x": "nope" })),
            (Some(RuleKind::Uuid), Rule::uuid(None), json!({ "x": "nope" })),
            (Some(RuleKind::Ulid), Rule::ulid(), json!({ "x": "nope" })),
            (Some(RuleKind::Ip), Rule::ip(), json!({ "x": "nope" })),
            (Some(RuleKind::Ipv4), Rule::ipv4(), json!({ "x": "::1" })),
            (Some(RuleKind::Ipv6), Rule::ipv6(), json!({ "x": "1.1.1.1" })),
            (Some(RuleKind::MacAddress), Rule::mac_address(), json!({ "x": "nope" })),
            (Some(RuleKind::Json), Rule::json(), json!({ "x": "{" })),
            (Some(RuleKind::HexColor), Rule::hex_color(), json!({ "x": "red" })),
            (Some(RuleKind::MultipleOf), Rule::multiple_of(3), json!({ "x": 4 })),
            (Some(RuleKind::Gt), Rule::gt("other"), json!({ "x": 1, "other": 5 })),
            (Some(RuleKind::Gte), Rule::gte("other"), json!({ "x": 1, "other": 5 })),
            (Some(RuleKind::Lt), Rule::lt("other"), json!({ "x": 9, "other": 5 })),
            (Some(RuleKind::Lte), Rule::lte("other"), json!({ "x": 9, "other": 5 })),
            (Some(RuleKind::Date), Rule::date(), json!({ "x": "nope" })),
            (Some(RuleKind::After), Rule::after("other"), date("2026-01-01")),
            (
                Some(RuleKind::AfterOrEqual),
                Rule::after_or_equal("other"),
                date("2026-01-01"),
            ),
            (Some(RuleKind::Before), Rule::before("other"), date("2026-03-01")),
            (
                Some(RuleKind::BeforeOrEqual),
                Rule::before_or_equal("other"),
                date("2026-03-01"),
            ),
            (Some(RuleKind::Accepted), Rule::accepted(), json!({ "x": false })),
            (Some(RuleKind::Declined), Rule::declined(), json!({ "x": true })),
            (Some(RuleKind::Prohibited), Rule::prohibited(), json!({ "x": "a" })),
            (
                Some(RuleKind::ProhibitedIf),
                Rule::prohibited_if("other", "yes"),
                json!({ "x": "a", "other": "yes" }),
            ),
            (
                Some(RuleKind::ProhibitedUnless),
                Rule::prohibited_unless("other", "yes"),
                json!({ "x": "a", "other": "no" }),
            ),
            (
                Some(RuleKind::Prohibits),
                Rule::prohibits(["other"]),
                json!({ "x": "a", "other": "b" }),
            ),
            (
                Some(RuleKind::Confirmed),
                Rule::confirmed(),
                json!({ "x": "a", "x_confirmation": "b" }),
            ),
            (
                Some(RuleKind::Same),
                Rule::same("other"),
                json!({ "x": "a", "other": "b" }),
            ),
            (
                Some(RuleKind::Different),
                Rule::different("other"),
                json!({ "x": "a", "other": "a" }),
            ),
            (Some(RuleKind::OneOf), Rule::one_of(["a"]), json!({ "x": "b" })),
            (Some(RuleKind::NotOneOf), Rule::not_one_of(["a"]), json!({ "x": "a" })),
        ];
        let english = Wording::english();
        for (kind, rule, input) in cases {
            let key = kind.and_then(key_of).unwrap_or("validation.required_with");
            assert!(keys.contains(&key), "the vector has no rule of {key}");
            let worded = rule.clone().message(english.message(key));
            assert_eq!(failure(worded, input.clone()), failure(rule, input), "{key}");
        }
    }
}
