use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::{Approval, Key, Proposal, Refusal, Reply, ToolError, Toolbox, truncated};
use crate::PanelUser;
use crate::ai::Operation;
use crate::records::{ResourceError, StaleRecord};
use crate::version::ExpectedVersion;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Arguments {
    resource: String,
    /// For a nested resource, the key of the parent record.
    parent: Option<Key>,
    /// The record's key.
    key: Key,
    /// The record's version, as it was read.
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
    let records = toolbox.records(&*resource);
    if approval.asks_every_write() && !approval.is_given().await? {
        let changes = match records
            .preview_update(&key, ExpectedVersion::of_program(Some(version)), values.clone())
            .await
        {
            Err(ResourceError::Stale(record)) => return Err(stale(*record, toolbox.reads(&*resource))),
            changes => changes?,
        };
        let label = toolbox.panel.trans("actions.save", &[]);
        let message = toolbox.panel.trans("ai.proposals.run", &[("action", &label)]);
        let writes = toolbox
            .writes(&*resource, label, vec![key], &changes)
            .await?
            .revealing(&values)
            .with_extra_inputs(records.extra_inputs(&values).await?);
        return Ok(Reply::Proposal(Proposal {
            message,
            deep_link: None,
            writes,
        }));
    }
    match records.update(&key, Some(version), values).await {
        Ok(saved) => {
            let about = format!("the record of `{slug}` that was saved");
            Ok(toolbox.saved(&*resource, slug, about, saved).await?.into())
        }
        Err(ResourceError::Stale(record)) => Err(stale(*record, toolbox.reads(&*resource))),
        Err(error) => Err(error.into()),
    }
}

fn stale(record: StaleRecord, reads: bool) -> Refusal {
    if !reads {
        return ToolError::new(
            "stale",
            "Someone saved the record after the version that you sent, so nothing was written.",
        )
        .with("version", record.version.unwrap_or_default())
        .into();
    }
    let current: Map<String, Value> = record
        .values
        .unwrap_or_default()
        .into_iter()
        .map(|(name, value)| (name, truncated(value)))
        .collect();
    ToolError::new(
        "stale",
        "Someone saved the record after the version that you sent, so nothing was written. Read its current values, \
         then update it again with its current version if the change still holds.",
    )
    .with("current", Value::Object(current))
    .with("version", record.version.unwrap_or_default())
    .into()
}
