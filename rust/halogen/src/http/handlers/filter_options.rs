use std::collections::HashSet;
use std::sync::{Mutex, OnceLock, PoisonError};

use laravel::prelude::*;
use serde_json::Value;

use crate::PanelId;
use crate::form::OPTIONS_LIMIT;
use crate::form::options::{FieldOptions, OptionsQuery, form_options};
use crate::panel::AnyPanel;
use crate::relation_manager::bind_on;
use crate::resource::RecordOptions;
use crate::resource::engine::managers::BoundRelation;
use crate::resource::pages::table_schema;
use crate::schema::{Operation, SelectOption};
use crate::tenancy::{FiveSegments, Segments};
use crate::{Panel, PanelUser, Resource};

// Only for a user who may `view_any` the resource's records, and for a relationship's filter the related model's, whose
// query scope the options keep to.
pub(crate) async fn index<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, filter))): Params<Segments<(String, String)>>,
    request: Request,
) -> laravel::Result<Json<Vec<SelectOption>>> {
    let resource = &panel.list_at(&user, &slug).await?;
    options(&panel, &user, &**resource, &filter, &request).await
}

async fn options<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    filter: &str,
    request: &Request,
) -> laravel::Result<Json<Vec<SelectOption>>> {
    if !resource.authorization().can_view_any(Some(user)).await? {
        return Err(laravel::abort(403));
    }
    let table = table_schema(resource, Some(user)).await?;
    let Some(shown) = table.filters.iter().find(|candidate| candidate.name == filter) else {
        return Err(laravel::abort(404));
    };
    let (search, values) = asked_options(request);
    if shown.props.get("searchResults") == Some(&Value::Bool(true)) {
        let found = resource
            .reads()
            .filter_search_results(filter, search.as_deref().unwrap_or_default(), values)
            .await?;
        return found.map(Json).ok_or_else(|| laravel::abort(404));
    }
    let relationship = shown.props.get("relationship");
    let (Some(Value::String(key)), Some(Value::String(title))) = (
        relationship.and_then(|relationship| relationship.get("name")),
        relationship.and_then(|relationship| relationship.get("titleAttribute")),
    ) else {
        return Err(laravel::abort(404));
    };
    let Some(related) = panel.related(Some(user), resource, key).await? else {
        return Err(laravel::abort(403));
    };
    panel.authorize_offered(user, related).await?;
    let title = interned(title);
    let mut options = resource
        .reads()
        .relationship_filter_options(key)
        .unwrap_or_else(|| RecordOptions::new(title, OPTIONS_LIMIT));
    if values.is_empty() {
        options.set_search(search.as_deref());
        return Ok(Json(related.reads().record_options(user, &options).await?.into_items()));
    }
    let keys: Vec<Value> = values.into_iter().map(Value::String).collect();
    let labels = related.reads().record_options_for(Some(user), &options, &keys).await?;
    Ok(Json(labels.into_iter().flatten().collect()))
}

pub(crate) mod fields {
    use super::*;

    pub(crate) async fn index<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, filter, field))): Params<Segments<(String, String, String)>>,
        request: Request,
    ) -> laravel::Result<Json<FieldOptions>> {
        let resource = &panel.list_at(&user, &slug).await?;
        field_options(&panel, &user, &**resource, (&filter, &field), &request).await
    }
}

pub(crate) mod relation_managers {
    use super::*;

    pub(crate) async fn index<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, relation, filter))): Params<Segments<(String, String, String, String)>>,
        request: Request,
    ) -> laravel::Result<Json<Vec<SelectOption>>> {
        let manager = filtered(&panel, &user, (&slug, &key, &relation)).await?;
        options(&panel, &user, &*manager, &filter, &request).await
    }

    pub(crate) mod fields {
        use super::*;

        pub(crate) async fn index<U: PanelUser, I: PanelId>(
            panel: Inject<Panel<U, I>>,
            Authenticated(user): Authenticated<U>,
            Params(Segments((slug, key, relation, filter, field))): Params<Segments<FiveSegments>>,
            request: Request,
        ) -> laravel::Result<Json<FieldOptions>> {
            let manager = filtered(&panel, &user, (&slug, &key, &relation)).await?;
            field_options(&panel, &user, &*manager, (&filter, &field), &request).await
        }
    }

    // The View page's table filters too, whether or not the user may edit the owner.
    async fn filtered<'a, U: PanelUser>(
        panel: &'a AnyPanel<U>,
        user: &U,
        (slug, key, relation): (&str, &str, &str),
    ) -> laravel::Result<Box<dyn BoundRelation<U> + 'a>> {
        match bind_on(panel, user, slug, key, relation, Operation::View).await {
            Ok(manager) => Ok(manager),
            Err(_) => bind_on(panel, user, slug, key, relation, Operation::Edit).await,
        }
    }
}

// The options of a field of a filter's form, by the rules of the form of a page.
async fn field_options<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    (filter, field): (&str, &str),
    request: &Request,
) -> laravel::Result<Json<FieldOptions>> {
    if !resource.authorization().can_view_any(Some(user)).await? {
        return Err(laravel::abort(403));
    }
    let table = table_schema(resource, Some(user)).await?;
    let is_shown = table.filters.iter().any(|candidate| candidate.name == filter);
    let forms = resource.schema().filter_forms();
    let Some((_, form)) = forms.into_iter().find(|(name, _)| is_shown && *name == filter) else {
        return Err(laravel::abort(404));
    };
    let access = form.access(user).await?;
    let query = OptionsQuery::of(request);
    form_options(panel, user, form, (&access, Operation::Create), field, query)
        .await
        .map(Json)
}

// What the user typed, or the chosen values whose labels the list wants.
pub(crate) fn asked_options(request: &Request) -> (Option<String>, Vec<String>) {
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
    (search, values)
}

// The titles come from the panel's own schemas, never from the request, so the few distinct ones are kept for good.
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
