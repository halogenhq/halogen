use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Answer, Approval, Key, Proposal, Refusal, Reply, ToolError, Toolbox, Writes, links};
use crate::PanelUser;
use crate::action::{ActionName, DeleteAction};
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
    /// The version from get-record: the record is deleted only while it is at it.
    version: Option<Value>,
}

#[derive(Serialize, JsonSchema)]
pub(super) struct Output {
    resource: String,
    key: String,
    deleted: bool,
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
    } = arguments;
    let key = key.into_text();
    let resource = toolbox.resource(&slug, parent, Operation::Delete).await?;
    let records = toolbox.records(&*resource);
    if !approval.is_given().await? {
        // An approval deletes the record as it was proposed: at the version that the call sent, or else at its own.
        let version = match version {
            Some(version) => Some(version),
            None => records.read(&key).await?.version,
        };
        records.check_delete(&key, version.as_ref()).await.map_err(stale)?;
        let title = toolbox.named(&*resource, std::slice::from_ref(&key), 1).await?.join("");
        let label = toolbox.panel.trans("actions.delete", &[]);
        let message = toolbox.panel.trans(
            "ai.proposals.record",
            &[("action", &label), ("record", &format!("“{title}”"))],
        );
        let deep_link = links::of_record(toolbox.panel, &*resource, DeleteAction::NAME, &key);
        let restores = toolbox.restores(&*resource, std::slice::from_ref(&key)).await?;
        let writes = Writes {
            is_destructive: true,
            is_undoable: Some(restores),
            version,
            ..toolbox.writes(&*resource, label, vec![key], &[]).await?
        };
        return Ok(Reply::Proposal(Proposal {
            message,
            deep_link,
            writes,
        }));
    }
    records.delete(&key, version.as_ref()).await.map_err(stale)?;
    Ok(Answer {
        about: format!("the record of `{slug}` that was deleted"),
        value: super::payload(Output {
            resource: slug,
            key,
            deleted: true,
        }),
    }
    .into())
}

fn stale(error: ResourceError) -> Refusal {
    match error {
        ResourceError::Stale(_) => ToolError::new(
            "stale",
            "Someone saved the record after the version that you sent, so nothing was deleted. Read it again, then \
             delete it with its current version if it should still go.",
        )
        .into(),
        error => error.into(),
    }
}
