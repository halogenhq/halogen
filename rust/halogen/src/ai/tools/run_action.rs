use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use super::{Answer, Approval, Key, Proposal, Refusal, Reply, ToolError, Toolbox, Writes, links, relationships};
use crate::action::run::RunInput;
use crate::action::undo;
use crate::ai::{Operation, ResourceScope, Scope};
use crate::http::precognition;
use crate::offered;
use crate::panel::AnyPanel;
use crate::panel::ai::OpenRun;
use crate::records::{
    ActionTarget, ExposedAction, Interface, RecordSelection, ResourceError, RunResult, RunTarget, UserRecords,
};
use crate::schema::{self, ProposalInput};
use crate::{PanelUser, Resource};

const NAMED_RECORDS: usize = 3;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Arguments {
    /// The resource that has the action. Leave it out for an action of the admin panel alone.
    resource: Option<String>,
    /// For a nested resource, the key of the parent record.
    parent: Option<Key>,
    /// The action's name from describe-resources.
    action: String,
    /// The keys of the records.
    keys: Option<Vec<Key>>,
    /// Records by their keys, or all that match but those in except.
    selection: Option<SelectionArgument>,
    /// Values as the action's schema in describe-resources gives them.
    #[serde(default)]
    input: Map<String, Value>,
    /// The record's version, as it was read.
    version: Option<Value>,
    /// Record versions by key.
    #[serde(default)]
    versions: BTreeMap<String, Value>,
    /// A relationship from describe-resources, whose action is attach, associate, detach or dissociate.
    relationship: Option<String>,
    /// With relationship, the key of the record whose relation changes.
    record: Option<Key>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct SelectionArgument {
    keys: Option<Vec<Key>>,
    #[serde(default)]
    all: bool,
    tab: Option<String>,
    lens: Option<String>,
    #[schemars(length(max = 1000))]
    search: Option<String>,
    #[serde(default)]
    filters: Map<String, Value>,
    #[serde(default)]
    except: Vec<Key>,
}

#[derive(Serialize, JsonSchema)]
#[serde(untagged)]
pub(super) enum Output<'a> {
    Queued {
        resource: Option<&'a str>,
        action: &'a str,
        queued: bool,
        run: String,
        label: String,
        records: usize,
    },
    Ran {
        resource: Option<&'a str>,
        action: &'a str,
        #[schemars(with = "Vec<Map<String, Value>>")]
        outcomes: Vec<Value>,
        data: Option<Value>,
    },
}

pub(super) async fn call<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    arguments: Arguments,
    approval: &dyn Approval,
) -> Result<Reply, Refusal> {
    if arguments.relationship.is_some() {
        return relationship_action(toolbox, arguments, approval).await;
    }
    if arguments.record.is_some() {
        return Err(invalid(
            "`record` names the record whose `relationship` changes: send both, or neither.",
        ));
    }
    match arguments.resource.clone() {
        Some(slug) => resource_action(toolbox, slug, arguments, approval).await,
        None => panel_action(toolbox, arguments, approval).await,
    }
}

async fn relationship_action<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    arguments: Arguments,
    approval: &dyn Approval,
) -> Result<Reply, Refusal> {
    let Arguments {
        resource,
        parent,
        action,
        keys,
        selection,
        input,
        version,
        versions,
        relationship,
        record,
    } = arguments;
    let (Some(slug), Some(relation), Some(record)) = (resource, relationship, record) else {
        return Err(invalid(
            "a relationship's action names its `resource`, the `relationship` and the `record` whose relation changes.",
        ));
    };
    if selection.is_some() || version.is_some() || !versions.is_empty() {
        return Err(invalid(
            "a relationship's action takes the related records in `keys`, without `selection` or versions.",
        ));
    }
    let change = relationships::Change {
        slug,
        parent,
        relation,
        record,
        action,
        keys: keys.into_iter().flatten().map(Key::into_text).collect(),
        input,
    };
    relationships::call(toolbox, change, approval).await
}

async fn resource_action<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    slug: String,
    arguments: Arguments,
    approval: &dyn Approval,
) -> Result<Reply, Refusal> {
    let Arguments {
        parent,
        action: name,
        keys,
        selection,
        input,
        version,
        versions,
        ..
    } = arguments;
    // A call that names its records and names none, where one that leaves them out asks for a run on no record.
    let names_nothing = match &selection {
        Some(selection) => selection.is_empty(),
        None => keys.as_ref().is_some_and(Vec::is_empty),
    };
    let keys: Vec<String> = keys.into_iter().flatten().map(Key::into_text).collect();
    let run = match (selection, keys.as_slice()) {
        (Some(_), [_, ..]) => return Err(invalid("Send the records in `keys` or in `selection`, not both.")),
        (Some(selection), []) => RunTarget::Records {
            selection: client_selection(selection)?,
            versions: without_nulls(versions),
        },
        (None, [key]) if is_record_action(toolbox.panel, &slug, &name) => RunTarget::Record {
            key: key.clone(),
            version: version.filter(|version| !version.is_null()),
        },
        (None, []) => RunTarget::Resource,
        (None, _) => RunTarget::Records {
            selection: RecordSelection::Keys(keys.clone()),
            versions: without_nulls(versions),
        },
    };
    let operation = match run {
        RunTarget::Records { .. } => Operation::BulkAction(&name),
        _ => Operation::Action(&name),
    };
    let resource = match toolbox.resource(&slug, parent, operation).await {
        Err(Refusal::Tool(error)) if error.code == "not_found" && error.message != super::NO_RECORD => {
            return Err(misdirected(toolbox, &slug, &name, &run, names_nothing, error.into()).await);
        }
        resource => resource?,
    };
    // An action with a tool of its own takes the tool's input, which turns into its modal's.
    let input = match (&operation, Interface::Ai.exposure(&*resource).action_tool(&name)) {
        (Operation::Action(_), Some(tool)) => match &tool.input {
            Some(mapping) => mapping.decode(input)?,
            None => input,
        },
        _ => input,
    };
    let records = toolbox.records(&*resource);
    let action = match records.action(&name, &run).await {
        Err(ResourceError::NotFound) => {
            return Err(misdirected(
                toolbox,
                &slug,
                &name,
                &run,
                names_nothing,
                super::unknown_resource(&slug),
            )
            .await);
        }
        action => action?,
    };
    if action.input.is_none() {
        return Err(ToolError::new(
            "unsupported",
            "This action opens a page of the admin panel rather than running: open it there.",
        )
        .into());
    }
    let keys = records.keys(&action, &run).await?;
    if matches!(run, RunTarget::Records { .. }) && keys.is_empty() {
        return Err(nothing_selected(toolbox.panel));
    }
    require_versions(&action, &run, &keys)?;
    if (action.needs_confirmation() || approval.asks_every_write()) && !approval.is_given().await? {
        let shown = proposed_input(&action.fields, &input);
        records.check_action(&action, &run, &keys, input).await?;
        let keys = match run {
            RunTarget::Records { .. } if approval.asks_every_write() => proposed(&records, &action, keys).await?,
            _ => keys,
        };
        let titles = toolbox.named(&*resource, &keys, NAMED_RECORDS).await?;
        let message = message(toolbox.panel, &*resource, &action, &keys, &titles);
        let deep_link = links::of_run(toolbox.panel, &*resource, &action, &run, &keys);
        // A delete that the trash keeps offers to restore what it deleted, to a user who may.
        let trashes =
            action.name == schema::BuiltinActionName::Delete.as_str() && toolbox.restores(&*resource, &keys).await?;
        let writes = Writes {
            is_destructive: action.is_destructive,
            is_undoable: Some(action.is_undoable || trashes),
            input: shown,
            ..toolbox.writes(&*resource, action.label.clone(), keys, &[]).await?
        };
        return Ok(Reply::Proposal(Proposal {
            message,
            deep_link,
            writes,
        }));
    }
    let title = match &run {
        RunTarget::Record { .. } if toolbox.reads(&*resource) => records.titles(&keys, 1).await?.pop(),
        _ => None,
    };
    let ran = records
        .run_action(&action, run, keys.clone(), input, toolbox.reads(&*resource))
        .await?;
    let (ran, offered) = if approval.offers_undo() {
        undoable(toolbox, &*resource, &action, &keys, ran).await?
    } else {
        (ran, None)
    };
    let pages = match &ran {
        RunResult::Queued { .. } => Vec::new(),
        _ => toolbox.pages(&*resource, &keys).await?,
    };
    let pages = keys.iter().map(String::as_str).zip(pages).collect();
    match (reply(Some(&slug), &action, &keys, title, ran, &pages)?, offered) {
        (Reply::Answer(answer), Some((toast, undo))) => Ok(Reply::Ran {
            answer,
            toast,
            undo: Some(undo),
        }),
        (reply, _) => Ok(reply),
    }
}

// What the call of an action that doesn't run on the target of `run` gets in place of `refusal`: what the action runs on,
// or for one that isn't open to the caller, closed or unknown, those that are.
async fn misdirected<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    slug: &str,
    name: &str,
    run: &RunTarget,
    names_nothing: bool,
    refusal: Refusal,
) -> Refusal {
    let Some(resource) = toolbox.reachable().find(|resource| resource.identity().slug() == slug) else {
        return refusal;
    };
    let actions = match reached(toolbox, resource).await {
        Ok(actions) => actions,
        Err(error) => return error.into(),
    };
    let asked = match run {
        RunTarget::Record { .. } => ActionTarget::Record,
        RunTarget::Resource => ActionTarget::Resource,
        RunTarget::Records { .. } => ActionTarget::Records,
    };
    match actions
        .iter()
        .find(|action| action.name == name && action.target != asked)
        .map(|action| action.target)
    {
        Some(ActionTarget::Resource) => invalid(&format!(
            "`{name}` runs on no record: send it without `keys` or `selection`."
        )),
        Some(_) if names_nothing => nothing_selected(toolbox.panel),
        Some(ActionTarget::Record) => invalid(&format!(
            "`{name}` runs on one record at a time: send its key in `keys`."
        )),
        Some(ActionTarget::Records) => invalid(&format!(
            "`{name}` runs on a selection of records: send their keys in `keys`, or a `selection`."
        )),
        None if actions.is_empty() => refusal,
        None => ToolError::new(
            "not_found",
            format!(
                "No action `{name}` of `{slug}` is open to you.{}",
                offered::names("actions", actions.iter().map(|action| &action.name))
            ),
        )
        .into(),
    }
}

fn nothing_selected<U: PanelUser>(panel: &AnyPanel<U>) -> Refusal {
    ToolError::new("empty", panel.trans("ai.errors.empty", &[])).into()
}

// The values that the action runs with, under its modal's fields, in their order.
pub(super) fn proposed_input(fields: &[schema::Component], input: &Map<String, Value>) -> Vec<ProposalInput> {
    fields
        .iter()
        .filter_map(|component| {
            let name = component.props.get("name")?.as_str()?;
            let label = component.props.get("label").and_then(Value::as_str).unwrap_or(name);
            Some(ProposalInput {
                field: name.to_owned(),
                label: label.to_owned(),
                value: input.get(name)?.clone(),
                component: Some(component.clone()),
            })
        })
        .collect()
}

// The records of a bulk run that the user may run it on, which its proposal names, since a person isn't asked to
// approve what the checks refuse. One that the action's policy refuses, that the action hides or disables, or that is
// gone is left out, and a run that leaves none is refused with the first refusal, the policy's words.
async fn proposed<U: PanelUser>(
    records: &UserRecords<'_, U>,
    action: &ExposedAction,
    keys: Vec<String>,
) -> Result<Vec<String>, Refusal> {
    let check = records.check_bulk(action, &keys).await?;
    if !check.keys.is_empty() {
        return Ok(check.keys);
    }
    Err(match check.refusal {
        Some(refusal) => refusal.into(),
        None => ToolError::new(
            "not_found",
            format!("None of the records that the call names can run `{}`.", action.name),
        )
        .into(),
    })
}

// The run's toast with its Undo, as the panel's pages offer it: the action that the run names to undo it, or else the
// writes of an undoable action put back, or the restore of what a delete trashed.
async fn undoable<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    resource: &dyn Resource<U>,
    action: &ExposedAction,
    keys: &[String],
    ran: RunResult,
) -> Result<(RunResult, Option<(schema::Notification, schema::ToolUndo)>), Refusal> {
    let Toolbox { panel, user, .. } = *toolbox;
    let slug = resource.identity().slug();
    Ok(match ran {
        RunResult::Ran(mut result) => {
            let offered = match (result.take_undo(), keys) {
                (Some(name), [key]) => undo::offer_own(panel, user, resource, (&format!("/{slug}"), key), name)
                    .await?
                    .map(|undo| (undo, true)),
                _ => undo::offer(panel, user, resource, slug, |key| keys.iter().any(|ran| ran == key))
                    .await?
                    .map(|undo| (undo, false)),
            };
            let Some((undo, is_own)) = offered else {
                return Ok((RunResult::Ran(result), None));
            };
            let offered = undo::offered(&undo)?;
            let result = if is_own {
                result.with_undo_action(undo, panel)
            } else {
                result.with_toast_action(undo, panel)
            };
            let toast = result.notification.clone().map(schema::Notification::from);
            (RunResult::Ran(result), toast.map(|toast| (toast, offered)))
        }
        RunResult::Outcome(outcome) => {
            let succeeded = outcome.succeeded_keys();
            let Some((undo, persistent)) = undo::offer_bulk(panel, user, resource, &action.name, &succeeded).await?
            else {
                return Ok((RunResult::Outcome(outcome), None));
            };
            let offered = undo::offered(&undo)?;
            let summary = outcome.summary(panel, &action.name, &action.label);
            let mut toast = summary.action(undo);
            if persistent {
                toast = toast.persistent();
            }
            (RunResult::Outcome(outcome), Some((toast.into(), offered)))
        }
        queued @ RunResult::Queued { .. } => (queued, None),
    })
}

async fn panel_action<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    arguments: Arguments,
    approval: &dyn Approval,
) -> Result<Reply, Refusal> {
    let has_records = arguments.parent.is_some()
        || arguments.keys.as_ref().is_some_and(|keys| !keys.is_empty())
        || arguments.selection.is_some()
        || arguments.version.is_some()
        || !arguments.versions.is_empty();
    let name = arguments.action;
    let opens = toolbox.actions.contains(&name.as_str());
    let Some(open) = toolbox.panel.open_action(&name).filter(|_| opens) else {
        return Err(unknown_panel_action(toolbox, &name).await?);
    };
    if has_records {
        return Err(invalid(&format!(
            "`{name}` is an action of the admin panel, which runs on no record: send it without `parent`, `keys`, \
             `selection` or versions."
        )));
    }
    if !toolbox.has_every_action() {
        return Err(Refusal::StepUp(ResourceScope::every(Scope::Actions)));
    }
    let Toolbox { panel, user, .. } = *toolbox;
    if let Some(message) = panel.unsubscribed_from(&open).await? {
        return Err(laravel::abort_with(402, message).into());
    }
    let action = open.exposed(panel, user, &name).await?;
    if action.input.is_none() {
        return Err(ToolError::new(
            "unsupported",
            "This action opens a page of the admin panel rather than running.",
        )
        .into());
    }
    if action.requires_password_confirmation {
        return Err(laravel::abort_with(
            423,
            "This action asks for the user's password, which only the panel's pages take: run it there.",
        )
        .into());
    }
    action.refuse_to_reveal()?;
    if (action.needs_confirmation() || approval.asks_every_write()) && !approval.is_given().await? {
        let checking = RunInput::checking(arguments.input.clone());
        precognition::check(open.run(panel, user, &name, checking)).await?;
        return Ok(Reply::Proposal(Proposal {
            message: panel.trans("ai.proposals.run", &[("action", &action.label)]),
            deep_link: links::of_page(panel, &open, &name),
            writes: Writes {
                label: action.label.clone(),
                summary: action.label.clone(),
                is_destructive: action.is_destructive,
                is_undoable: Some(false),
                input: proposed_input(&action.fields, &arguments.input),
                ..Writes::default()
            },
        }));
    }
    let result = match open.run_or_queue(panel, user, &name, arguments.input).await? {
        OpenRun::Queued { batch, label } => {
            return reply(
                None,
                &action,
                &[],
                None,
                RunResult::Queued {
                    batch,
                    label,
                    records: 0,
                },
                &BTreeMap::new(),
            );
        }
        OpenRun::Ran(result) => *result,
    };
    if result.is_pending_download() {
        return Err(ToolError::new(
            "unsupported",
            "This action answers with a file, which only the panel's pages download: run it there.",
        )
        .into());
    }
    reply(None, &action, &[], None, RunResult::Ran(result), &BTreeMap::new())
}

// Tells a call that leaves the resource out which one has the action.
async fn unknown_panel_action<U: PanelUser>(toolbox: &Toolbox<'_, U>, name: &str) -> laravel::Result<Refusal> {
    let mut slugs = Vec::new();
    for resource in toolbox.reachable() {
        if reached(toolbox, resource)
            .await?
            .iter()
            .any(|action| action.name == name)
        {
            slugs.push(resource.identity().slug());
        }
    }
    if !slugs.is_empty() {
        return Ok(invalid(&format!(
            "`{name}` is an action of `{}`: name the resource in `resource`.",
            slugs.join("`, `")
        )));
    }
    let open = panel_actions(toolbox).await?;
    let actions = offered::names("actions", open.iter().map(|action| &action.name));
    let message = format!("No action `{name}` of the admin panel is open to you.{actions}");
    Ok(ToolError::new("not_found", message).into())
}

fn reply(
    slug: Option<&str>,
    action: &ExposedAction,
    keys: &[String],
    title: Option<String>,
    ran: RunResult,
    pages: &BTreeMap<&str, Option<String>>,
) -> Result<Reply, Refusal> {
    let (outcomes, data) = match ran {
        RunResult::Queued { batch, label, records } => {
            let answer = Answer {
                about: format!("the queued run of `{}`", action.name),
                value: super::payload(Output::Queued {
                    resource: slug,
                    action: &action.name,
                    queued: true,
                    run: batch.to_string(),
                    label: label.clone(),
                    records,
                }),
            };
            return Ok(Reply::Queued { batch, label, answer });
        }
        RunResult::Ran(result) => {
            let outcomes = match keys {
                [key] => vec![json!({ "key": key, "title": title, "outcome": "succeeded" })],
                _ => Vec::new(),
            };
            (outcomes, result.data_value()?.cloned())
        }
        RunResult::Outcome(outcome) => {
            let data = match &outcome.result {
                Some(result) => result.data_value()?.cloned(),
                None => None,
            };
            let records = serde_json::to_value(outcome.to_schema()).map_err(|error| Refusal::Internal(error.into()))?;
            let outcomes = match records {
                Value::Array(records) => records,
                _ => Vec::new(),
            };
            (outcomes, data)
        }
    };
    let outcomes = outcomes.into_iter().map(|mut outcome| {
        let page = outcome["key"].as_str().and_then(|key| pages.get(key)?.clone());
        outcome["url"] = json!(page);
        super::truncated(outcome)
    });
    Ok(Answer {
        about: format!("what the action `{}` did", action.name),
        value: super::payload(Output::Ran {
            resource: slug,
            action: &action.name,
            outcomes: outcomes.collect(),
            data: data.map(super::truncated),
        }),
    }
    .into())
}

pub(super) async fn reached<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    resource: &dyn Resource<U>,
) -> laravel::Result<Vec<ExposedAction>> {
    let exposure = Interface::Ai.exposure(resource);
    let mut allowed = Vec::new();
    for &name in exposure.actions() {
        if toolbox.can(resource, Operation::Action(name)).await?.is_allowed() {
            allowed.push((name, false));
        }
    }
    for &name in exposure.bulk_actions() {
        if toolbox.can(resource, Operation::BulkAction(name)).await?.is_allowed() {
            allowed.push((name, true));
        }
    }
    if allowed.is_empty() {
        return Ok(Vec::new());
    }
    let schema = toolbox.records(resource).schema().await?;
    Ok(schema
        .actions
        .into_iter()
        .filter(|action| {
            allowed
                .iter()
                .any(|(name, bulk)| action.name == *name && (action.target == ActionTarget::Records) == *bulk)
        })
        .collect())
}

pub(super) async fn panel_actions<U: PanelUser>(toolbox: &Toolbox<'_, U>) -> laravel::Result<Vec<ExposedAction>> {
    if toolbox.actions.is_empty() || !toolbox.has_every_action() {
        return Ok(Vec::new());
    }
    let mut actions = Vec::new();
    for name in toolbox.actions {
        let Some(open) = toolbox.panel.open_action(name) else {
            continue;
        };
        if toolbox.panel.unsubscribed_from(&open).await?.is_some() {
            continue;
        }
        match open.exposed(toolbox.panel, toolbox.user, name).await {
            Ok(action) => actions.push(action),
            Err(error) if error.status().is_client_error() => {}
            Err(error) => return Err(error),
        }
    }
    Ok(actions)
}

fn is_record_action<U: PanelUser>(panel: &AnyPanel<U>, slug: &str, name: &str) -> bool {
    panel
        .resources
        .iter()
        .find(|resource| resource.identity().slug() == slug)
        .is_some_and(|resource| {
            let exposure = Interface::Ai.exposure(&**resource);
            exposure.actions().contains(&name) || !exposure.bulk_actions().contains(&name)
        })
}

fn message<U: PanelUser>(
    panel: &AnyPanel<U>,
    resource: &dyn Resource<U>,
    action: &ExposedAction,
    keys: &[String],
    titles: &[String],
) -> String {
    let quoted: Vec<String> = titles.iter().map(|title| format!("“{title}”")).collect();
    match (action.target, keys.len()) {
        (ActionTarget::Resource, _) | (_, 0) => panel.trans("ai.proposals.run", &[("action", &action.label)]),
        (ActionTarget::Record, _) | (_, 1) => panel.trans(
            "ai.proposals.record",
            &[("action", &action.label), ("record", &quoted.join(", "))],
        ),
        (ActionTarget::Records, count) => {
            let named = quoted.join(", ");
            let records = match count.checked_sub(quoted.len()) {
                Some(more) if more > 0 => {
                    panel.trans("bulk_actions.records_and_more", &[("records", &named), ("more", &more)])
                }
                _ => named,
            };
            let label = match count {
                1 => resource.identity().model_label(),
                _ => resource.identity().plural_model_label(),
            };
            crate::i18n::replace(
                &panel.trans_choice("ai.proposals.records", count),
                &[("action", &action.label), ("label", &label), ("records", &records)],
            )
        }
    }
}

impl SelectionArgument {
    fn is_empty(&self) -> bool {
        !self.all
            && self.keys.as_ref().is_some_and(Vec::is_empty)
            && self.tab.is_none()
            && self.lens.is_none()
            && self.search.is_none()
            && self.filters.is_empty()
            && self.except.is_empty()
    }
}

fn client_selection(selection: SelectionArgument) -> Result<RecordSelection, Refusal> {
    if selection.is_empty() {
        return Ok(RecordSelection::Keys(Vec::new()));
    }
    let SelectionArgument {
        keys,
        all,
        tab,
        lens,
        search,
        filters,
        except,
    } = selection;
    let keys = keys.unwrap_or_default();
    match (all, keys.is_empty()) {
        (true, true) => Ok(RecordSelection::All {
            tab,
            lens,
            search,
            filters,
            except: except.into_iter().map(Key::into_text).collect(),
        }),
        (false, false)
            if tab.is_none() && lens.is_none() && search.is_none() && filters.is_empty() && except.is_empty() =>
        {
            Ok(RecordSelection::Keys(keys.into_iter().map(Key::into_text).collect()))
        }
        _ => Err(invalid(
            "A selection is `{ keys }`, or `{ all: true }` with an optional `tab` or `lens`, `search`, `filters` and `except`.",
        )),
    }
}

fn without_nulls(mut versions: BTreeMap<String, Value>) -> BTreeMap<String, Value> {
    versions.retain(|_, version| !version.is_null());
    versions
}

// A run without a version would run whatever the record's version, so it is refused before the user is asked to confirm
// it.
fn require_versions(action: &ExposedAction, run: &RunTarget, keys: &[String]) -> Result<(), Refusal> {
    if !action.requires_version {
        return Ok(());
    }
    match run {
        RunTarget::Record { version: None, .. } => Err(invalid(
            "This action requires the record's `version`, as get-record gave it.",
        )),
        RunTarget::Records { versions, .. } => {
            let missing: Vec<&str> = keys
                .iter()
                .filter(|key| !versions.contains_key(*key))
                .map(String::as_str)
                .collect();
            match missing.as_slice() {
                [] => Ok(()),
                missing => Err(invalid(&format!(
                    "This action requires the `versions` of its records, as list-records and get-record give them, and \
                     has none for {}.",
                    missing.join(", ")
                ))),
            }
        }
        RunTarget::Record { .. } | RunTarget::Resource => Ok(()),
    }
}

fn invalid(message: &str) -> Refusal {
    ToolError::new("invalid", format!("The arguments aren't valid: {message}")).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn publish(requires_version: bool, target: ActionTarget) -> ExposedAction {
        ExposedAction {
            name: "publish".into(),
            label: "Publish".into(),
            target,
            is_destructive: false,
            is_undoable: false,
            requires_confirmation: true,
            requires_password_confirmation: false,
            requires_version,
            is_queued: false,
            is_download: false,
            reveals: false,
            requires_file: false,
            input: Some(json!({})),
            fields: Vec::new(),
        }
    }

    fn refusal(result: Result<(), Refusal>) -> String {
        match result {
            Err(Refusal::Tool(error)) => error.message,
            Err(_) => panic!("a tool error"),
            Ok(()) => panic!("a refusal"),
        }
    }

    #[test]
    fn a_run_that_requires_versions_carries_each_record_s() {
        let action = publish(true, ActionTarget::Record);
        let unversioned = RunTarget::Record {
            key: "7".into(),
            version: None,
        };
        assert!(refusal(require_versions(&action, &unversioned, &["7".into()])).contains("`version`"));
        let versioned = RunTarget::Record {
            key: "7".into(),
            version: Some(json!(3)),
        };
        assert!(require_versions(&action, &versioned, &["7".into()]).is_ok());

        let action = publish(true, ActionTarget::Records);
        let keys = ["7".to_owned(), "8".to_owned()];
        let selection = |versions: BTreeMap<String, Value>| RunTarget::Records {
            selection: RecordSelection::Keys(keys.to_vec()),
            versions,
        };
        let incomplete = selection(without_nulls(BTreeMap::from([
            ("7".to_owned(), json!(3)),
            ("8".to_owned(), Value::Null),
        ])));
        assert!(refusal(require_versions(&action, &incomplete, &keys)).ends_with("has none for 8."));
        let complete = selection(BTreeMap::from([("7".into(), json!(3)), ("8".into(), json!(5))]));
        assert!(require_versions(&action, &complete, &keys).is_ok());

        let action = publish(false, ActionTarget::Records);
        assert!(require_versions(&action, &selection(BTreeMap::new()), &keys).is_ok());
    }
}
