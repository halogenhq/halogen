use std::collections::BTreeMap;

use laravel::http::{StatusCode, header};
use laravel::prelude::*;
use laravel::queue::BatchId;
use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use super::{Call, Place, RouteParams, body};
use crate::PanelUser;
use crate::action::{BulkOutcome, RecordOutcome};
use crate::ai::Operation;
use crate::api::etag::IfMatch;
use crate::api::problem;
use crate::panel::AnyPanel;
use crate::records::{ExposedAction, RecordSelection, ResourceError, RunResult, RunTarget};
use crate::schema::{AcceptedRun, ActionRunResult};
use crate::table::option_text;

// With `If-Match`, the selection takes keys alone, and a record changed since is a `412` before any runs.
pub(crate) async fn store<U: PanelUser>(
    panel: &AnyPanel<U>,
    place: &Place,
    params: RouteParams,
    mut request: Request,
) -> laravel::Result<Response> {
    let name = params.action.clone().ok_or_else(|| laravel::abort(404))?;
    let call = Call::with(panel, &request, place, &params, |exposure| {
        if exposure.bulk_actions().contains(&name.as_str()) {
            Operation::BulkAction(&name)
        } else {
            Operation::Action(&name)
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
    let records = call.records();
    if !is_bulk && selected.as_ref().is_some_and(Selected::names_records) {
        match records.action(&name, &RunTarget::Resource).await {
            Ok(_) => {
                return Err(InvalidInput::new()
                    .with("selection", "This action runs on no record: name none.")
                    .into());
            }
            Err(ResourceError::NotFound) => {}
            Err(error) => return Err(error.into()),
        }
    }
    let run = run_on(is_bulk, selected)?;
    let action = match records.action(&name, &run).await {
        Ok(action) => action,
        Err(ResourceError::NotFound) if run == RunTarget::Resource => {
            let on_record = RunTarget::Record {
                key: String::new(),
                version: None,
            };
            records.action(&name, &on_record).await?;
            return Err(InvalidInput::new()
                .with("selection.keys", "This action runs on a record: name its key.")
                .into());
        }
        Err(error) => return Err(error.into()),
    };
    let keys = records
        .keys(&action, &run)
        .await
        .map_err(|error| in_selection(error.into()))?;
    let run = match run {
        RunTarget::Record { key, .. } => match versioned(&call, &request, &action, &key).await? {
            Versioned::Stale => return call.stale(&key).await,
            Versioned::Version(version) => RunTarget::Record { key, version },
        },
        RunTarget::Records { selection, .. } => RunTarget::Records {
            selection,
            versions: if action.requires_version {
                versions(&request, &keys)?
            } else {
                BTreeMap::new()
            },
        },
        RunTarget::Resource => RunTarget::Resource,
    };
    let stale_key = match &run {
        RunTarget::Record { key, version: Some(_) } => Some(key.clone()),
        _ => None,
    };
    let ran = match records
        .run_action(&action, run, keys.clone(), input, call.reads())
        .await
    {
        Ok(ran) => ran,
        // Another run changed a record between the check and its lock.
        Err(ResourceError::Stale(stale)) => {
            return match stale_key {
                Some(key) => call.stale(&key).await,
                None => Err(laravel::abort_with(412, stale.to_string())),
            };
        }
        Err(error) => return Err(problem::under("input", error.into())),
    };
    match ran {
        RunResult::Queued { batch, .. } => Ok(accepted(call.panel, batch)),
        RunResult::Ran(result) => {
            let mut outcome = BulkOutcome::new(&keys);
            for key in &keys {
                outcome.set(key, None, RecordOutcome::Succeeded);
            }
            answered(&outcome, result.data_value()?.cloned())
        }
        RunResult::Outcome(mut outcome) => {
            let result = outcome.result.take();
            let data = result.as_ref().map(|result| result.data_value()).transpose()?;
            answered(&outcome, data.flatten().cloned())
        }
    }
}

// The run that the queue took, which `GET /api/runs/{batch}` follows.
pub(super) fn accepted<U: PanelUser>(panel: &AnyPanel<U>, batch: BatchId) -> Response {
    let location = panel.url(&format!("/api/runs/{batch}"));
    (
        StatusCode::ACCEPTED,
        [
            (header::LOCATION, location.as_str()),
            (header::CACHE_CONTROL, "no-store"),
        ],
        Json(AcceptedRun { run: location.clone() }),
    )
        .into_response()
}

fn input(body: &Map<String, Value>) -> laravel::Result<Map<String, Value>> {
    match body.get("input") {
        None | Some(Value::Null) => Ok(Map::new()),
        Some(Value::Object(input)) => Ok(input.clone()),
        Some(_) => Err(InvalidInput::new().with("input", "The input must be an object.").into()),
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
struct Selected {
    keys: Vec<String>,
    all: bool,
    except: Vec<String>,
    filters: Map<String, Value>,
    search: Option<String>,
    tab: Option<String>,
    lens: Option<String>,
}

impl Selected {
    fn names_records(&self) -> bool {
        self.all || !self.keys.is_empty()
    }

    fn of(body: &Map<String, Value>) -> laravel::Result<Option<Self>> {
        let selection = match body.get("selection") {
            None | Some(Value::Null) => return Ok(None),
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
                ("tab", Value::String(tab)) => selected.tab = Some(tab.clone()),
                ("lens", Value::String(lens)) => selected.lens = Some(lens.clone()),
                ("all" | "filters" | "search" | "tab" | "lens", _) => {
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
        if invalid.is_empty() {
            Ok(Some(selected))
        } else {
            Err(invalid.into())
        }
    }
}

fn run_on(is_bulk: bool, selected: Option<Selected>) -> laravel::Result<RunTarget> {
    if is_bulk {
        let Some(selected) = selected else {
            return Err(InvalidInput::new()
                .with(
                    "selection",
                    "This action runs on a selection of records: send their `keys`, or `all`.",
                )
                .into());
        };
        let narrows = selected.tab.is_some()
            || selected.lens.is_some()
            || selected.search.is_some()
            || !selected.filters.is_empty()
            || !selected.except.is_empty();
        let selection = match (selected.all, selected.keys.is_empty()) {
            (true, true) => RecordSelection::All {
                tab: selected.tab,
                lens: selected.lens,
                search: selected.search,
                filters: selected.filters,
                except: selected.except,
            },
            (false, _) if !narrows => RecordSelection::Keys(selected.keys),
            _ => {
                return Err(InvalidInput::new()
                    .with(
                        "selection",
                        "A selection is `keys`, or `all` with an optional `tab` or `lens`, `search`, `filters` and `except`.",
                    )
                    .into());
            }
        };
        return Ok(RunTarget::Records {
            selection,
            versions: BTreeMap::new(),
        });
    }
    let selected = selected.unwrap_or_default();
    if selected.all || selected.keys.len() > 1 {
        return Err(InvalidInput::new()
            .with("selection.keys", "This action runs on one record: name its key alone.")
            .into());
    }
    Ok(match selected.keys.into_iter().next() {
        Some(key) => RunTarget::Record { key, version: None },
        None => RunTarget::Resource,
    })
}

enum Versioned {
    Version(Option<Value>),
    Stale,
}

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
        Some(precondition) => Versioned::Version(Some(precondition.current)),
        None => Versioned::Version(None),
    })
}

// None for `*`, which runs whatever their versions.
fn versions(request: &Request, keys: &[String]) -> laravel::Result<BTreeMap<String, Value>> {
    let header = request.header("if-match").ok_or_else(problem::precondition_required)?;
    let asked = IfMatch::parse(header);
    if asked == IfMatch::Any {
        return Ok(BTreeMap::new());
    }
    keys.iter()
        .map(|key| {
            asked
                .version_of(key, &Value::Null)
                .map(|version| (key.clone(), version))
                .ok_or_else(problem::precondition_required)
        })
        .collect()
}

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

fn answered(outcome: &BulkOutcome, data: Option<Value>) -> laravel::Result<Response> {
    let body = ActionRunResult {
        records: outcome.to_schema(),
        data: data.unwrap_or_default(),
    };
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_selection_is_keys_or_every_record_but_some() {
        let body = json!({ "selection": { "all": true, "tab": "pending", "except": ["7", 8], "search": "spam" } });
        let selected = Selected::of(body.as_object().unwrap()).unwrap().unwrap();
        assert!(selected.all);
        assert_eq!(selected.except, ["7", "8"]);
        let RunTarget::Records {
            selection: RecordSelection::All { tab, search, .. },
            ..
        } = run_on(true, Some(selected)).unwrap()
        else {
            panic!("a bulk run on every record");
        };
        assert_eq!((tab.as_deref(), search.as_deref()), (Some("pending"), Some("spam")));

        let body = json!({ "selection": { "keys": "7", "everything": true } });
        let error = Selected::of(body.as_object().unwrap()).unwrap_err();
        let invalid = error.downcast_ref::<InvalidInput>().unwrap();
        assert!(invalid.errors().contains_key("selection.keys"));
        assert!(invalid.errors().contains_key("selection.everything"));

        for selection in [
            json!({ "keys": ["7"], "all": true }),
            json!({ "keys": ["7"], "except": ["8"] }),
            json!({ "keys": ["7"], "tab": "pending" }),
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
    fn a_bulk_run_tells_an_empty_selection_from_none() {
        for body in [json!({ "selection": { "keys": [] } }), json!({ "selection": {} })] {
            let selected = Selected::of(body.as_object().unwrap()).unwrap();
            let RunTarget::Records {
                selection: RecordSelection::Keys(keys),
                ..
            } = run_on(true, selected).unwrap()
            else {
                panic!("{body} selects keys");
            };
            assert!(keys.is_empty());
        }
        for body in [json!({}), json!({ "selection": null })] {
            let error = run_on(true, Selected::of(body.as_object().unwrap()).unwrap()).unwrap_err();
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
        assert!(matches!(run_on(false, Some(one)).unwrap(), RunTarget::Record { .. }));
        for none in [None, Some(Selected::default())] {
            assert_eq!(run_on(false, none).unwrap(), RunTarget::Resource);
        }
        let two = Selected {
            keys: vec!["7".into(), "8".into()],
            ..Selected::default()
        };
        assert!(run_on(false, Some(two)).is_err());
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
