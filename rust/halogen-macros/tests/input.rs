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
    assert_eq!(
        Publish::decode(values(
            json!({ "publishedAt": "7", "note_text": "Ready", "author_name": "Ada" })
        ))
        .unwrap(),
        Publish {
            published_at: Some(7),
            note: "Ready".into(),
            author: Byline {
                author_name: "Ada".into(),
            },
        }
    );
}

#[derive(Input, Serialize, Deserialize, Debug, PartialEq)]
struct Reviewer {
    #[serde(rename(serialize = "userId", deserialize = "user_id"))]
    user_id: i64,
    #[serde(skip)]
    seen: bool,
}

#[derive(Input, Serialize, Deserialize, Debug, PartialEq)]
struct Review {
    #[serde(flatten)]
    reviewer: Reviewer,
    rating: i64,
}

#[derive(Input, Serialize, Deserialize, Debug, PartialEq)]
struct Assignment {
    #[serde(flatten)]
    review: Review,
    note: Option<String>,
}

fn values(value: serde_json::Value) -> serde_json::Map<String, serde_json::Value> {
    match value {
        serde_json::Value::Object(values) => values,
        _ => unreachable!(),
    }
}

#[test]
fn a_flattened_input_normalizes_under_the_names_it_deserializes_by() {
    let assignment = Assignment::decode(values(json!({ "user_id": "7", "rating": "4", "note": "Soon" }))).unwrap();
    assert_eq!(
        assignment,
        Assignment {
            review: Review {
                reviewer: Reviewer {
                    user_id: 7,
                    seen: false,
                },
                rating: 4,
            },
            note: Some("Soon".into()),
        }
    );
}

#[test]
fn an_invalid_value_of_a_flattened_input_is_its_fields_error_beside_the_others() {
    let error = Assignment::decode(values(json!({ "user_id": "seven", "rating": "four" }))).unwrap_err();
    assert_eq!(error.status().as_u16(), 422);
    let invalid = error
        .downcast_ref::<laravel::validation::InvalidInput>()
        .expect("the fields' errors");
    assert!(invalid.errors().contains_key("user_id"), "{error}");
    assert!(invalid.errors().contains_key("rating"), "{error}");
}
