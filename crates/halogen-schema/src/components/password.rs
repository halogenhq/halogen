use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, is_false};

/// A masked input for a password, which the record never fills and which is hashed on save.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Password {
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether a button shows and hides the typed password.
    #[serde(default, skip_serializing_if = "is_false")]
    pub revealable: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_length: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_length: Option<usize>,
    /// A regex that the whole value must match, as the input's `pattern` checks it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
}

builtin!(Password);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::field::field;
    use crate::tests::round_trip;
    use crate::{BuiltinComponent, Component, Operation};

    #[test]
    fn round_trips_and_converts_into_an_open_component() {
        let password = BuiltinComponent::Password(Password {
            field: FieldBase {
                required_on: vec![Operation::Create],
                hidden_on: vec![Operation::Edit],
                ..field("password")
            },
            revealable: true,
            min_length: Some(8),
            ..Password::default()
        });
        let expected = json!({
            "component": "Password",
            "name": "password",
            "label": "Label",
            "required": false,
            "requiredOn": ["create"],
            "hiddenOn": ["edit"],
            "revealable": true,
            "minLength": 8,
        });
        assert_eq!(round_trip(password.clone()), expected);
        assert_eq!(serde_json::to_value(Component::from(password)).unwrap(), expected);
        let plain = round_trip(BuiltinComponent::Password(Password {
            field: field("secret"),
            ..Password::default()
        }));
        assert!(plain.get("revealable").is_none());
    }
}
