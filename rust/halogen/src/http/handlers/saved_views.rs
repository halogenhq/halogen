// Each change is filtered by the user's key, so another user's view, shared or not, is a `404`. Tenants keep theirs
// apart, since a view may name a tenant's own records.

use std::sync::Arc;

use laravel::inertia::{self, Prop};
use laravel::prelude::*;
use laravel::validation::{InvalidInput, Rule, Rules, Sometimes};
use serde_json::Value;

use crate::form::Wording;
use crate::panel::AnyPanel;
use crate::resource::TableQuery;
use crate::resource::pages::{applied, table_schema};
use crate::saved_views::store::UserSavedViews;
use crate::saved_views::{NewSavedView, SavedViewChanges};
use crate::schema::props::{SavedView, SavedViews, TableLayout, TableState};
use crate::schema::{self, Status};
use crate::table::saved_view::{view_layout, view_query};
use crate::tenancy::Segments;
use crate::{Notification, Panel, Resource};
use crate::{PanelId, PanelUser};

const PARTIAL_COMPONENT: &str = "x-inertia-partial-component";

#[laravel::input]
#[validate(authenticated, rules = Self::rules)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StoreSavedView {
    name: String,
    query: Option<String>,
    layout: Option<Value>,
    #[serde(default)]
    shared: bool,
    #[serde(default)]
    is_default: bool,
}

impl StoreSavedView {
    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        let words = Wording::current().await;
        Ok(rules
            .field(
                "name",
                [
                    words.rule("validation.required", Rule::required()),
                    words.rule("validation.max.string", Rule::max_length(255)),
                ],
            )
            .field("query", [words.rule("validation.max.string", Rule::max_length(8000))]))
    }
}

#[laravel::input]
#[validate(authenticated, rules = Self::rules)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateSavedView {
    name: Sometimes<String>,
    query: Sometimes<Option<String>>,
    layout: Sometimes<Option<Value>>,
    shared: Sometimes<bool>,
    is_default: Sometimes<bool>,
}

impl UpdateSavedView {
    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        let words = Wording::current().await;
        Ok(rules
            .field(
                "name",
                [
                    words.rule("validation.required", Rule::required()),
                    words.rule("validation.max.string", Rule::max_length(255)),
                ],
            )
            .field("query", [words.rule("validation.max.string", Rule::max_length(8000))]))
    }
}

pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(slug)): Params<Segments<String>>,
    Valid(input): Valid<StoreSavedView>,
) -> laravel::Result<Redirect> {
    let (store, resource, table) = list(&panel, &user, &slug).await?;
    if input.shared && !resource.authorization().can_share_views(&user).await? {
        return Err(laravel::abort(403));
    }
    let state = whitelisted(&panel, input.query.unwrap_or_default(), input.layout, &table)?;
    let view = NewSavedView {
        name: input.name.trim().to_owned(),
        state,
        shared: input.shared,
        is_default: input.is_default,
    };
    store
        .create(&user, &scope(&panel), &view_slug(&*resource), view)
        .await?;
    notify(&panel, "saved_views.saved")?;
    Ok(Redirect::back())
}

pub(crate) async fn update<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, id))): Params<Segments<(String, String)>>,
    Valid(input): Valid<UpdateSavedView>,
) -> laravel::Result<Redirect> {
    let (store, resource, table) = list(&panel, &user, &slug).await?;
    let shared = input.shared.present().copied();
    if shared == Some(true) && !resource.authorization().can_share_views(&user).await? {
        return Err(laravel::abort(403));
    }
    let state = match input.query.present() {
        Some(query) => {
            let layout = input.layout.present().cloned().flatten();
            Some(whitelisted(&panel, query.clone().unwrap_or_default(), layout, &table)?)
        }
        None => None,
    };
    let changes = SavedViewChanges {
        name: input.name.present().map(|name| name.trim().to_owned()),
        state,
        shared,
        is_default: input.is_default.present().copied(),
    };
    store
        .update(&user, &scope(&panel), &view_slug(&*resource), &id, changes)
        .await?;
    notify(&panel, "saved_views.updated")?;
    Ok(Redirect::back())
}

pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, id))): Params<Segments<(String, String)>>,
) -> laravel::Result<Redirect> {
    let (store, resource, _) = list(&panel, &user, &slug).await?;
    store.delete(&user, &scope(&panel), &view_slug(&*resource), &id).await?;
    notify(&panel, "saved_views.deleted")?;
    Ok(Redirect::back())
}

pub(crate) fn prop<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    table: &schema::Table,
) -> Prop {
    let Some(store) = panel
        .features
        .saved_views
        .clone()
        .filter(|_| !table.without_saved_views)
    else {
        return inertia::null();
    };
    let (scope, user, resource, table) = (scope(panel), user.clone(), Arc::clone(resource), table.clone());
    inertia::lazy(async move || -> laravel::Result<SavedViews> {
        let views = store.views(&user, &scope, &view_slug(&*resource)).await?;
        Ok(SavedViews {
            views: views.into_iter().map(|view| applied_view(view, &table)).collect(),
            can_share: resource.authorization().can_share_views(&user).await?,
        })
    })
}

// The list's own visits are partial reloads, so a list whose query the user clears stays cleared.
pub(crate) async fn default_view<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    table: &schema::Table,
    request: &Request,
) -> laravel::Result<Option<Redirect>> {
    let Some(store) = panel
        .features
        .saved_views
        .as_deref()
        .filter(|_| !table.without_saved_views)
    else {
        return Ok(None);
    };
    if request.uri().query().is_some_and(|query| !query.is_empty()) || request.header(PARTIAL_COMPONENT).is_some() {
        return Ok(None);
    }
    let Some(view) = store.default_view(user, &scope(panel), &view_slug(resource)).await? else {
        return Ok(None);
    };
    let query = applied_view(view, table).state.query;
    Ok((!query.is_empty()).then(|| {
        Redirect::to(format!(
            "{}/{}?{query}",
            panel.base_path(),
            resource.identity().list_path()
        ))
    }))
}

fn scope<U: PanelUser>(panel: &AnyPanel<U>) -> String {
    let place = panel.rows_place();
    match crate::tenancy::current_key().filter(|_| panel.tenancy.is_enabled()) {
        Some(key) => format!("{}/{key}", place.key()),
        None => place.key().to_owned(),
    }
}

fn view_slug<U>(resource: &dyn Resource<U>) -> String {
    let identity = resource.identity();
    match resource.navigation().lens() {
        Some(_) => identity.list_path().into_owned(),
        None => declared_path(identity.slug()),
    }
}

// Such as `meetups/agenda-items`, so that a view of a meetup's agenda applies to every meetup's.
fn declared_path(slug: &str) -> String {
    match crate::page::parse_record_page_path(slug) {
        Some((parent, _, nested)) => format!("{parent}/{nested}"),
        None => slug.to_owned(),
    }
}

async fn list<'a, U: PanelUser>(
    panel: &'a AnyPanel<U>,
    user: &U,
    slug: &str,
) -> laravel::Result<(&'a dyn UserSavedViews<U>, Arc<dyn Resource<U>>, schema::Table)> {
    let store = panel
        .features
        .saved_views
        .as_deref()
        .ok_or_else(|| laravel::abort(404))?;
    let resource = panel.list_at(user, slug).await?;
    if !resource.authorization().can_view_any(Some(user)).await? {
        return Err(laravel::abort(403));
    }
    let table = table_schema(&*resource, Some(user)).await?;
    if table.without_saved_views {
        return Err(laravel::abort(404));
    }
    Ok((store, resource, table))
}

fn whitelisted<U: PanelUser>(
    panel: &AnyPanel<U>,
    query: String,
    layout: Option<Value>,
    table: &schema::Table,
) -> laravel::Result<TableState> {
    let layout = match layout {
        None | Some(Value::Null) => None,
        Some(layout) => Some(
            serde_json::from_value::<TableLayout>(layout)
                .map_err(|_| InvalidInput::new().with("layout", panel.trans("saved_views.invalid_layout", &[])))?,
        ),
    };
    Ok(applied_state(TableState { query, layout }, table))
}

fn applied_view(view: SavedView, table: &schema::Table) -> SavedView {
    SavedView {
        state: applied_state(view.state, table),
        ..view
    }
}

fn applied_state(state: TableState, table: &schema::Table) -> TableState {
    let query = applied(TableQuery::parse(&state.query), table);
    TableState {
        query: view_query(&state.query, &query, table),
        layout: state.layout.map(|layout| view_layout(layout, table)),
    }
}

fn notify<U: PanelUser>(panel: &AnyPanel<U>, key: &str) -> laravel::Result<()> {
    Notification::new(panel.trans(key, &[])).status(Status::Success).send()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::schema::props::SavedViewWrite;

    #[test]
    fn a_views_save_and_change_read_the_contracts_body() {
        let write = SavedViewWrite {
            name: Some("Ready".into()),
            query: Some(Some("filter[status]=ready".into())),
            layout: Some(None),
            shared: Some(true),
            is_default: Some(false),
        };
        let body = serde_json::to_value(&write).unwrap();
        let stored: StoreSavedView = serde_json::from_value(body.clone()).unwrap();
        assert_eq!(
            (stored.name.as_str(), stored.query.as_deref()),
            ("Ready", Some("filter[status]=ready"))
        );
        assert!(stored.layout.is_none() && stored.shared && !stored.is_default);
        let changed: UpdateSavedView = serde_json::from_value(body).unwrap();
        assert_eq!(changed.name.present().map(String::as_str), Some("Ready"));
        assert!(changed.layout.is_null());
        let cleared: UpdateSavedView = serde_json::from_value(json!({ "query": null })).unwrap();
        assert!(cleared.query.is_null() && cleared.name.is_missing() && cleared.shared.is_missing());
    }

    #[test]
    fn a_nested_lists_views_are_kept_by_its_declared_path_under_every_parent_record() {
        assert_eq!(declared_path("posts"), "posts");
        assert_eq!(declared_path("website/redirects"), "website/redirects");
        assert_eq!(declared_path("meetups/12/agenda-items"), "meetups/agenda-items");
        assert_eq!(declared_path("meetups/a%2Fb/agenda-items"), "meetups/agenda-items");
        assert_eq!(declared_path("website/redirects/3/checks"), "website/redirects/checks");
    }
}
