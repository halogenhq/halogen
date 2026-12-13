//! `update-record`: some fields of a record, saved alone through the resource's own update, once
//! the record is still at the version that the model read (D24).

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::{Answer, Call, Failure, Key, ToolError, truncated};
use crate::ai::Operation;
use crate::http::PanelUser;
use crate::resource::exposed::Updated;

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

pub(super) async fn call<U: PanelUser>(call: &Call<'_, U>, arguments: Arguments) -> Result<Answer, Failure> {
    let Arguments {
        resource: slug,
        parent,
        key,
        version,
        values,
    } = arguments;
    let resource = call.resource(&slug, parent, Operation::Update).await?;
    match call
        .exposed(&*resource)
        .update(&key.into_text(), version, values)
        .await?
    {
        Updated::Saved(saved) => Ok(Answer {
            about: format!("the record of `{slug}` that was saved"),
            value: super::payload(super::Saved {
                resource: slug,
                key: saved.key,
                title: saved.title,
            }),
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
