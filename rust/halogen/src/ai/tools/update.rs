use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::{Answer, Approval, Key, Proposal, Refusal, Reply, ToolError, Toolbox, Writes, truncated};
use crate::PanelUser;
use crate::ai::Operation;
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

pub(super) async fn call<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    arguments: Arguments,
    approval: &dyn Approval,
) -> Result<Reply, Refusal> {
    let Arguments {
        resource: slug,
        parent,
        key,
        version,
        values,
    } = arguments;
    let key = key.into_text();
    let resource = toolbox.resource(&slug, parent, Operation::Update).await?;
    let exposed = toolbox.exposed(&*resource);
    if approval.asks_every_write() && !approval.is_given().await? {
        let changes = match exposed.preview_update(&key, version, values).await {
            Err(error) if error.status().as_u16() == 409 => return Err(stale(Map::new(), Value::Null)),
            changes => changes?,
        };
        let titles = exposed.titles(std::slice::from_ref(&key), 1).await?;
        let label = toolbox.panel.trans("actions.save", &[]);
        let message = toolbox.panel.trans("ai.proposals.run", &[("action", &label)]);
        return Ok(Reply::Proposal(Proposal {
            message,
            deep_link: None,
            writes: Writes {
                label,
                resource: Some(slug),
                keys: vec![key],
                titles,
                changes,
                is_destructive: false,
            },
        }));
    }
    match exposed.update(&key, version, values).await? {
        Updated::Saved(saved) => Ok(Answer {
            about: format!("the record of `{slug}` that was saved"),
            value: super::payload(super::Saved {
                resource: slug,
                key: saved.key,
                title: saved.title,
            }),
        }
        .into()),
        Updated::Stale { values, version } => Err(stale(values, version)),
    }
}

fn stale(values: Map<String, Value>, version: Value) -> Refusal {
    let current: Map<String, Value> = values
        .into_iter()
        .map(|(name, value)| (name, truncated(value)))
        .collect();
    ToolError::new(
        "stale",
        "Someone saved the record after the version that you sent, so nothing was written. Read its current values, \
         then update it again with its current version if the change still holds.",
    )
    .with("current", Value::Object(current))
    .with("version", version)
    .into()
}
