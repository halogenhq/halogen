use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::{Answer, Approval, Key, Proposal, Refusal, Reply, Toolbox, Writes};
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

pub(super) async fn call<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    arguments: Arguments,
    approval: &dyn Approval,
) -> Result<Reply, Refusal> {
    let Arguments {
        resource: slug,
        parent,
        values,
    } = arguments;
    let resource = toolbox.resource(&slug, parent, Operation::Create).await?;
    let exposed = toolbox.exposed(&*resource);
    if approval.asks_every_write() && !approval.is_given().await? {
        let changes = exposed.preview_create(values).await?;
        let label = toolbox.panel.trans("actions.create", &[]);
        let message = toolbox.panel.trans("ai.proposals.run", &[("action", &label)]);
        return Ok(Reply::Proposal(Proposal {
            message,
            deep_link: None,
            writes: Writes {
                label,
                resource: Some(slug),
                changes,
                ..Writes::default()
            },
        }));
    }
    let saved = exposed.create(values).await?;
    Ok(Answer {
        about: format!("the record that was created in `{slug}`"),
        value: super::payload(super::Saved {
            resource: slug,
            key: saved.key,
            title: saved.title,
        }),
    }
    .into())
}
