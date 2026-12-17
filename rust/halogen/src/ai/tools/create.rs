use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::{Answer, Key, Refusal, Toolbox};
use crate::PanelUser;
use crate::ai::Operation;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Arguments {
    /// The resource slug from describe-resources.
    resource: String,
    /// For a nested resource, the key of the parent record.
    parent: Option<Key>,
    /// The fields to save, by name.
    values: Map<String, Value>,
}

pub(super) async fn call<U: PanelUser>(toolbox: &Toolbox<'_, U>, arguments: Arguments) -> Result<Answer, Refusal> {
    let Arguments {
        resource: slug,
        parent,
        values,
    } = arguments;
    let resource = toolbox.resource(&slug, parent, Operation::Create).await?;
    let saved = toolbox.records(&*resource).create(values).await?;
    Ok(Answer {
        about: format!("the record that was created in `{slug}`"),
        value: super::payload(super::Saved {
            resource: slug,
            key: saved.key,
            title: saved.title,
        }),
    })
}
