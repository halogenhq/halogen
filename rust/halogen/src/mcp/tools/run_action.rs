//! `run-action`: an action, through the panel's own runs (D47): a record action on one key, a bulk
//! action on a selection of keys, or of every record that a search and filters match but some, an
//! action of the resource on none, and an action of one of the panel's pages with no resource. The
//! action's input is validated as in its modal, each record authorized as in the panel, and an
//! action that can't be undone runs once the user confirms it (D49). A queued action answers a task
//! for a client that polls one, and its batch's handle otherwise.

use std::collections::BTreeMap;

use rmcp::model::JsonObject;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use super::{
    Answer, Call, Failure, Key, Reply, Tool, ToolError, can, has_every_action, key_schema, output, parent_schema,
    resource_schema, schema,
};
use crate::Resource;
use crate::action::version_text;
use crate::ai::{Operation, ResourceScope, Scope};
use crate::http::PanelUser;
use crate::http::precognition;
use crate::mcp::confirmation::{self, Ask};
use crate::mcp::server::Caller;
use crate::mcp::tasks;
use crate::panel::AnyPanel;
use crate::resource::exposed::{ActionTarget, ClientSelection, Exposed, ExposedAction, Interface, Ran, RunOn};
use crate::schema::ActionItem;

/// How many records a confirmation names by their titles, before "and 2 more".
const NAMED_RECORDS: usize = 3;

pub(super) fn definition(slugs: &[&str]) -> (&'static str, &'static str, Value, Value) {
    (
        "Run an action",
        "Runs an action of a resource, as describe-resources lists it with the JSON Schema of its `input`: one that \
         runs on a record takes its key in `keys`, a bulk action takes the keys of its records in `keys` or a \
         `selection`, and one of the resource as a whole takes none. Without `resource`, it runs an action of the \
         admin panel that describe-resources lists in `panelActions`. An action that requires versions takes the \
         `version` that get-record gave, or the `versions` of a selection by key. An action that can't be undone \
         asks the user to confirm it first. The result holds the action's outcome on each record and its data.",
        schema(
            json!({
                "resource": resource_schema(slugs),
                "parent": parent_schema(),
                "action": { "type": "string", "description": "The action's name, as describe-resources lists it." },
                "keys": {
                    "type": "array",
                    "items": key_schema(),
                    "description": "The record of a record action, or the records of a bulk action, by key.",
                },
                "selection": {
                    "type": "object",
                    "description": "A bulk action's records: `keys`, or with `all`, every record that the tab `read`, \
                                    `search` and `filters` match, as list-records takes them, but those in `except`.",
                    "properties": {
                        "keys": { "type": "array", "items": key_schema() },
                        "all": { "type": "boolean" },
                        "read": { "type": "string" },
                        "search": { "type": "string", "maxLength": 1000 },
                        "filters": { "type": "object" },
                        "except": { "type": "array", "items": key_schema() },
                    },
                    "additionalProperties": false,
                },
                "input": { "type": "object", "description": "The action's input, as its JSON Schema describes it." },
                "version": { "description": "The record's version, as get-record gave it." },
                "versions": {
                    "type": "object",
                    "description": "The versions of the selected records, by key, as get-record gave them.",
                },
            }),
            &["action"],
        ),
        output(json!({
            "resource": { "type": ["string", "null"] },
            "action": { "type": "string" },
            "outcomes": { "type": "array", "items": { "type": "object" } },
            "data": {},
            "queued": { "type": "boolean" },
            "run": { "type": "string" },
        })),
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Arguments {
    resource: Option<String>,
    parent: Option<Key>,
    action: String,
    #[serde(default)]
    keys: Vec<Key>,
    selection: Option<SelectionArgument>,
    #[serde(default)]
    input: Map<String, Value>,
    version: Option<Value>,
    #[serde(default)]
    versions: BTreeMap<String, Value>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SelectionArgument {
    #[serde(default)]
    keys: Vec<Key>,
    #[serde(default)]
    all: bool,
    read: Option<String>,
    search: Option<String>,
    #[serde(default)]
    filters: Map<String, Value>,
    #[serde(default)]
    except: Vec<Key>,
}

pub(super) async fn call<U: PanelUser>(call: &Call<'_, U>, raw: JsonObject) -> Result<Reply, Failure> {
    let arguments: Arguments = super::arguments(raw.clone())?;
    match arguments.resource.clone() {
        Some(slug) => resource_action(call, &raw, slug, arguments).await,
        None => panel_action(call, &raw, arguments).await,
    }
}

/// Runs an action of the resource `slug`.
async fn resource_action<U: PanelUser>(
    call: &Call<'_, U>,
    raw: &JsonObject,
    slug: String,
    arguments: Arguments,
) -> Result<Reply, Failure> {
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
    let keys: Vec<String> = keys.into_iter().map(Key::into_text).collect();
    let run = match (selection, keys.as_slice()) {
        (Some(_), [_, ..]) => return Err(invalid("Send the records in `keys` or in `selection`, not both.")),
        (Some(selection), []) => RunOn::Records {
            selection: client_selection(selection)?,
            versions: version_texts(versions),
        },
        (None, [key]) if is_record_action(call, &slug, &name) => RunOn::Record {
            key: key.clone(),
            version: version.filter(|version| !version.is_null()).as_ref().map(version_text),
        },
        (None, []) => RunOn::Resource,
        (None, _) => RunOn::Records {
            selection: ClientSelection::Keys(keys.clone()),
            versions: version_texts(versions),
        },
    };
    let operation = match run {
        RunOn::Records { .. } => Operation::BulkAction(&name),
        _ => Operation::Action(&name),
    };
    let resource = call.resource(&slug, parent, operation).await?;
    let exposed = call.exposed(&*resource);
    let action = exposed
        .action(&name, &run)
        .await
        .map_err(|error| match error.status().as_u16() {
            404 => unknown_action(&slug, &name, &run),
            _ => Failure::from(error),
        })?;
    if action.input.is_none() {
        return Err(ToolError::new(
            "unsupported",
            "This action opens a page of the admin panel rather than running: open it there.",
        )
        .into());
    }
    let keys = exposed.keys(&action, &run).await?;
    require_versions(&action, &run, &keys)?;
    if action.needs_confirmation() && !confirmation::is_accepted(call, Tool::RunAction, raw).await? {
        exposed.check_action(&action, &run, &keys, input).await?;
        let titles = exposed.titles(&keys, NAMED_RECORDS).await?;
        let ask = Ask {
            message: message(call, &*resource, &action, &keys, &titles),
            deep_link: deep_link(call, &*resource, &action, &keys),
        };
        return Err(confirmation::ask(call, Tool::RunAction, raw, ask));
    }
    let title = match &run {
        RunOn::Record { .. } => exposed.titles(&keys, 1).await?.pop(),
        _ => None,
    };
    let ran = exposed.run_action(&action, run, keys.clone(), input).await?;
    reply(call, Some(&slug), &action, &keys, title, ran)
}

/// Runs an action of one of the panel's pages, which [`Mcp::action`](crate::ai::Mcp::action)
/// opens, with no resource.
async fn panel_action<U: PanelUser>(
    call: &Call<'_, U>,
    raw: &JsonObject,
    arguments: Arguments,
) -> Result<Reply, Failure> {
    let has_records = arguments.parent.is_some()
        || !arguments.keys.is_empty()
        || arguments.selection.is_some()
        || arguments.version.is_some()
        || !arguments.versions.is_empty();
    if has_records {
        return Err(invalid(
            "An action of the admin panel runs on no record: send it without `parent`, `keys`, `selection` or \
             versions.",
        ));
    }
    let name = arguments.action;
    let opens = call.panel.mcp_settings().actions.contains(&name.as_str());
    let runner = call
        .panel
        .page_actions
        .iter()
        .find(|runner| (runner.names)(call.panel).contains(&name))
        .filter(|_| opens)
        .ok_or_else(|| {
            ToolError::new(
                "not_found",
                format!(
                    "No action `{name}` of the admin panel is open to you: describe-resources lists those that are."
                ),
            )
        })?;
    if !call.has_every_action() {
        return Err(Failure::StepUp(ResourceScope::every(Scope::Actions)));
    }
    let user = &call.caller.user;
    let action = (runner.exposed)(call.panel, user, &name).await?;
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
    if action.needs_confirmation() && !confirmation::is_accepted(call, Tool::RunAction, raw).await? {
        precognition::check((runner.run)(call.panel, user, &name, arguments.input.clone())).await?;
        let ask = Ask {
            message: call.panel.trans("mcp.confirmation.run", &[("action", &action.label)]),
            deep_link: None,
        };
        return Err(confirmation::ask(call, Tool::RunAction, raw, ask));
    }
    let result = (runner.run)(call.panel, user, &name, arguments.input).await?;
    if result.is_pending_download() {
        return Err(ToolError::new(
            "unsupported",
            "This action answers with a file, which only the panel's pages download: run it there.",
        )
        .into());
    }
    reply(call, None, &action, &[], None, Ran::Result(result))
}

/// The answer to a run of `action` on `keys`, which `ran`.
fn reply<U: PanelUser>(
    call: &Call<'_, U>,
    slug: Option<&str>,
    action: &ExposedAction,
    keys: &[String],
    title: Option<String>,
    ran: Ran,
) -> Result<Reply, Failure> {
    let (outcomes, data) = match ran {
        Ran::Queued { batch, label, records } => {
            if call.round.has_tasks() {
                let task = tasks::started(call.panel, call.caller, batch, &label, records)?;
                return Ok(Reply::Task(task));
            }
            return Ok(Reply::Answer(Answer {
                about: format!("the queued run of `{}`", action.name),
                value: json!({
                    "resource": slug,
                    "action": action.name,
                    "queued": true,
                    "run": batch.to_string(),
                    "label": label,
                    "records": records,
                }),
            }));
        }
        Ran::Result(result) => {
            let outcomes = match keys {
                [key] => vec![json!({ "key": key, "title": title, "outcome": "succeeded" })],
                _ => Vec::new(),
            };
            (outcomes, result.data_value()?.cloned())
        }
        Ran::Outcome(outcome) => {
            let data = match &outcome.result {
                Some(result) => result.data_value()?.cloned(),
                None => None,
            };
            let records =
                serde_json::to_value(outcome.to_schema().records).map_err(|error| Failure::Internal(error.into()))?;
            let outcomes = match records {
                Value::Array(records) => records,
                _ => Vec::new(),
            };
            (outcomes, data)
        }
    };
    Ok(Reply::Answer(Answer {
        about: format!("what the action `{}` did", action.name),
        value: json!({
            "resource": slug,
            "action": action.name,
            "outcomes": outcomes.into_iter().map(super::truncated).collect::<Vec<_>>(),
            "data": data.map(super::truncated),
        }),
    }))
}

/// The actions of `resource` that `caller` may run through the server: those that its MCP access
/// opens and the grant and the policy allow, as the user runs them.
///
/// # Errors
///
/// Fails when a policy fails.
pub(super) async fn reached<U: PanelUser>(
    panel: &AnyPanel<U>,
    caller: &Caller<U>,
    resource: &dyn Resource<U>,
) -> laravel::Result<Vec<ExposedAction>> {
    let exposure = Interface::Mcp.exposure(resource);
    let mut allowed = Vec::new();
    for &name in exposure.actions() {
        if can(caller, resource, Operation::Action(name)).await?.is_allowed() {
            allowed.push((name, false));
        }
    }
    for &name in exposure.bulk_actions() {
        if can(caller, resource, Operation::BulkAction(name)).await?.is_allowed() {
            allowed.push((name, true));
        }
    }
    if allowed.is_empty() {
        return Ok(Vec::new());
    }
    let schema = Exposed::new(panel, &caller.user, resource, Interface::Mcp)
        .schema()
        .await?;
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

/// The actions of the panel's pages that `caller` may run through the server: those that
/// [`Mcp::action`](crate::ai::Mcp::action) opens, for a grant with `actions` over every resource,
/// on a page that lets the user in.
///
/// # Errors
///
/// Fails when a page's access check fails.
pub(super) async fn panel_actions<U: PanelUser>(
    panel: &AnyPanel<U>,
    caller: &Caller<U>,
) -> laravel::Result<Vec<ExposedAction>> {
    let mcp = panel.mcp_settings();
    if mcp.actions.is_empty() || !has_every_action(caller) {
        return Ok(Vec::new());
    }
    let mut actions = Vec::new();
    for name in &mcp.actions {
        let Some(runner) = panel
            .page_actions
            .iter()
            .find(|runner| (runner.names)(panel).iter().any(|action| action == name))
        else {
            continue;
        };
        match (runner.exposed)(panel, &caller.user, name).await {
            Ok(action) => actions.push(action),
            Err(error) if error.status().is_client_error() => {}
            Err(error) => return Err(error),
        }
    }
    Ok(actions)
}

/// Whether the resource `slug` opens a record action named `name`, which one key runs, rather than
/// a bulk action of the name on a selection of one.
fn is_record_action<U: PanelUser>(call: &Call<'_, U>, slug: &str, name: &str) -> bool {
    call.panel
        .resources()
        .find(|resource| resource.identity().slug() == slug)
        .is_some_and(|resource| {
            let exposure = Interface::Mcp.exposure(resource);
            exposure.actions().contains(&name) || !exposure.bulk_actions().contains(&name)
        })
}

/// What the user confirms: the action and the records it runs on, by their titles.
fn message<U: PanelUser>(
    call: &Call<'_, U>,
    resource: &dyn Resource<U>,
    action: &ExposedAction,
    keys: &[String],
    titles: &[String],
) -> String {
    let panel = call.panel;
    let quoted: Vec<String> = titles.iter().map(|title| format!("“{title}”")).collect();
    match (action.target, keys.len()) {
        (ActionTarget::Resource, _) | (_, 0) => panel.trans("mcp.confirmation.run", &[("action", &action.label)]),
        (ActionTarget::Record, _) | (_, 1) => panel.trans(
            "mcp.confirmation.record",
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
            let labels = resource.identity().labels();
            let label = match count {
                1 => labels.model_label.text(),
                _ => labels.plural_model_label.text(),
            };
            crate::i18n::replace(
                &panel.trans_choice("mcp.confirmation.records", count),
                &[("action", &action.label), ("label", &label), ("records", &records)],
            )
        }
    }
}

/// The page of the panel whose modal confirms `action` on the one record of `keys`: the list's link
/// that opens a row's action (P8's deep link), for an action of the table's rows that opens a modal.
fn deep_link<U: PanelUser>(
    call: &Call<'_, U>,
    resource: &dyn Resource<U>,
    action: &ExposedAction,
    keys: &[String],
) -> Option<String> {
    let [key] = keys else {
        return None;
    };
    if action.target != ActionTarget::Record {
        return None;
    }
    let declared = resource.schema().declared();
    let row = declared
        .table
        .record_actions
        .iter()
        .flat_map(ActionItem::actions)
        .find(|row| row.name == action.name)?;
    let opens_modal = row.requires_confirmation
        || row.schema.is_some()
        || row.modal_content.is_some()
        || !row.extra_footer_actions.is_empty();
    (!row.in_modal && opens_modal).then(|| {
        let list = call.panel.url(&format!("/{}", resource.identity().slug()));
        crate::macro_support::action_url(list, &action.name, key.as_str())
    })
}

fn client_selection(selection: SelectionArgument) -> Result<ClientSelection, Failure> {
    let SelectionArgument {
        keys,
        all,
        read,
        search,
        filters,
        except,
    } = selection;
    match (all, keys.is_empty()) {
        (true, true) => Ok(ClientSelection::All {
            read,
            search,
            filters,
            except: except.into_iter().map(Key::into_text).collect(),
        }),
        (false, false) if read.is_none() && search.is_none() && filters.is_empty() && except.is_empty() => {
            Ok(ClientSelection::Keys(keys.into_iter().map(Key::into_text).collect()))
        }
        _ => Err(invalid(
            "A selection is `{ keys }`, or `{ all: true }` with an optional `search`, `filters` and `except`.",
        )),
    }
}

/// The versions that a client sent, as text, by key, without those it sent as `null`.
fn version_texts(versions: BTreeMap<String, Value>) -> BTreeMap<String, String> {
    versions
        .into_iter()
        .filter(|(_, version)| !version.is_null())
        .map(|(key, version)| (key, version_text(&version)))
        .collect()
}

/// Refuses a run of an action that requires versions, before the user is asked to confirm it, unless
/// it carries the version of each record of `keys` that it runs on, since a run without one would
/// run whatever the record's version.
fn require_versions(action: &ExposedAction, run: &RunOn, keys: &[String]) -> Result<(), Failure> {
    if !action.requires_version {
        return Ok(());
    }
    match run {
        RunOn::Record { version: None, .. } => Err(invalid(
            "This action requires the record's `version`, as get-record gave it.",
        )),
        RunOn::Records { versions, .. } => {
            let missing: Vec<&str> = keys
                .iter()
                .filter(|key| !versions.contains_key(*key))
                .map(String::as_str)
                .collect();
            match missing.as_slice() {
                [] => Ok(()),
                missing => Err(invalid(&format!(
                    "This action requires the `versions` of its records, as get-record gave them, and has none for \
                     {}.",
                    missing.join(", ")
                ))),
            }
        }
        RunOn::Record { .. } | RunOn::Resource => Ok(()),
    }
}

fn unknown_action(slug: &str, name: &str, run: &RunOn) -> Failure {
    let what = match run {
        RunOn::Record { .. } => "on a record",
        RunOn::Resource => "on no record",
        RunOn::Records { .. } => "on a selection of records",
    };
    ToolError::new(
        "not_found",
        format!(
            "No action `{name}` of `{slug}` that runs {what} is open to you: describe-resources lists those that are."
        ),
    )
    .into()
}

fn invalid(message: &str) -> Failure {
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
            requires_confirmation: true,
            requires_password_confirmation: false,
            requires_version,
            is_queued: false,
            input: Some(json!({})),
        }
    }

    fn refusal(result: Result<(), Failure>) -> String {
        match result {
            Err(Failure::Tool(error)) => error.message,
            Err(_) => panic!("a tool error"),
            Ok(()) => panic!("a refusal"),
        }
    }

    #[test]
    fn a_run_that_requires_versions_carries_each_record_s() {
        let action = publish(true, ActionTarget::Record);
        let unversioned = RunOn::Record {
            key: "7".into(),
            version: None,
        };
        assert!(refusal(require_versions(&action, &unversioned, &["7".into()])).contains("`version`"));
        let versioned = RunOn::Record {
            key: "7".into(),
            version: Some("3".into()),
        };
        assert!(require_versions(&action, &versioned, &["7".into()]).is_ok());

        let action = publish(true, ActionTarget::Records);
        let keys = ["7".to_owned(), "8".to_owned()];
        let selection = |versions: BTreeMap<String, String>| RunOn::Records {
            selection: ClientSelection::Keys(keys.to_vec()),
            versions,
        };
        let incomplete = selection(version_texts(BTreeMap::from([
            ("7".to_owned(), json!(3)),
            ("8".to_owned(), Value::Null),
        ])));
        assert!(refusal(require_versions(&action, &incomplete, &keys)).ends_with("has none for 8."));
        let complete = selection(BTreeMap::from([("7".into(), "3".into()), ("8".into(), "5".into())]));
        assert!(require_versions(&action, &complete, &keys).is_ok());

        let action = publish(false, ActionTarget::Records);
        assert!(require_versions(&action, &selection(BTreeMap::new()), &keys).is_ok());
    }
}
