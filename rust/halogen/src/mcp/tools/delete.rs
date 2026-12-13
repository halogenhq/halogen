//! `delete-record`: a record, deleted as the panel's `DeleteAction` deletes it, into the trash when
//! the resource soft-deletes its records, with its policy, hooks, events and log.

use rmcp::model::JsonObject;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Answer, Call, Failure, Key, key_schema, output, resource_schema, schema};
use crate::ai::Operation;
use crate::http::PanelUser;

pub(super) fn definition(slugs: &[&str]) -> (&'static str, &'static str, Value, Value) {
    (
        "Delete a record",
        "Deletes a record of a resource, as the admin panel's delete action does. Ask the user first.",
        schema(
            json!({ "resource": resource_schema(slugs), "key": key_schema() }),
            &["resource", "key"],
        ),
        output(json!({
            "resource": { "type": "string" },
            "key": { "type": "string" },
            "deleted": { "type": "boolean" },
        })),
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Arguments {
    resource: String,
    key: Key,
}

pub(super) async fn call<U: PanelUser>(call: &Call<'_, U>, arguments: JsonObject) -> Result<Answer, Failure> {
    let Arguments { resource: slug, key } = super::arguments(arguments)?;
    let key = key.into_text();
    let resource = call.resource(&slug, Operation::Delete).await?;
    call.exposed(resource).delete(&key).await?;
    Ok(Answer {
        about: format!("the record of `{slug}` that was deleted"),
        value: json!({ "resource": slug, "key": key, "deleted": true }),
    })
}
