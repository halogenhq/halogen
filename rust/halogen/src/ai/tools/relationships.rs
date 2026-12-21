use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

use super::run_action::Output;
use super::{Answer, Approval, Key, Proposal, Refusal, Reply, ToolError, Toolbox, Writes};
use crate::action::run::RunInput;
use crate::action::{BulkOutcome, RecordOutcome};
use crate::ai::Operation;
use crate::broadcast::gathered;
use crate::relation_manager::ManagerAction;
use crate::resource::engine::managers::BoundRelation;
use crate::resource::key_segment;
use crate::schema::{ActionItem, BuiltinActionName};
use crate::{PanelUser, Resource};

/// What run-action changes of a relation: the record whose relation it is, the related records and the join row's
/// values of an attach.
pub(super) struct Change {
    pub(super) slug: String,
    pub(super) parent: Option<Key>,
    pub(super) relation: String,
    pub(super) record: Key,
    pub(super) action: String,
    pub(super) keys: Vec<String>,
    pub(super) input: Map<String, Value>,
}

/// The relations of `resource` whose managers the user reaches, each with the actions that link and unlink.
pub(super) async fn reached<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    resource: &dyn Resource<U>,
) -> laravel::Result<Vec<(&'static str, Vec<&'static str>)>> {
    let mut reached = Vec::new();
    for registered in resource.schema().relation_managers() {
        let manager = registered.manager();
        let relation = manager.relationship();
        if toolbox
            .can(resource, Operation::Relationship(relation))
            .await?
            .is_allowed()
        {
            reached.push((relation, manager.link_actions()));
        }
    }
    Ok(reached)
}

/// Whether running `action` unlinks records, which waits for the user's confirmation, as the panel's modal asks it.
pub(super) fn unlinks(action: &str) -> bool {
    action == BuiltinActionName::Detach.as_str() || action == BuiltinActionName::Dissociate.as_str()
}

// The manager is bound as the record's edit page binds it, and the related policy decides on each record, as the
// HTTP API's relationships do.
pub(super) async fn call<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    change: Change,
    approval: &dyn Approval,
) -> Result<Reply, Refusal> {
    let Change {
        slug,
        parent,
        relation,
        record,
        action,
        keys,
        input,
    } = change;
    if keys.is_empty() {
        return Err(invalid("name the related records in `keys`."));
    }
    let parent_key = parent.clone().map(Key::into_text);
    let resource = toolbox
        .resource(&slug, parent, Operation::Relationship(&relation))
        .await?;
    let registered = resource
        .schema()
        .relation_managers()
        .iter()
        .map(|registered| registered.manager())
        .find(|manager| manager.relationship() == relation);
    let offered = registered.map(|manager| manager.link_actions()).unwrap_or_default();
    let related = registered.and_then(|manager| toolbox.panel.resource_of(manager.related_model()));
    let (Some(related), true) = (related, offered.contains(&action.as_str())) else {
        return Err(ToolError::new(
            "not_found",
            format!(
                "The relation `{relation}` of `{slug}` doesn't run `{action}`: describe-resources lists the actions \
                 that it does."
            ),
        )
        .into());
    };
    let whole = match (toolbox.panel.parent_of(&*resource), parent_key) {
        (Some(owner), Some(key)) => format!("{}/{}/{slug}", owner.identity().slug(), key_segment(&key)),
        _ => slug.clone(),
    };
    let Toolbox { panel, user, .. } = *toolbox;
    let record = record.into_text();
    let manager = crate::relation_manager::bind(panel, user, &whole, &record, &relation).await?;
    let label = label(&*manager, user, &action).await?;
    // The related resource names the records, as the manager's rows show them.
    if (unlinks(&action) || approval.asks_every_write()) && !approval.is_given().await? {
        let writes = Writes {
            is_destructive: false,
            is_undoable: Some(false),
            ..toolbox.writes(&**related, label.clone(), keys, &[]).await?
        };
        return Ok(Reply::Proposal(Proposal {
            message: message(toolbox, &**related, &label, &writes),
            deep_link: None,
            writes,
        }));
    }
    let outcomes = if unlinks(&action) {
        unlink(toolbox, &*manager, &action, &keys).await?
    } else {
        manager.link(user, &action, &keys, &RunInput::new(input)).await?;
        keys.iter()
            .map(|key| json!({ "key": key, "outcome": "succeeded" }))
            .collect()
    };
    Ok(Reply::Answer(Answer {
        about: format!("what `{action}` did to the relation `{relation}`"),
        value: super::payload(Output::Ran {
            resource: Some(&slug),
            action: &action,
            outcomes,
            data: None,
        }),
    }))
}

// What the user is asked, as of a resource's action: the action on the records by their titles.
fn message<U: PanelUser>(toolbox: &Toolbox<'_, U>, related: &dyn Resource<U>, label: &str, writes: &Writes) -> String {
    let panel = toolbox.panel;
    let named: Vec<String> = writes
        .records
        .iter()
        .map(|record| format!("“{}”", record.title))
        .collect();
    let named = named.join(", ");
    match writes.keys.len() {
        1 => panel.trans("ai.proposals.record", &[("action", &label), ("record", &named)]),
        count => {
            let records = match count.checked_sub(writes.records.len()) {
                Some(more) if more > 0 => {
                    panel.trans("bulk_actions.records_and_more", &[("records", &named), ("more", &more)])
                }
                _ => named,
            };
            crate::i18n::replace(
                &panel.trans_choice("ai.proposals.records", count),
                &[
                    ("action", &label),
                    ("label", &related.identity().plural_model_label()),
                    ("records", &records),
                ],
            )
        }
    }
}

// The action's label as the manager offers it to the user, or else its name.
async fn label<U: PanelUser>(manager: &dyn BoundRelation<U>, user: &U, action: &str) -> laravel::Result<String> {
    let header = manager.header_actions_for(user).await?;
    let table = manager.schema().declared().table;
    let label = header
        .iter()
        .chain(&table.record_actions)
        .chain(&table.toolbar_actions)
        .flat_map(ActionItem::actions)
        .find(|declared| declared.name == action)
        .map(|declared| declared.label.clone());
    let linking = [ManagerAction::Attach, ManagerAction::Associate]
        .into_iter()
        .any(|linking| linking.name() == action);
    match label {
        Some(label) => Ok(label),
        // A header that doesn't offer the user its attach or associate refuses them, as the panel's does.
        None if linking => Err(laravel::abort(403)),
        None => Ok(action.to_owned()),
    }
}

// Detaches or dissociates each record as the manager's toolbar runs it on the selection, or else as its rows run it on
// one record at a time, with the outcome of each.
async fn unlink<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    manager: &dyn BoundRelation<U>,
    action: &str,
    keys: &[String],
) -> laravel::Result<Vec<Value>> {
    let table = manager.schema().declared().table;
    let in_toolbar = table
        .toolbar_actions
        .iter()
        .flat_map(ActionItem::actions)
        .any(|declared| declared.name == action);
    let actions = manager.actions();
    let user = toolbox.user;
    let outcome = if in_toolbar {
        // The related records' titles are their own resource's, which may keep them from a program.
        let run = actions.run_bulk_action(user, action, keys, BTreeMap::new(), RunInput::default());
        let mut outcome = gathered(run).await?;
        outcome.without_titles();
        outcome
    } else {
        let related = toolbox.panel.related_resources(manager);
        let run = async {
            let mut outcome = BulkOutcome::new(keys);
            for key in keys {
                let record = match actions
                    .run_action(user, key, action, RunInput::default(), None, &related)
                    .await
                {
                    Ok(_) => RecordOutcome::Succeeded,
                    Err(error) if error.status().is_client_error() => {
                        RecordOutcome::Rejected(Some(laravel::errors::public_message(&error)))
                    }
                    Err(error) => return Err(error),
                };
                outcome.set(key, None, record);
            }
            Ok(outcome)
        };
        gathered(run).await?
    };
    match serde_json::to_value(outcome.to_schema())? {
        Value::Array(records) => Ok(records),
        _ => Ok(Vec::new()),
    }
}

fn invalid(message: &str) -> Refusal {
    ToolError::new("invalid", format!("The arguments aren't valid: {message}")).into()
}
