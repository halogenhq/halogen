//! A resource's actions, `POST {api}/{resource}/actions/{action}`, which its `ApiAccess` opens with
//! `action::<A>()` and `bulk_action::<A>()`.

use std::collections::BTreeMap;

use laravel::http::{StatusCode, header};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::{Map, Value, json};

use super::{Call, Place, RouteParams, body};
use crate::action::{BulkOutcome, RecordOutcome, version_text};
use crate::ai::Operation;
use crate::api::etag::IfMatch;
use crate::api::problem;
use crate::http::PanelUser;
use crate::panel::AnyPanel;
use crate::resource::exposed::{ClientSelection, ExposedAction, Ran, RunOn};
use crate::table::option_text;

/// Runs the action that the path names with the body's `selection` and `input`, through the same
/// run as the MCP server's (see [`Exposed::run_action`](crate::resource::exposed::Exposed::run_action)):
/// the action's `authorize` on each record, its input's rules, its rate limit, its transaction, and
/// its write events with the API as their origin. It answers `200` with what it did with each
/// selected record and the action's data: `{ "records": [{ "key", "title", "outcome", "reason" }],
/// "data": .. }`.
///
/// - **An action of one record** takes `{ "keys": [key] }`, and an action of the resource as a whole
///   no key. One that [requires the version](crate::ActionDefinition::requires_version) needs
///   `If-Match`, as an update does: a `428` without it, and a `412` with the record as it is now for
///   a version that it no longer has.
/// - **A bulk action** takes `{ "keys": [..] }`, or `{ "all": true, "filters", "search", "read",
///   "except": [..] }` for every record that the list's filters, search and tab find but those that
///   `except` names, as the list's "select all" resolves it. One that requires the versions takes
///   each selected record's `ETag` in `If-Match`, so it takes keys alone, and a record changed since
///   is a `412` before any runs.
/// - **A queued action** answers `202` once the run is checked, with the URL of its run in
///   `Location`, which reads how it goes and, once it ends, its outcomes.
///
/// An action that the resource's `ApiAccess` doesn't open is a `404`. Invalid input is a `422` whose
/// pointers are under `/input`, and a selection that the action can't take a `422` under
/// `/selection`. The action's confirmation is the client's own to ask for: a call runs it. An action
/// that answers with a file is a `406`, one that asks for the user's password a `423`, and no run
/// offers an undo or a toast.
pub(crate) async fn store<U: PanelUser>(
    panel: &AnyPanel<U>,
    place: &Place,
    params: RouteParams,
    mut request: Request,
) -> laravel::Result<Response> {
    let name = params.action.clone().ok_or_else(|| laravel::abort(404))?;
    let call = Call::with(panel, &request, place, &params, |exposure| {
        match exposure.bulk_actions().contains(&name.as_str()) {
            true => Operation::BulkAction(&name),
            false => Operation::Action(&name),
        }
    })
    .await?;
    let body = body(&mut request).await?;
    let input = input(&body)?;
    let selected = Selected::of(&body)?;
    let is_bulk = call
        .resource
        .schema()
        .api_access()
        .bulk_actions()
        .contains(&name.as_str());
    let exposed = call.exposed();
    let run = run_on(is_bulk, selected)?;
    let action = match exposed.action(&name, &run).await {
        Ok(action) => action,
        Err(error) if run == RunOn::Resource && error.status() == StatusCode::NOT_FOUND => {
            let on_record = RunOn::Record {
                key: String::new(),
                version: None,
            };
            exposed.action(&name, &on_record).await?;
            return Err(InvalidInput::new()
                .with("selection.keys", "This action runs on a record: name its key.")
                .into());
        }
        Err(error) => return Err(error),
    };
    let keys = exposed.keys(&action, &run).await.map_err(in_selection)?;
    let run = match run {
        RunOn::Record { key, .. } => match versioned(&call, &request, &action, &key).await? {
            Versioned::Stale => return call.stale(&key).await,
            Versioned::Version(version) => RunOn::Record { key, version },
        },
        RunOn::Records { selection, .. } => RunOn::Records {
            selection,
            versions: match action.requires_version {
                true => versions(&request, &keys)?,
                false => BTreeMap::new(),
            },
        },
        RunOn::Resource => RunOn::Resource,
    };
    let stale_key = match &run {
        RunOn::Record { key, version: Some(_) } => Some(key.clone()),
        _ => None,
    };
    let ran = match exposed.run_action(&action, run, keys.clone(), input).await {
        Ok(ran) => ran,
        // Another run changed a record between the check and its lock.
        Err(error) if error.status() == StatusCode::CONFLICT => {
            return match stale_key {
                Some(key) => call.stale(&key).await,
                None => Err(laravel::abort_with(412, error.to_string())),
            };
        }
        Err(error) => return Err(problem::under("input", error)),
    };
    match ran {
        Ran::Queued { batch, .. } => {
            let location = call.panel.url(&format!("/api/runs/{batch}"));
            Ok((
                StatusCode::ACCEPTED,
                [
                    (header::LOCATION, location.as_str()),
                    (header::CACHE_CONTROL, "no-store"),
                ],
                Json(json!({ "run": location })),
            )
                .into_response())
        }
        Ran::Result(result) => {
            let mut outcome = BulkOutcome::new(&keys);
            for key in &keys {
                outcome.set(key, None, RecordOutcome::Succeeded);
            }
            answered(&outcome, result.data_value()?.cloned())
        }
        Ran::Outcome(mut outcome) => {
            let result = outcome.result.take();
            let data = result.as_ref().map(|result| result.data_value()).transpose()?;
            answered(&outcome, data.flatten().cloned())
        }
    }
}

/// The body's `input`, an object, or an empty one without it.
fn input(body: &Map<String, Value>) -> laravel::Result<Map<String, Value>> {
    match body.get("input") {
        None | Some(Value::Null) => Ok(Map::new()),
        Some(Value::Object(input)) => Ok(input.clone()),
        Some(_) => Err(InvalidInput::new().with("input", "The input must be an object.").into()),
    }
}

/// The records that the body's `selection` names.
#[derive(Debug, Clone, Default, PartialEq)]
struct Selected {
    keys: Vec<String>,
    all: bool,
    except: Vec<String>,
    filters: Map<String, Value>,
    search: Option<String>,
    read: Option<String>,
}

impl Selected {
    fn of(body: &Map<String, Value>) -> laravel::Result<Self> {
        let selection = match body.get("selection") {
            None | Some(Value::Null) => return Ok(Self::default()),
            Some(Value::Object(selection)) => selection,
            Some(_) => {
                return Err(InvalidInput::new()
                    .with("selection", "The selection must be an object.")
                    .into());
            }
        };
        let mut invalid = InvalidInput::new();
        let mut selected = Self::default();
        let keys = |name: &str, value: &Value, invalid: &mut InvalidInput| match value {
            Value::Array(keys) => keys.iter().filter_map(option_text).collect(),
            _ => {
                invalid.add(format!("selection.{name}"), "It must be a list of keys.");
                Vec::new()
            }
        };
        for (name, value) in selection {
            match (name.as_str(), value) {
                ("keys", value) => selected.keys = keys("keys", value, &mut invalid),
                ("except", value) => selected.except = keys("except", value, &mut invalid),
                ("all", Value::Bool(all)) => selected.all = *all,
                ("filters", Value::Object(filters)) => selected.filters = filters.clone(),
                ("search", Value::String(search)) => selected.search = Some(search.clone()),
                ("read", Value::String(read)) => selected.read = Some(read.clone()),
                ("all" | "filters" | "search" | "read", _) => {
                    invalid.add(format!("selection.{name}"), "It isn't of the type that it takes.");
                }
                _ => {
                    invalid.add(
                        format!("selection.{name}"),
                        format!("`{name}` isn't part of a selection."),
                    );
                }
            }
        }
        match invalid.is_empty() {
            true => Ok(selected),
            false => Err(invalid.into()),
        }
    }
}

/// What a run of a bulk action, when `is_bulk`, or of another action runs on, as `selected` names it.
fn run_on(is_bulk: bool, selected: Selected) -> laravel::Result<RunOn> {
    if is_bulk {
        let narrows = selected.read.is_some()
            || selected.search.is_some()
            || !selected.filters.is_empty()
            || !selected.except.is_empty();
        let selection = match (selected.all, selected.keys.is_empty()) {
            (true, true) => ClientSelection::All {
                read: selected.read,
                search: selected.search,
                filters: selected.filters,
                except: selected.except,
            },
            (false, _) if !narrows => ClientSelection::Keys(selected.keys),
            _ => {
                return Err(InvalidInput::new()
                    .with(
                        "selection",
                        "A selection is `keys`, or `all` with an optional `read`, `search`, `filters` and `except`.",
                    )
                    .into());
            }
        };
        return Ok(RunOn::Records {
            selection,
            versions: BTreeMap::new(),
        });
    }
    if selected.all || selected.keys.len() > 1 {
        return Err(InvalidInput::new()
            .with("selection.keys", "This action runs on one record: name its key alone.")
            .into());
    }
    Ok(match selected.keys.into_iter().next() {
        Some(key) => RunOn::Record { key, version: None },
        None => RunOn::Resource,
    })
}

/// The version that a run on one record sends.
enum Versioned {
    /// The record's version, for an action that requires it, as `If-Match` names it.
    Version(Option<String>),
    /// `If-Match` names another version.
    Stale,
}

/// The version that a run of `action` on the record whose route key is `key` sends: none for an
/// action that requires none or a resource that checks none.
///
/// # Errors
///
/// A `428` without `If-Match` for an action that requires the version.
async fn versioned<U: PanelUser>(
    call: &Call<'_, U>,
    request: &Request,
    action: &ExposedAction,
    key: &str,
) -> laravel::Result<Versioned> {
    if !action.requires_version {
        return Ok(Versioned::Version(None));
    }
    Ok(match call.precondition(request, key).await? {
        Some(precondition) if !precondition.holds() => Versioned::Stale,
        Some(precondition) => Versioned::Version(Some(version_text(&precondition.current))),
        None => Versioned::Version(None),
    })
}

/// The versions that `If-Match` sends of the records whose route keys are `keys`, as text: none
/// for `*`, which runs whatever their versions.
///
/// # Errors
///
/// A `428` without `If-Match`, or with no tag for one of the records.
fn versions(request: &Request, keys: &[String]) -> laravel::Result<BTreeMap<String, String>> {
    let header = request.header("if-match").ok_or_else(problem::precondition_required)?;
    let asked = IfMatch::parse(header);
    if asked == IfMatch::Any {
        return Ok(BTreeMap::new());
    }
    keys.iter()
        .map(|key| {
            asked
                .version_of(key, &Value::Null)
                .map(|version| (key.clone(), version_text(&version)))
                .ok_or_else(problem::precondition_required)
        })
        .collect()
}

/// `error`, of a selection that the run can't resolve, with its failed parts under the body's
/// `selection`.
fn in_selection(error: laravel::Error) -> laravel::Error {
    let Some(invalid) = error.downcast_ref::<InvalidInput>() else {
        return error;
    };
    let mut moved = InvalidInput::new();
    for (key, messages) in invalid.errors() {
        let key = match key.as_str() {
            "selection" => key.clone(),
            part => format!("selection.{part}"),
        };
        for message in messages {
            moved.add(key.clone(), message.clone());
        }
    }
    moved.into()
}

/// The answer of a run that ended during the request: what it did with each record, and its data.
fn answered(outcome: &BulkOutcome, data: Option<Value>) -> laravel::Result<Response> {
    let records = outcome.to_schema().records;
    Ok((
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({ "records": records, "data": data })),
    )
        .into_response())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_selection_is_keys_or_every_record_but_some() {
        let body = json!({ "selection": { "all": true, "read": "pending", "except": ["7", 8], "search": "spam" } });
        let selected = Selected::of(body.as_object().unwrap()).unwrap();
        assert!(selected.all);
        assert_eq!(selected.except, ["7", "8"]);
        let RunOn::Records {
            selection: ClientSelection::All { read, search, .. },
            ..
        } = run_on(true, selected).unwrap()
        else {
            panic!("a bulk run on every record");
        };
        assert_eq!((read.as_deref(), search.as_deref()), (Some("pending"), Some("spam")));

        let body = json!({ "selection": { "keys": "7", "everything": true } });
        let error = Selected::of(body.as_object().unwrap()).unwrap_err();
        let invalid = error.downcast_ref::<InvalidInput>().unwrap();
        assert!(invalid.errors().contains_key("selection.keys"));
        assert!(invalid.errors().contains_key("selection.everything"));

        for selection in [
            json!({ "keys": ["7"], "all": true }),
            json!({ "keys": ["7"], "except": ["8"] }),
            json!({ "keys": ["7"], "read": "pending" }),
        ] {
            let body = json!({ "selection": selection });
            let selected = Selected::of(body.as_object().unwrap()).unwrap();
            let Err(error) = run_on(true, selected) else {
                panic!("{body} runs");
            };
            let invalid = error.downcast_ref::<InvalidInput>().unwrap();
            assert!(invalid.errors().contains_key("selection"), "{body}");
        }
    }

    #[test]
    fn an_action_of_one_record_takes_one_key_or_none() {
        let one = Selected {
            keys: vec!["7".into()],
            ..Selected::default()
        };
        assert!(matches!(run_on(false, one).unwrap(), RunOn::Record { .. }));
        assert_eq!(run_on(false, Selected::default()).unwrap(), RunOn::Resource);
        let two = Selected {
            keys: vec!["7".into(), "8".into()],
            ..Selected::default()
        };
        assert!(run_on(false, two).is_err());
    }

    #[test]
    fn a_selection_s_failures_point_under_it() {
        let error = in_selection(
            InvalidInput::new()
                .with("filters.status", "`status` isn't a filter of these records.")
                .with("selection", "The selection holds more than 100 records.")
                .into(),
        );
        let invalid = error.downcast_ref::<InvalidInput>().unwrap();
        assert!(invalid.errors().contains_key("selection.filters.status"));
        assert!(invalid.errors().contains_key("selection"));
    }

    #[test]
    fn input_is_an_object_or_nothing() {
        assert!(input(json!({}).as_object().unwrap()).unwrap().is_empty());
        assert!(input(json!({ "input": [1] }).as_object().unwrap()).is_err());
    }
}
