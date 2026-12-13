//! `create-record`: a record, created through the resource's own create, with its policy, its form's
//! validation, hooks and transaction, and its write events, whose origin names the client.

use rmcp::model::JsonObject;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use super::{Answer, Call, Failure, Key, output, parent_schema, resource_schema, schema};
use crate::ai::Operation;
use crate::http::PanelUser;

pub(super) fn definition(slugs: &[&str]) -> (&'static str, &'static str, Value, Value) {
    (
        "Create a record",
        "Creates a record of a resource from `values`, by field name, as the JSON Schema of the resource's `create` \
         in describe-resources describes them. Invalid values answer each field's error, and nothing is written.",
        schema(
            json!({
                "resource": resource_schema(slugs),
                "parent": parent_schema(),
                "values": { "type": "object", "description": "The record's values, by field name." },
            }),
            &["resource", "values"],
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
    values: Map<String, Value>,
}

pub(super) async fn call<U: PanelUser>(call: &Call<'_, U>, arguments: JsonObject) -> Result<Answer, Failure> {
    let Arguments {
        resource: slug,
        parent,
        values,
    } = super::arguments(arguments)?;
    let resource = call.resource(&slug, parent, Operation::Create).await?;
    let saved = call.exposed(&*resource).create(values).await?;
    Ok(Answer {
        about: format!("the record that was created in `{slug}`"),
        value: json!({ "resource": slug, "key": saved.key, "title": saved.title }),
    })
}
