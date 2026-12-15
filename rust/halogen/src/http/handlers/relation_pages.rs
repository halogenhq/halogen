//! The pages under a record besides its View and edit pages, at `{panel}/{resource}/{key}/{page}`:
//! the record pages and the relation pages that its resource's sub-navigation lists, with a record
//! page's options, and the lists of the resources nested under it.

use std::sync::Arc;

use laravel::inertia::{self, Props};
use laravel::prelude::*;
use serde_json::{Map, Value};

use super::field_options::{FieldOptions, parent, search};
use super::relation_managers::{self, manager_page};
use super::resources::{self, page_schema};
use crate::PanelId;
use crate::form::Operation;
use crate::http::PanelUser;
use crate::http::precognition::{self, Precognition};
use crate::page::{
    ActivePage, AnyRecordPage, RecordFrame, SubPage, Submitted, record_breadcrumbs, record_page_path, relation_slug,
    sub_navigation, sub_navigation_badges,
};
use crate::panel::AnyPanel;
use crate::relation_manager::related_for;
use crate::relation_manager::{RelationManager, RelationManagerTab, prop_name, scoped_query};
use crate::render_hook::{self, HookPage};
use crate::schema::{PageComponent, Status};
use crate::tenancy::Segments;
use crate::{Notification, Panel, Resource, ResourcePage};

/// A page of the record of `resource` whose route key is `key`, `GET {panel}/{resource}/{key}/{page}`:
/// the record page or the relation page of that slug in the resource's sub-navigation, or else the
/// list of the resource of that slug nested under the record. The record is one of the user's query
/// scope that the policy lets them view, and its pages' items in the sub-navigation are those that
/// the user may open. Any other slug is a `404`.
pub(crate) async fn show<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, page))): Params<Segments<(String, String, String)>>,
    request: Request,
) -> laravel::Result<Response> {
    let resource = panel.resource_at(&user, &slug).await?;
    for sub_page in resource.navigation().sub_navigation() {
        match sub_page.kind() {
            SubPage::Page(record_page) if record_page.slug() == page => {
                let owner = resource.authorization().owner(&user, ResourcePage::View(&key)).await?;
                enter_record_page(&*resource, &owner);
                let version = resource.reads().record_version(&owner)?;
                let title = record_page.label();
                let frame = RecordFrame {
                    slug: record_page_path(resource.identity().slug(), &key, &page),
                    breadcrumbs: record_breadcrumbs(&panel, &*resource, &owner, &key, title)?,
                    sub_navigation: sub_navigation(&panel, &user, &*resource, &owner, &key, ActivePage::Slug(&page))
                        .await?,
                    sub_navigation_badges: sub_navigation_badges(&panel, &user, &resource, &key).await?,
                };
                let props = record_page.show(&panel, &user, owner, version, frame).await?;
                return Ok(inertia::render(PageComponent::PagesShow, props)
                    .without_ssr()
                    .into_response());
            }
            SubPage::Relation(manager) if relation_slug(manager.manager().relationship()) == page => {
                return relation_page(&panel, &user, &resource, &key, manager, &request).await;
            }
            _ => {}
        }
    }
    let nested = panel
        .find_nested(&*resource, &page)
        .ok_or_else(|| laravel::abort(404))?;
    let owner = resource.authorization().owner(&user, ResourcePage::View(&key)).await?;
    let items = sub_navigation(&panel, &user, &*resource, &owner, &key, ActivePage::Slug(&page)).await?;
    let mut props = Props::new().with("subNavigation", items);
    if let Some(badges) = sub_navigation_badges(&panel, &user, &resource, &key).await? {
        props.insert("subNavigationBadges", badges);
    }
    let nested = panel.nest(&*resource, &key, nested, owner)?;
    resources::list(&panel, user, nested, &request, props).await
}

/// Submits the form of the record page `page` of the record of `resource` whose route key is `key`,
/// `PATCH {panel}/{resource}/{key}/{page}`, as [`show`] finds them, on the record read again inside
/// the save's transaction, then shows its toast and goes where it leads, or back to the page. A save
/// that another save on the record came before goes back to the page with the `conflict`, as an edit
/// page's does, never as a `409`. A Precognition request validates the input and submits nothing
/// (D29).
pub(crate) async fn update<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, page))): Params<Segments<(String, String, String)>>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let resource = panel.resource_at(&user, &slug).await?;
    let record_page = find_record_page(&*resource, &page)?;
    let submitted = record_page.update(&panel, &user, &*resource, &key, input).await?;
    if Precognition::current().is_some() {
        return precognition::respond(submitted);
    }
    match submitted {
        Ok(Submitted::Saved(result)) => {
            let (notification, redirect) = (*result).into_visit(&*panel)?;
            notification
                .unwrap_or_else(|| Notification::new(panel.trans("resources.saved", &[])).status(Status::Success))
                .send()?;
            let path = record_page_path(resource.identity().slug(), &key, record_page.slug());
            Ok(Redirect::to(redirect.unwrap_or_else(|| panel.url(&format!("/{path}")))).into_response())
        }
        Ok(Submitted::Conflict(conflict)) => {
            inertia::flash("conflict", conflict)?;
            Ok(Redirect::back().into_response())
        }
        Err(error) => resources::respond(&panel, Err::<(), _>(error), String::new(), |()| Redirect::back()),
    }
}

/// The options of a select of the record page `page`'s form on the record of `resource` whose route
/// key is `key`, `GET {panel}/{resource}/{key}/{page}/fields/{field}/options`, which answers
/// `[{ "value", "label" }]` as a schema page's select does, under the page's `authorize` and
/// `authorize_submit`, on a record of the user's query scope that the policy lets them view. A
/// relationship select's options are the records of its related model's resource that its search
/// finds, `?search=ann`, for a user whom that resource allows to `view_any`, and a dependent select's
/// follow its parents' values, `?parent=3`. A field hidden from the user, or one they may not change,
/// is a `403`, and any other field, or a page without `submit`, a `404`.
///
/// The options of a select of a nested resource's form share the route's shape,
/// `GET {panel}/{parent}/{parent_key}/{resource}/fields/{field}/options`: a slug that names no record
/// page of the parent's resource is the nested resource's, bound to the parent record, whose options
/// [`field_options::index`](super::field_options::index) answers.
pub(crate) async fn options<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, page, field))): Params<Segments<(String, String, String, String)>>,
    request: Request,
) -> laravel::Result<Json<FieldOptions>> {
    let resource = panel.resource_at(&user, &slug).await?;
    let Ok(record_page) = find_record_page(&*resource, &page) else {
        let nested = panel.resource_at(&user, &record_page_path(&slug, &key, &page)).await?;
        return super::field_options::options(&panel, &user, &nested, &field, &request).await;
    };
    let owner = resource.authorization().owner(&user, ResourcePage::View(&key)).await?;
    let search = search(&request);
    let options = record_page
        .options(&panel, &user, &owner, &field, search.as_deref(), parent(&request))
        .await?;
    Ok(Json(FieldOptions::List(options)))
}

/// The record page at `page` in `resource`'s sub-navigation, or a `404`.
pub(crate) fn find_record_page<'r, U>(
    resource: &'r dyn Resource<U>,
    page: &str,
) -> laravel::Result<&'r Arc<dyn AnyRecordPage<U>>> {
    resource
        .navigation()
        .sub_navigation()
        .iter()
        .find_map(|sub_page| match sub_page.kind() {
            SubPage::Page(record_page) if record_page.slug() == page => Some(record_page),
            _ => None,
        })
        .ok_or_else(|| laravel::abort(404))
}

/// The relation page of `manager` on the record of `resource` whose route key is `key`: the manager's
/// table alone, under the record's breadcrumbs and sub-navigation. The related resource must let the
/// user list its records, and the owner must be one they may view. The manager's header's and rows'
/// actions show as the related policy allows them, which authorizes each of their runs, so a user who
/// may only view the owner still works with its related records as their own policy lets them.
async fn relation_page<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    key: &str,
    registered: &RelationManager<U>,
    request: &Request,
) -> laravel::Result<Response> {
    let manager = registered.manager();
    let name = manager.relationship();
    let owner = resource.authorization().owner(user, ResourcePage::View(key)).await?;
    related_for(panel, user, manager.related_model()).await?;
    enter_record_page(&**resource, &owner);
    let title = manager.title();
    let breadcrumbs = record_breadcrumbs(panel, &**resource, &owner, key, title.clone())?;
    let slug = relation_slug(name);
    let items = sub_navigation(panel, user, &**resource, &owner, key, ActivePage::Slug(&slug)).await?;
    let (schema, _, schema_prop) = page_schema(panel, user, resource).await?;
    let mut record = Map::new();
    record.insert(schema.record_route_key_name.clone(), Value::String(key.to_owned()));
    if let Some(attribute) = &schema.record_title_attribute {
        record.insert(
            attribute.clone(),
            Value::String(resource.identity().record_title(&owner)?),
        );
    }
    let query_string = request.uri().query().unwrap_or_default().to_owned();
    let (table_panel, table_user, table_resource, registered_manager) =
        (panel.clone(), user.clone(), Arc::clone(resource), registered.clone());
    let (table_key, table_query) = (key.to_owned(), query_string.clone());
    let table = inertia::lazy(async move || {
        let manager = registered_manager.manager();
        let owner = table_resource
            .authorization()
            .owner(&table_user, ResourcePage::View(&table_key))
            .await?;
        let related = related_for(&table_panel, &table_user, manager.related_model()).await?;
        let bound = manager.bind(owner, related)?;
        manager_page(
            &table_panel,
            &table_user,
            &*bound,
            &scoped_query(&table_query, name),
            Operation::Edit,
        )
        .await
    });
    let mut props = Props::new()
        .with("resource", schema_prop)
        .with("record", record)
        .with(
            "relation",
            RelationManagerTab {
                name: name.to_owned(),
                label: title.clone(),
                icon: manager.icon(),
                managers: Vec::new(),
            },
        )
        .with("title", title)
        .with("breadcrumbs", breadcrumbs)
        .with("subNavigation", items)
        .with(prop_name(name), table);
    if let Some(badges) = sub_navigation_badges(panel, user, resource, key).await? {
        props = props.with("subNavigationBadges", badges);
    }
    if let Some(modal) = relation_managers::modal_prop(panel, user, resource, key, &query_string) {
        props = props.with("actionModal", modal);
    }
    Ok(inertia::render(PageComponent::ResourcesRelated, props)
        .without_ssr()
        .into_response())
}

/// Names the page of `record`, a record of `resource` that the policy let the user view, as the page
/// whose render hooks' props the request computes.
fn enter_record_page<U>(resource: &dyn Resource<U>, record: &crate::ErasedRecord<'_>) {
    let slug = resource.identity().slug();
    render_hook::enter(match resource.identity().record_key(record) {
        Ok(key) => HookPage::record(slug, key),
        Err(_) => HookPage::resource(slug),
    });
}
