//! `update-record`: some fields of a record, saved alone through the resource's own update, once
//! the record is still at the version that the model read (D24).

use rmcp::model::JsonObject;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use super::{
    Answer, Call, Failure, Key, ToolError, key_schema, output, parent_schema, resource_schema, schema, truncated,
};
use crate::ai::Operation;
use crate::http::PanelUser;
use crate::resource::exposed::Updated;

pub(super) fn definition(slugs: &[&str]) -> (&'static str, &'static str, Value, Value) {
    (
        "Update a record",
        "Saves the fields in `values` of a record, and leaves its others as they are, as the JSON Schema of the \
         resource's `update` in describe-resources describes them. `version` is the one get-record gave: when \
         someone saved the record since, nothing is written, and the error holds the record's current values and \
         version to read before you try again. Invalid values answer each field's error.",
        schema(
            json!({
                "resource": resource_schema(slugs),
                "parent": parent_schema(),
                "key": key_schema(),
                "version": { "description": "The record's version, as get-record gave it." },
                "values": { "type": "object", "description": "The fields to save, by name." },
            }),
            &["resource", "key", "version", "values"],
        ),
        output(json!({
            "resource": { "type": "string" },
            "key": { "type": "string" },
            "title": { "type": ["string", "null"] },
        })),
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Arguments {
    resource: String,
    parent: Option<Key>,
    key: Key,
    version: Value,
    values: Map<String, Value>,
}

pub(super) async fn call<U: PanelUser>(call: &Call<'_, U>, arguments: JsonObject) -> Result<Answer, Failure> {
    let Arguments {
        resource: slug,
        parent,
        key,
        version,
        values,
    } = super::arguments(arguments)?;
    let resource = call.resource(&slug, parent, Operation::Update).await?;
    match call
        .exposed(&*resource)
        .update(&key.into_text(), version, values)
        .await?
    {
        Updated::Saved(saved) => Ok(Answer {
            about: format!("the record of `{slug}` that was saved"),
            value: json!({ "resource": slug, "key": saved.key, "title": saved.title }),
        }),
        Updated::Stale { values, version } => {
            let current: Map<String, Value> = values
                .into_iter()
                .map(|(name, value)| (name, truncated(value)))
                .collect();
            Err(ToolError::new(
                "stale",
                "Someone saved the record after the version that you sent, so nothing was written. Read its current \
                 values, then update it again with its current version if the change still holds.",
            )
            .with("current", Value::Object(current))
            .with("version", version)
            .into())
        }
    }
}
