use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::{Answer, Key, Refusal, ToolError, Toolbox, truncated};
use crate::PanelUser;
use crate::ai::Operation;
use crate::records::ResourceError;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Arguments {
    /// The resource slug from describe-resources.
    resource: String,
    /// For a nested resource, the key of the parent record.
    parent: Option<Key>,
    /// The record key from list-records, get-record or search-records.
    key: Key,
    /// The version from get-record.
    version: Value,
    /// The fields to save, by name.
    values: Map<String, Value>,
}

pub(super) async fn call<U: PanelUser>(toolbox: &Toolbox<'_, U>, arguments: Arguments) -> Result<Answer, Refusal> {
    let Arguments {
        resource: slug,
        parent,
        key,
        version,
        values,
    } = arguments;
    let resource = toolbox.resource(&slug, parent, Operation::Update).await?;
    let updated = toolbox
        .records(&*resource)
        .update(&key.into_text(), Some(version), values)
        .await;
    match updated {
        Ok(saved) => Ok(Answer {
            about: format!("the record of `{slug}` that was saved"),
            value: super::payload(super::Saved {
                resource: slug,
                key: saved.key,
                title: saved.title,
            }),
        }),
        Err(ResourceError::Stale(stale)) => {
            let current: Map<String, Value> = stale
                .values
                .unwrap_or_default()
                .into_iter()
                .map(|(name, value)| (name, truncated(value)))
                .collect();
            Err(ToolError::new(
                "stale",
                "Someone saved the record after the version that you sent, so nothing was written. Read its current \
                 values, then update it again with its current version if the change still holds.",
            )
            .with("current", Value::Object(current))
            .with("version", stale.version.unwrap_or_default())
            .into())
        }
        Err(error) => Err(error.into()),
    }
}
