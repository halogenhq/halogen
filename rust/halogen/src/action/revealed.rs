use crate::form::Secret;
use crate::i18n::Label;
use crate::schema;

/// The values that a run shows once, such as a key that it just made, which
/// [`ActionResult::reveal`](super::ActionResult::reveal) opens in a dialog with a button that copies
/// each:
///
/// ```ignore
/// RevealedValues::new("API key rotated")
///     .description("The old key works for another hour")
///     .value("API key", key)
/// ```
///
/// Its `Debug` output leaves the values out.
#[derive(Debug, Clone)]
pub struct RevealedValues {
    title: String,
    description: Option<String>,
    values: Vec<(String, Secret)>,
}

impl RevealedValues {
    /// The dialog titled `title`, which [`value`](Self::value) fills.
    pub fn new(title: impl Into<Label>) -> Self {
        Self {
            title: title.into().text(),
            description: None,
            values: Vec::new(),
        }
    }

    /// The sentence under the title, in place of "Copy this now: it won't be shown again".
    pub fn description(mut self, description: impl Into<Label>) -> Self {
        self.description = Some(description.into().text());
        self
    }

    /// Adds `value` under `label`, such as "API key", after those before it.
    pub fn value(mut self, label: impl Into<Label>, value: impl Into<String>) -> Self {
        self.values.push((label.into().text(), Secret::new(value)));
        self
    }

    pub(super) fn to_schema(&self) -> laravel::Result<schema::RevealedValues> {
        if self.values.is_empty() {
            return Err(laravel::Error::msg(
                "the action reveals no value: add one with `RevealedValues::value`",
            ));
        }
        let values = self.values.iter().map(|(label, value)| schema::RevealedValue {
            label: label.clone(),
            value: value.expose().to_owned(),
        });
        Ok(schema::RevealedValues {
            title: self.title.clone(),
            description: self.description.clone(),
            values: values.collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_log_of_revealed_values_has_none_of_them() {
        let revealed = RevealedValues::new("API key rotated").value("API key", "key_live_1");
        let result = super::super::ActionResult::reveal(revealed.clone());
        for logged in [format!("{revealed:?}"), format!("{result:?}")] {
            assert!(logged.contains("API key") && !logged.contains("key_live_1"), "{logged}");
        }
    }

    #[test]
    fn revealed_values_keep_their_order_and_need_one() {
        let revealed = RevealedValues::new("Webhook added")
            .description("Your server needs both")
            .value("URL", "https://example.com/hooks/1")
            .value("Signing secret", "whsec_1");
        assert_eq!(
            serde_json::to_value(revealed.to_schema().unwrap()).unwrap(),
            json!({
                "title": "Webhook added",
                "description": "Your server needs both",
                "values": [
                    { "label": "URL", "value": "https://example.com/hooks/1" },
                    { "label": "Signing secret", "value": "whsec_1" }
                ]
            })
        );
        assert!(RevealedValues::new("Nothing").to_schema().is_err());
    }
}
