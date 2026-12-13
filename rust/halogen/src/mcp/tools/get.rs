//! `get-record`: one record as its View page shows it, with the version token that an update sends
//! back, and the related records that the model may read in turn.

use rmcp::model::JsonObject;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use super::{
    Answer, Call, Failure, Key, ToolError, key_schema, output, parent_schema, resource_schema, schema, truncated,
};
use crate::ai::Operation;
use crate::http::PanelUser;

pub(super) fn definition(slugs: &[&str]) -> (&'static str, &'static str, Value, Value) {
    (
        "Get a record",
        "Reads one record of a resource as the admin panel's View page shows it, with its `version`, which \
         update-record takes, and the related records that get-record reads in turn. Long texts come cut, with \
         their length: name one attribute in `field` to read it whole.",
        schema(
            json!({
                "resource": resource_schema(slugs),
                "parent": parent_schema(),
                "key": key_schema(),
                "field": { "type": "string", "description": "One attribute to read whole." },
            }),
            &["resource", "key"],
        ),
        output(json!({
            "resource": { "type": "string" },
            "key": { "type": "string" },
            "title": { "type": ["string", "null"] },
            "attributes": { "type": "object" },
            "version": { "description": "The record's version, which update-record sends back." },
            "related": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "field": { "type": "string" },
                        "resource": { "type": "string" },
                        "key": { "type": "string" },
                    },
                },
            },
            "field": { "type": "string" },
            "value": {},
        })),
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Arguments {
    resource: String,
    parent: Option<Key>,
    key: Key,
    field: Option<String>,
}

pub(super) async fn call<U: PanelUser>(call: &Call<'_, U>, arguments: JsonObject) -> Result<Answer, Failure> {
    let Arguments {
        resource: slug,
        parent,
        key,
        field,
    } = super::arguments(arguments)?;
    let resource = call.resource(&slug, parent, Operation::Read).await?;
    let mut record = call.exposed(&*resource).read(&key.into_text()).await?;
    let about = format!("the record `{}` of `{slug}`", record.key);
    if let Some(field) = field {
        let value = record.attributes.remove(&field).ok_or_else(|| {
            ToolError::new(
                "invalid",
                format!(
                    "The record has no attribute `{field}` that you may read: get-record without `field` lists them."
                ),
            )
        })?;
        return Ok(Answer {
            about,
            value: json!({ "resource": slug, "key": record.key, "field": field, "value": value }),
        });
    }
    let attributes: Map<String, Value> = record
        .attributes
        .into_iter()
        .map(|(name, value)| (name, truncated(value)))
        .collect();
    let related: Vec<Value> = record
        .related
        .iter()
        .map(|related| json!({ "field": related.field, "resource": related.resource, "key": related.key }))
        .collect();
    Ok(Answer {
        about,
        value: json!({
            "resource": slug,
            "key": record.key,
            "title": record.title,
            "attributes": attributes,
            "version": record.version,
            "related": related,
        }),
    })
}
