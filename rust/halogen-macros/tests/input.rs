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

#[derive(Input, Serialize, Deserialize, Debug, PartialEq)]
struct Byline {
    author_name: String,
}

#[derive(Input, Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
struct Publish {
    published_at: Option<i64>,
    #[serde(rename = "note_text")]
    note: String,
    #[serde(flatten)]
    author: Byline,
}

#[test]
fn a_derived_input_names_its_keys_as_serde_does() {
    use halogen::ModelColumn;

    assert_eq!(ModelColumn::<Publish>::name(&Publish::published_at), "publishedAt");
    assert_eq!(ModelColumn::<Publish>::name(&Publish::note), "note_text");
    assert_eq!(ModelColumn::<Publish>::name(&Byline::author_name), "author_name");
    assert!(!ModelColumn::<Publish>::is_extra_input(&Byline::author_name));
    assert_eq!(
        Publish::json_schema().to_value(),
        json!({
            "type": "object",
            "properties": {
                "publishedAt": { "type": ["integer", "null"] },
                "note_text": { "type": "string" },
                "author_name": { "type": "string" },
            },
            "required": ["note_text", "author_name"],
            "additionalProperties": false,
        })
    );
    let values = json!({ "publishedAt": "7", "note_text": "Ready", "author_name": "Ada" });
    let serde_json::Value::Object(values) = values else {
        unreachable!();
    };
    assert_eq!(
        Publish::decode(values).unwrap(),
        Publish {
            published_at: Some(7),
            note: "Ready".into(),
            author: Byline {
                author_name: "Ada".into(),
            },
        }
    );
}
