use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Answer, Approval, Key, Proposal, Refusal, Reply, Toolbox};
use crate::PanelUser;
use crate::action::{ActionName, DeleteAction};
use crate::ai::Operation;
use crate::schema::ActionItem;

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
    let exposed = toolbox.exposed(&*resource);
    if !approval.is_given().await? {
        exposed.check_delete(&key).await?;
        let title = exposed.titles(std::slice::from_ref(&key), 1).await?.join("");
        let label = toolbox.panel.trans("actions.delete", &[]);
        let message = toolbox.panel.trans(
            "ai.proposals.record",
            &[("action", &label), ("record", &format!("“{title}”"))],
        );
        let declared = resource.schema().declared();
        let opens_modal = declared
            .table
            .record_actions
            .iter()
            .flat_map(ActionItem::actions)
            .any(|row| row.name == DeleteAction::NAME && !row.in_modal && row.requires_confirmation);
        let deep_link = opens_modal.then(|| {
            let list = toolbox.panel.url(&format!("/{}", resource.identity().slug()));
            crate::macro_support::action_url(list, DeleteAction::NAME, key.as_str())
        });
        return Ok(Reply::Proposal(Proposal { message, deep_link }));
    }
    exposed.delete(&key, None).await?;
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
