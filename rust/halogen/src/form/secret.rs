use std::fmt;

use schemars::Schema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::input::FormValue;
use super::json_schema::schema;

/// Text that a form takes and never shows back, such as a payment gateway's key.
///
/// Every field of a `Secret` treats it as a password: a page never sends it to the browser, a blank
/// input keeps the value that it had, and the activity log masks it. A [`TextInput`](super::TextInput)
/// masks it by its type. Its debug output is `Secret([redacted])`, and it has no `Display`.
///
/// It serializes as its text, which a page's form and store need. A store that keeps it in the
/// database encrypts it there, as the Settings plugin does. A model's column that holds a secret is a
/// [`laravel::crypt::Encrypted`] instead, which the database stores encrypted and the log redacts.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Secret(String);

impl Secret {
    /// A secret that holds `value`.
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// The text, to hand to whatever needs it, such as a client of the gateway.
    pub fn expose(&self) -> &str {
        &self.0
    }

    /// Whether the secret holds no text.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret([redacted])")
    }
}

/// The text that the form sends, which no read returns.
impl FormValue for Secret {
    type Input = Secret;

    fn decode(value: Value) -> Option<Secret> {
        match value {
            Value::String(text) => Some(Secret(text)),
            _ => None,
        }
    }

    fn encode(input: Secret) -> Value {
        Value::String(input.0)
    }

    fn json_schema() -> Schema {
        schema(json!({ "type": "string", "writeOnly": true }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_debug_output_and_the_schema_keep_the_text_out() {
        let secret = Secret::new("sk_live_1");
        assert_eq!(format!("{secret:?}"), "Secret([redacted])");
        assert_eq!(format!("{:?}", Some(secret.clone())), "Some(Secret([redacted]))");
        assert_eq!(
            Secret::json_schema().as_value(),
            &json!({ "type": "string", "writeOnly": true })
        );
        assert_eq!(
            Option::<Secret>::json_schema().as_value(),
            &json!({ "type": ["string", "null"], "writeOnly": true })
        );
    }

    #[test]
    fn it_reads_and_writes_its_text() {
        let secret: Secret = serde_json::from_value(json!("sk_live_1")).unwrap();
        assert_eq!(secret.expose(), "sk_live_1");
        assert_eq!(serde_json::to_value(&secret).unwrap(), json!("sk_live_1"));
        assert_eq!(Secret::decode(json!(1)), None);
        assert!(Secret::default().is_empty());
    }
}
