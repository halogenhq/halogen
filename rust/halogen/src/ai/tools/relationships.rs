use std::collections::{BTreeMap, HashSet};

use laravel::str::Str;
use serde_json::{Map, Value, json};

use super::run_action::{Output, proposed_input};
use super::{Answer, Approval, Key, PROPOSED_RECORDS, Proposal, Refusal, Reply, ToolError, Toolbox, Writes};
use crate::action::run::RunInput;
use crate::action::{BulkOutcome, RecordOutcome};
use crate::ai::Operation;
use crate::broadcast::gathered;
use crate::http::precognition;
use crate::records::{ActionTarget, ExposedAction, Interface};
use crate::relation_manager::ManagerAction;
use crate::resource::engine::managers::BoundRelation;
use crate::resource::key_segment;
use crate::schema::{ActionItem, BuiltinActionName, Component};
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
    let (label, fields) = offered_as(&*manager, user, &action).await?;
    if (unlinks(&action) || approval.asks_every_write()) && !approval.is_given().await? {
        if unlinks(&action) {
            check_unlink(toolbox, &*manager, &action, &keys).await?;
        } else {
            let checking = RunInput::checking(input.clone());
            precognition::check(manager.link(user, &action, &keys, &checking)).await?;
        }
        let title = toolbox
            .named(&*resource, std::slice::from_ref(&record), 1)
            .await?
            .join("");
        let place = format!(
            " ({} “{title}”, {})",
            resource.identity().model_label().upper_first(),
            registered.map(|manager| manager.title()).unwrap_or_default()
        );
        // The related resource names the records, as the manager's rows show them, and finds them by their route keys. A
        // link takes the model's keys, as its form's select holds them.
        let mut route_keys: Vec<String> = keys.iter().take(PROPOSED_RECORDS).cloned().collect();
        if !unlinks(&action) {
            for key in &mut route_keys {
                let route_key = related.reads().route_key_of(user, key).await?;
                *key = route_key.ok_or_else(|| laravel::abort(404))?;
            }
        }
        let mut writes = toolbox.writes(&**related, label.clone(), route_keys, &[]).await?;
        writes.keys = keys;
        writes.is_undoable = Some(false);
        writes.input = proposed_input(&fields, &input);
        let plural = related.identity().plural_model_label();
        writes.summary = toolbox.summary(&label, writes.keys.len(), &writes.records, &plural, &place);
        // A client that reads the post reads the tags on it, but none of a resource that is closed to it.
        let is_named = toolbox.reads(&*resource) && Interface::Ai.exposure(&**related).allows(&Operation::Read);
        return Ok(Reply::Proposal(Proposal {
            message: message(toolbox, &**related, &label, &writes, &place, is_named),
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

// What the user is asked, as of a resource's action: the action on the records by their titles, or their keys where the
// client that gets the question can't read them.
fn message<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    related: &dyn Resource<U>,
    label: &str,
    writes: &Writes,
    place: &str,
    is_named: bool,
) -> String {
    let panel = toolbox.panel;
    let named: Vec<String> = writes
        .records
        .iter()
        .zip(&writes.keys)
        .map(|(record, key)| format!("“{}”", if is_named { &record.title } else { key }))
        .collect();
    let named = named.join(", ");
    match writes.keys.len() {
        1 => panel.trans(
            "ai.proposals.record",
            &[("action", &label), ("record", &format!("{named}{place}"))],
        ),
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
                    ("records", &format!("{records}{place}")),
                ],
            )
        }
    }
}

// The action's label and its modal's fields as the manager offers it to the user, or else its name.
async fn offered_as<U: PanelUser>(
    manager: &dyn BoundRelation<U>,
    user: &U,
    action: &str,
) -> laravel::Result<(String, Vec<Component>)> {
    let header = manager.header_actions_for(user).await?;
    let table = manager.schema().declared().table;
    let offered = header
        .iter()
        .chain(&table.record_actions)
        .chain(&table.toolbar_actions)
        .flat_map(ActionItem::actions)
        .find(|declared| declared.name == action)
        .map(|declared| ExposedAction::of(declared.clone(), ActionTarget::Records, false, None));
    let linking = [ManagerAction::Attach, ManagerAction::Associate]
        .into_iter()
        .any(|linking| linking.name() == action);
    match offered {
        Some(offered) => Ok((offered.label, offered.fields)),
        // A header that doesn't offer the user its attach or associate refuses them, as the panel's does.
        None if linking => Err(laravel::abort(403)),
        None => Ok((action.to_owned(), Vec::new())),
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
    let actions = manager.actions();
    let user = toolbox.user;
    let outcome = if is_in_toolbar(manager, action) {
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

// Whether `unlink` could take every record, asked before the user is: one that isn't linked is a 404.
async fn check_unlink<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    manager: &dyn BoundRelation<U>,
    action: &str,
    keys: &[String],
) -> laravel::Result<()> {
    let actions = manager.actions();
    if is_in_toolbar(manager, action) {
        let check = actions.check_bulk_action(toolbox.user, action, keys).await?;
        let allowed: HashSet<&String> = check.keys.iter().collect();
        if keys.iter().all(|key| allowed.contains(key)) {
            return Ok(());
        }
        return Err(check.refusal.unwrap_or_else(|| laravel::abort(404)));
    }
    let related = toolbox.panel.related_resources(manager);
    for key in keys {
        let checking = RunInput::checking(Map::new());
        precognition::check(actions.run_action(toolbox.user, key, action, checking, None, &related)).await?;
    }
    Ok(())
}

fn is_in_toolbar<U: PanelUser>(manager: &dyn BoundRelation<U>, action: &str) -> bool {
    let table = manager.schema().declared().table;
    let mut offered = table.toolbar_actions.iter().flat_map(ActionItem::actions);
    offered.any(|declared| declared.name == action)
}

fn invalid(message: &str) -> Refusal {
    ToolError::new("invalid", format!("The arguments aren't valid: {message}")).into()
}
