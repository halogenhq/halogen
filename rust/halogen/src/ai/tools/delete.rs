use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Answer, Approval, Key, Proposal, Refusal, Reply, Toolbox, Writes, links};
use crate::PanelUser;
use crate::action::{ActionName, DeleteAction};
use crate::ai::Operation;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Arguments {
    /// The resource slug from describe-resources.
    resource: String,
    /// For a nested resource, the key of the parent record.
    parent: Option<Key>,
    /// The record key from list-records, get-record or search-records.
    key: Key,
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
    } = arguments;
    let key = key.into_text();
    let resource = toolbox.resource(&slug, parent, Operation::Delete).await?;
    let records = toolbox.records(&*resource);
    if !approval.is_given().await? {
        records.check_delete(&key, None).await?;
        let title = records.titles(std::slice::from_ref(&key), 1).await?.join("");
        let label = toolbox.panel.trans("actions.delete", &[]);
        let message = toolbox.panel.trans(
            "ai.proposals.record",
            &[("action", &label), ("record", &format!("“{title}”"))],
        );
        let deep_link = links::of_record(toolbox.panel, &*resource, DeleteAction::NAME, &key);
        let writes = Writes {
            is_destructive: true,
            ..toolbox.writes(&*resource, label, vec![key], &[]).await?
        };
        return Ok(Reply::Proposal(Proposal {
            message,
            deep_link,
            writes,
        }));
    }
    records.delete(&key, None).await?;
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
