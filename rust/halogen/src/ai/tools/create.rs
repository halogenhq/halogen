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
    let records = toolbox.records(&*resource);
    if approval.asks_every_write() && !approval.is_given().await? {
        let changes = records.preview_create(values.clone()).await?;
        let label = toolbox.panel.trans("actions.create", &[]);
        let message = toolbox.panel.trans("ai.proposals.run", &[("action", &label)]);
        let summary = toolbox.panel.trans(
            "assistant.proposal.summary.create",
            &[("action", &label), ("label", &resource.identity().model_label())],
        );
        let writes = Writes {
            summary,
            ..toolbox.writes(&*resource, label, Vec::new(), &changes).await?
        }
        .revealing(&values)
        .with_extra_inputs(records.extra_inputs(&values).await?);
        return Ok(Reply::Proposal(Proposal {
            message,
            deep_link: None,
            writes,
        }));
    }
    let saved = records.create(values).await?;
    Ok(Answer {
        about: format!("the record that was created in `{slug}`"),
        value: super::payload(super::Saved {
            resource: slug,
            key: saved.key,
            title: saved.title.filter(|_| toolbox.reads(&*resource)),
        }),
    }
    .into())
}
