use std::sync::Arc;

use laravel::inertia::{self, Prop};
use serde_json::Value;

use crate::form::translatable::in_locale_of;
use crate::resource::TableQuery;
use crate::resource::pages::{applied, table_schema};
use crate::schema::Operation;
use crate::schema::props::RecordNavigation;
use crate::{PanelUser, Resource};

// The parameter of a record page that holds the query string of the list that it was opened from.
const LIST: &str = "list";

// The parameter of that query string that names the lens whose list it is.
const LENS: &str = "lens";

// The neighbours of the record whose key is `key` in the list that the page was opened from, which the page asks for
// after it shows: none for a page that was opened from elsewhere.
pub(super) fn record_navigation_prop<U: PanelUser>(
    resource: &Arc<dyn Resource<U>>,
    user: Option<&U>,
    key: &Value,
    query_string: Option<&str>,
    operation: Operation,
) -> Option<Prop> {
    if !resource.navigation().has_record_navigation() {
        return None;
    }
    let list = parameter(query_string?, LIST)?;
    let (resource, user, key) = (Arc::clone(resource), user.cloned(), key.clone());
    Some(inertia::optional(async move || {
        in_locale_of(&list, record_navigation(resource, user.as_ref(), key, &list, operation)).await
    }))
}

// The query is the browser's, so it passes through what the list reads its own address with.
async fn record_navigation<U: PanelUser>(
    resource: Arc<dyn Resource<U>>,
    user: Option<&U>,
    key: Value,
    list: &str,
    operation: Operation,
) -> laravel::Result<Option<RecordNavigation>> {
    let resource = match parameter(list, LENS) {
        None => resource,
        Some(name) => match resource.lens(&name) {
            Some(lens) => lens,
            None => return Ok(None),
        },
    };
    if !resource.authorization().can_view_any(user).await? {
        return Ok(None);
    }
    let table = table_schema(&*resource, user).await?;
    let query = applied(TableQuery::parse(list), &table).apply_defaults(&table, list);
    resource
        .reads()
        .record_navigation(user, key, query, operation)
        .await
        .map(Some)
}

// `url`, where a save goes, with the query of the list that its record was opened from where it is a page of the record,
// whose View page is at `record`.
pub(super) fn keeping_list(url: String, record: &str, list: Option<&str>) -> String {
    let Some(list) = list.filter(|_| url == record || url.strip_suffix("/edit") == Some(record)) else {
        return url;
    };
    let query = form_urlencoded::Serializer::new(String::new())
        .append_pair(LIST, list)
        .finish();
    format!("{url}?{query}")
}

fn parameter(query_string: &str, name: &str) -> Option<String> {
    form_urlencoded::parse(query_string.as_bytes())
        .find(|(parameter, _)| parameter == name)
        .map(|(_, value)| value.into_owned())
}
