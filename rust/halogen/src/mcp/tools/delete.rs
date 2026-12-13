//! `delete-record`: a record, deleted as the panel's `DeleteAction` deletes it, into the trash when
//! the resource soft-deletes its records, with its policy, hooks, events and log, once the user
//! confirms it (D49).

use rmcp::model::JsonObject;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Answer, Call, Failure, Key, Tool, key_schema, output, parent_schema, resource_schema, schema};
use crate::action::{ActionName, DeleteAction};
use crate::ai::Operation;
use crate::http::PanelUser;
use crate::mcp::confirmation::{self, Ask};
use crate::schema::ActionItem;

pub(super) fn definition(slugs: &[&str]) -> (&'static str, &'static str, Value, Value) {
    (
        "Delete a record",
        "Deletes a record of a resource, as the admin panel's delete action does, once the user confirms it.",
        schema(
            json!({ "resource": resource_schema(slugs), "parent": parent_schema(), "key": key_schema() }),
            &["resource", "key"],
        ),
        output(json!({
            "resource": { "type": "string" },
            "key": { "type": "string" },
            "deleted": { "type": "boolean" },
        })),
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Arguments {
    resource: String,
    parent: Option<Key>,
    key: Key,
}

pub(super) async fn call<U: PanelUser>(call: &Call<'_, U>, raw: JsonObject) -> Result<Answer, Failure> {
    let Arguments {
        resource: slug,
        parent,
        key,
    } = super::arguments(raw.clone())?;
    let key = key.into_text();
    let resource = call.resource(&slug, parent, Operation::Delete).await?;
    let exposed = call.exposed(&*resource);
    if !confirmation::is_accepted(call, Tool::DeleteRecord, &raw).await? {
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
        return Err(confirmation::ask(
            call,
            Tool::DeleteRecord,
            &raw,
            Ask { message, deep_link },
        ));
    }
    exposed.delete(&key, None).await?;
    Ok(Answer {
        about: format!("the record of `{slug}` that was deleted"),
        value: json!({ "resource": slug, "key": key, "deleted": true }),
    })
}
