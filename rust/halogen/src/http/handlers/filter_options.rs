use std::collections::HashSet;
use std::sync::{Mutex, OnceLock, PoisonError};

use laravel::prelude::*;
use serde_json::Value;

use crate::Panel;
use crate::PanelId;
use crate::form::OPTIONS_LIMIT;
use crate::http::PanelUser;
use crate::resource::RecordOptions;
use crate::schema::SelectOption;
use crate::tenancy::Segments;

/// The options of a relationship filter: `GET {panel}/{resource}/filters/{filter}/options` answers
/// `[{ "value", "label" }]`.
///
/// - `?search=ann` gives at most [`OPTIONS_LIMIT`] of the related records whose title contains the
///   search, ordered by title, and no search the first ones.
/// - `?values[]=3&values[]=4` gives the options of those related records, which one `in (..)` query
///   reads, so that the list labels the chosen ones before any search.
///
/// The user must be allowed to `view_any` the resource's records, as on its list page, and the
/// related model's records by its resource in the panel, whose query scope the options keep to, as
/// the filter's `query_with` narrows them and its `option_label_with` labels them. A filter that the
/// table withholds from the user, or any other filter, is a `404`.
pub(crate) async fn index<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, filter))): Params<Segments<(String, String)>>,
    request: Request,
) -> laravel::Result<Json<Vec<SelectOption>>> {
    let resource = &panel.resource_at(&user, &slug).await?;
    if !resource.authorization().can_view_any(Some(&user)).await? {
        return Err(laravel::abort(403));
    }
    let schema = resource.schema().index_schema(Some(&user), &[]).await?;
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
    let mut options = resource
        .reads()
        .relationship_filter_options(key)
        .unwrap_or_else(|| RecordOptions::new(title, OPTIONS_LIMIT));
    if values.is_empty() {
        options.set_search(search.as_deref());
        return Ok(Json(
            related.reads().record_options(&user, &options).await?.into_items(),
        ));
    }
    let keys: Vec<Value> = values.into_iter().map(Value::String).collect();
    let labels = related.reads().record_options_for(&user, &options, &keys).await?;
    Ok(Json(labels.into_iter().flatten().collect()))
}

/// `title` as the `&'static str` that [`RecordOptions::new`] takes, as the typed column that the filter was built from names it. The titles come from the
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
