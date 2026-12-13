//! `get-record`: one record as its View page shows it, with the version token that an update sends
//! back, and the related records that the model may read in turn.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::{Answer, Call, Failure, Key, ToolError, truncated};
use crate::ai::Operation;
use crate::http::PanelUser;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Arguments {
    /// The resource slug from describe-resources.
    resource: String,
    /// For a nested resource, the key of the parent record.
    parent: Option<Key>,
    /// The record key from list-records, get-record or search-records.
    key: Key,
    /// One attribute to read in full.
    field: Option<String>,
}

#[derive(Serialize, JsonSchema)]
#[serde(untagged)]
pub(super) enum Output {
    Field {
        resource: String,
        key: String,
        field: String,
        value: Value,
    },
    Record {
        resource: String,
        key: String,
        title: Option<String>,
        attributes: Map<String, Value>,
        version: Option<Value>,
        related: Vec<Related>,
    },
}

#[derive(Serialize, JsonSchema)]
pub(super) struct Related {
    field: &'static str,
    resource: String,
    key: String,
}

pub(super) async fn call<U: PanelUser>(call: &Call<'_, U>, arguments: Arguments) -> Result<Answer, Failure> {
    let Arguments {
        resource: slug,
        parent,
        key,
        field,
    } = arguments;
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
            value: super::payload(Output::Field {
                resource: slug,
                key: record.key,
                field,
                value,
            }),
        });
    }
    let attributes: Map<String, Value> = record
        .attributes
        .into_iter()
        .map(|(name, value)| (name, truncated(value)))
        .collect();
    let related = record
        .related
        .into_iter()
        .map(|related| Related {
            field: related.field,
            resource: related.resource,
            key: related.key,
        })
        .collect();
    Ok(Answer {
        about,
        value: super::payload(Output::Record {
            resource: slug,
            key: record.key,
            title: record.title,
            attributes,
            version: record.version,
            related,
        }),
    })
}
