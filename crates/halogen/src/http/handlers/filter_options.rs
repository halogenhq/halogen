use std::collections::HashSet;
use std::sync::{Mutex, OnceLock, PoisonError};

use laravel::prelude::*;
use serde_json::Value;

use crate::Panel;
use crate::form::OPTIONS_LIMIT;
use crate::http::PanelUser;
use crate::schema::SelectOption;

/// The options of a relationship filter: `GET {panel}/{resource}/filters/{filter}/options` answers
/// `[{ "value", "label" }]`.
///
/// - `?search=ann` gives at most [`OPTIONS_LIMIT`] of the related records whose title contains the
///   search, ordered by title, and no search the first ones.
/// - `?values[]=3&values[]=4` gives the options of those related records, so that the list labels
///   the chosen ones before any search.
///
/// The user must be allowed to `view_any` the resource's records, as on its list page, and the
/// related model's records by its resource in the panel, whose query scope the options keep to.
/// A filter that the table withholds from the user, or any other filter, is a `404`.
pub async fn index<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params((slug, filter)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Json<Vec<SelectOption>>> {
    let resource = panel.find(&slug)?;
    if !resource.can_view_any(&user).await? {
        return Err(laravel::abort(403));
    }
    let schema = resource.index_schema(&user, &[]).await?;
    let relationship = schema
        .table
        .filters
        .iter()
        .find(|candidate| candidate.name == filter)
        .and_then(|filter| filter.props.get("relationship"));
    let (Some(Value::String(key)), Some(Value::String(title))) = (
        relationship.and_then(|relationship| relationship.get("name")),
        relationship.and_then(|relationship| relationship.get("titleAttribute")),
    ) else {
        return Err(laravel::abort(404));
    };
    let Some(related) = panel.related(&user, &**resource, key).await? else {
        return Err(laravel::abort(403));
    };
    let title = interned(title);
    let mut search = None;
    let mut values = Vec::new();
    for (name, value) in form_urlencoded::parse(request.uri().query().unwrap_or_default().as_bytes()) {
        let value = value.trim();
        match &*name {
            "search" if !value.is_empty() => search = Some(value.to_owned()),
            "values[]" if !value.is_empty() && values.len() < OPTIONS_LIMIT as usize => values.push(value.to_owned()),
            _ => {}
        }
    }
    if values.is_empty() {
        let options = related
            .record_options(&user, title, search.as_deref(), OPTIONS_LIMIT)
            .await?;
        return Ok(Json(options));
    }
    let mut options = Vec::with_capacity(values.len());
    for value in values {
        if let Some(option) = related.record_option(&user, title, &Value::String(value)).await? {
            options.push(option);
        }
    }
    Ok(Json(options))
}

/// `title` as the `&'static str` that [`Resource::record_options`](crate::Resource::record_options)
/// takes, as the typed column that the filter was built from names it. The titles come from the
/// panel's own schemas, never from the request, so the few distinct ones are kept for good.
fn interned(title: &str) -> &'static str {
    static TITLES: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let mut titles = TITLES
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    match titles.get(title) {
        Some(title) => title,
        None => {
            let title: &'static str = Box::leak(title.into());
            titles.insert(title);
            title
        }
    }
}
