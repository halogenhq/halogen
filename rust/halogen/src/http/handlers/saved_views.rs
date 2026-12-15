//! The logged-in user's saved views of a resource's list, which its Views menu saves, renames,
//! updates, shares and deletes. Each view's state goes through the table's whitelist as it is saved
//! and each time it is applied, so a view that names a column, a filter or a sort that the table no
//! longer has applies without it. Each change is filtered by the user's key, so another user's view,
//! shared or not, is a `404`. A panel with tenants keeps each tenant's views apart, since a view
//! names the tenant's own records, such as a category of its own. A nested resource's views are its
//! list's under every parent record, kept by its declared path (see [`view_slug`]).

use std::sync::Arc;

use laravel::inertia::{self, Prop};
use laravel::prelude::*;
use laravel::validation::{InvalidInput, Sometimes};
use serde_json::Value;

use crate::PanelId;
use crate::http::PanelUser;
use crate::panel::AnyPanel;
use crate::resource::TableQuery;
use crate::resource::pages::applied;
use crate::saved_views::store::UserSavedViews;
use crate::saved_views::{NewSavedView, SavedViewChanges};
use crate::schema::props::{SavedView, SavedViews, TableLayout, TableState};
use crate::schema::{self, Status};
use crate::table::saved_view::{view_layout, view_query};
use crate::tenancy::Segments;
use crate::{Notification, Panel, Resource};

/// The header of a partial reload, which Inertia sends with the page's component, as a list's
/// own visits do when they change its query.
const PARTIAL_COMPONENT: &str = "x-inertia-partial-component";

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StoreSavedView {
    /// The view's name.
    #[validate(required, max_length(255))]
    name: String,
    /// The list's query string, without its `?`, which is shorter than any browser's longest URL.
    #[validate(max_length(8000))]
    query: Option<String>,
    /// The layout of the list's columns, or none to leave the viewer's as it is.
    layout: Option<Value>,
    /// Whether the team sees the view.
    #[serde(default)]
    shared: bool,
    /// Whether a visit to the list without a query applies the view.
    #[serde(default)]
    is_default: bool,
}

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateSavedView {
    /// The view's new name.
    #[validate(required, max_length(255))]
    name: Sometimes<String>,
    /// The list's query string that the view keeps from now on, with the `layout` beside it.
    #[validate(max_length(8000))]
    query: Sometimes<Option<String>>,
    layout: Sometimes<Option<Value>>,
    /// Whether the team sees the view.
    shared: Sometimes<bool>,
    /// Whether a visit to the list without a query applies the view.
    is_default: Sometimes<bool>,
}

/// Saves the list's state as one of the user's views: `POST {panel}/{resource}/saved-views` with
/// `{ name, query, layout, shared, isDefault }`. Sharing it takes the policy's `share_views`.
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
    store.create(&user, &scope(&panel), &view_slug(&slug), view).await?;
    notify(&panel, "saved_views.saved")?;
    Ok(Redirect::back())
}

/// Renames one of the user's views, saves the list's state into it, shares it or stops, or marks it
/// as their default or not: `PATCH {panel}/{resource}/saved-views/{id}` with what changes of
/// `{ name, query, layout, shared, isDefault }`.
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
        .update(&user, &scope(&panel), &view_slug(&slug), &id, changes)
        .await?;
    notify(&panel, "saved_views.updated")?;
    Ok(Redirect::back())
}

/// Deletes one of the user's views: `DELETE {panel}/{resource}/saved-views/{id}`.
pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, id))): Params<Segments<(String, String)>>,
) -> laravel::Result<Redirect> {
    let (store, _, _) = list(&panel, &user, &slug).await?;
    store.delete(&user, &scope(&panel), &view_slug(&slug), &id).await?;
    notify(&panel, "saved_views.deleted")?;
    Ok(Redirect::back())
}

/// The list's `savedViews` prop: the views that the user may apply, each through the table's
/// whitelist, and whether they may share theirs. Null for a panel without saved views and a table
/// without them.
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
        let views = store
            .views(&user, &scope, &view_slug(resource.identity().slug()))
            .await?;
        Ok(SavedViews {
            views: views.into_iter().map(|view| applied_view(view, &table)).collect(),
            can_share: resource.authorization().can_share_views(&user).await?,
        })
    })
}

/// Where a visit to the list goes instead, to apply the user's default view: a full visit without a
/// query, as from the sidebar or a bookmark, while the user has a default view of the list whose
/// query is left once the table's whitelist has read it. The list's own visits are partial reloads,
/// so a list whose query the user clears stays cleared. The list stays under the request's tenant.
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
    let Some(view) = store
        .default_view(user, &scope(panel), &view_slug(resource.identity().slug()))
        .await?
    else {
        return Ok(None);
    };
    let query = applied_view(view, table).state.query;
    Ok((!query.is_empty())
        .then(|| Redirect::to(format!("{}/{}?{query}", panel.base_path(), resource.identity().slug()))))
}

/// The lists whose views the store keeps together: the panel's, by its path, and in a panel with
/// tenants the request's tenant's, by the tenant's key after the path, as `/admin/1`, which stays
/// when the tenant's slug changes.
fn scope<U: PanelUser>(panel: &AnyPanel<U>) -> String {
    match crate::tenancy::current_key().filter(|_| panel.tenancy.is_enabled()) {
        Some(key) => format!("{}/{key}", panel.path),
        None => panel.path.to_string(),
    }
}

/// The slug that the store keeps the views of the list of the resource at `slug` by, its whole slug:
/// a nested resource's declared path, as `meetups/agenda-items` for `meetups/12/agenda-items`, so
/// that a view of a meetup's agenda applies to every meetup's.
fn view_slug(slug: &str) -> String {
    match crate::page::parse_record_page_path(slug) {
        Some((parent, _, nested)) => format!("{parent}/{nested}"),
        None => slug.to_owned(),
    }
}

/// The panel's store and the resource's list as the user may see it, after the policy's
/// `view_any`. A `404` for a panel without saved views, a resource it doesn't have and a table
/// without saved views.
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
    let resource = panel.resource_at(user, slug).await?;
    if !resource.authorization().can_view_any(Some(user)).await? {
        return Err(laravel::abort(403));
    }
    let table = resource.schema().index_schema(Some(user), &[]).await?.table;
    if table.without_saved_views {
        return Err(laravel::abort(404));
    }
    Ok((store, resource, table))
}

/// The state that `query` and `layout` give, through `table`'s whitelist. A layout that isn't a
/// table's is invalid input.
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

/// `view` with its state through `table`'s whitelist.
fn applied_view(view: SavedView, table: &schema::Table) -> SavedView {
    SavedView {
        state: applied_state(view.state, table),
        ..view
    }
}

/// `state` as `table` takes it today: its query as the list reads it, without the page, and its
/// layout without the columns that the table no longer has.
fn applied_state(state: TableState, table: &schema::Table) -> TableState {
    let query = applied(TableQuery::parse(&state.query), table);
    TableState {
        query: view_query(&state.query, &query, table),
        layout: state.layout.map(|layout| view_layout(layout, table)),
    }
}

/// Shows the toast of the message `key`.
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
        assert_eq!(view_slug("posts"), "posts");
        assert_eq!(view_slug("website/redirects"), "website/redirects");
        assert_eq!(view_slug("meetups/12/agenda-items"), "meetups/agenda-items");
        assert_eq!(view_slug("meetups/a%2Fb/agenda-items"), "meetups/agenda-items");
        assert_eq!(view_slug("website/redirects/3/checks"), "website/redirects/checks");
    }
}
