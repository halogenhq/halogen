use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::{Answer, Key, Refusal, ToolError, Toolbox, truncated};
use crate::PanelUser;
use crate::ai::Operation;
use crate::offered;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Arguments {
    resource: String,
    /// For a nested resource, the key of the parent record.
    parent: Option<Key>,
    /// The record's key.
    key: Key,
    /// One attribute to read whole.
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
        url: Option<String>,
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

pub(super) async fn call<U: PanelUser>(toolbox: &Toolbox<'_, U>, arguments: Arguments) -> Result<Answer, Refusal> {
    let Arguments {
        resource: slug,
        parent,
        key,
        field,
    } = arguments;
    let resource = toolbox.resource(&slug, parent, Operation::Read).await?;
    let mut record = toolbox.records(&*resource).read(&key.into_text()).await?;
    let about = format!("the record `{}` of `{slug}`", record.key);
    if let Some(field) = field {
        let value = record.attributes.remove(&field).ok_or_else(|| {
            let attributes = offered::names("attributes", record.attributes.keys());
            ToolError::new(
                "invalid",
                format!("The record has no attribute `{field}` that you may read.{attributes}"),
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
    let url = toolbox
        .pages(&*resource, std::slice::from_ref(&record.key))
        .await?
        .pop()
        .flatten();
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
            url,
            attributes,
            version: record.version,
            related,
        }),
    })
}
