use laravel::http::header;
use laravel::prelude::*;
use serde_json::{Map, Value, json};

use crate::ai::{Decision, ResourceScope, Scope};
use crate::api::{auth, problem};
use crate::tenancy::Segments;
use crate::{Panel, PanelId, PanelUser};

pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Params(Segments(action)): Params<Segments<String>>,
    mut request: Request,
) -> laravel::Result<Response> {
    let caller = auth::caller::<U>(&request)?;
    let api = panel.ai.api.as_ref().ok_or_else(|| laravel::abort(404))?;
    if !api.actions.contains(&action.as_str()) {
        return Err(laravel::abort(404));
    }
    let every = ResourceScope::every(Scope::Actions);
    if !caller.grant.scopes().any(|scope| *scope == every) {
        auth::authorize(&panel, &request, Decision::InsufficientScope(every))?;
    }
    let runner = panel
        .page_actions
        .iter()
        .find(|runner| (runner.names)(&panel).contains(&action))
        .ok_or_else(|| laravel::abort(404))?;
    request.load_input().await?;
    let body: Map<String, Value> = request.json()?;
    let input = match body.get("input") {
        None | Some(Value::Null) => Map::new(),
        Some(Value::Object(input)) => input.clone(),
        Some(_) => {
            return Err(laravel::validation::InvalidInput::new()
                .with("input", "The input must be an object.")
                .into());
        }
    };
    let result = (runner.run)(&panel, &caller.user, &action, input)
        .await
        .map_err(|error| problem::under("input", error))?;
    if result.is_pending_download() {
        return Err(laravel::abort_with(
            406,
            "The action answers with a file, which a page's link downloads and the API doesn't serve.",
        ));
    }
    let data = result.data_value()?.cloned().unwrap_or(Value::Null);
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(json!({ "data": data }))).into_response())
}
