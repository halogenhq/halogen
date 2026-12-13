//! `delete-record`: a record, deleted as the panel's `DeleteAction` deletes it, into the trash when
//! the resource soft-deletes its records, with its policy, hooks, events and log, once the user
//! confirms it (D49).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Answer, Call, Failure, Key, Tool};
use crate::action::{ActionName, DeleteAction};
use crate::ai::Operation;
use crate::http::PanelUser;
use crate::mcp::confirmation::{self, Ask};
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

pub(super) async fn call<U: PanelUser>(call: &Call<'_, U>, arguments: Arguments) -> Result<Answer, Failure> {
    let Arguments {
        resource: slug,
        parent,
        key,
    } = arguments;
    let key = key.into_text();
    let resource = call.resource(&slug, parent, Operation::Delete).await?;
    let exposed = call.exposed(&*resource);
    if !confirmation::is_accepted(call, Tool::DeleteRecord).await? {
        exposed.check_delete(&key).await?;
        let title = exposed.titles(std::slice::from_ref(&key), 1).await?.join("");
        let label = call.panel.trans("actions.delete", &[]);
        let message = call.panel.trans(
            "mcp.confirmation.record",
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
            let list = call.panel.url(&format!("/{}", resource.identity().slug()));
            crate::macro_support::action_url(list, DeleteAction::NAME, key.as_str())
        });
        return Err(confirmation::ask(call, Tool::DeleteRecord, Ask { message, deep_link }));
    }
    exposed.delete(&key, None).await?;
    Ok(Answer {
        about: format!("the record of `{slug}` that was deleted"),
        value: super::payload(Output {
            resource: slug,
            key,
            deleted: true,
        }),
    })
}
