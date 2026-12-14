//! `#[derive(Input)]` on a form's struct: the JSON schema of its fields.

use halogen::Input;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Input, Serialize, Deserialize)]
struct Greeting {
    name: String,
    #[serde(default)]
    message: Option<String>,
}

#[test]
fn a_derived_input_describes_its_fields() {
    assert_eq!(
        Greeting::json_schema().to_value(),
        json!({
            "type": "object",
            "properties": {
                "name": { "type": "string" },
                "message": { "type": ["string", "null"] },
            },
            "required": ["name"],
            "additionalProperties": false,
        })
    );
}
