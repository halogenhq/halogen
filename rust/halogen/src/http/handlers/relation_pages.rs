use std::sync::Arc;

use laravel::http::HeaderMap;
use laravel::inertia::{self, Props};
use laravel::prelude::*;
use serde_json::{Map, Value};

use super::relation_managers::{OwnerHeader, manager_page};
use super::resources::{self, list_answer, schema_prop};
use crate::form::options::{FieldOptions, OptionsQuery};
use crate::http::partial;
use crate::http::precognition::{self, Precognition};
use crate::icon_nodes;
use crate::page::{
    ActivePage, AnyRecordPage, RecordFrame, SubPage, Submitted, record_breadcrumbs, record_page_path, relation_slug,
    sub_navigation, sub_navigation_badges,
};
use crate::panel::AnyPanel;
use crate::relation_manager::related_for;
use crate::relation_manager::{RelationManager, RelationManagerTab, prop_name, scoped_query};
use crate::render_hook;
use crate::resource::decisions::reading_erased;
use crate::resource::{Write, WriteKind, outside_trash};
use crate::schema::{IconNodes, PageComponent, Status, SubNavigationItem};
use crate::tenancy::Segments;
use crate::version::{ExpectedVersion, etag};
use crate::widgets::{Location, WidgetPage, placed_props};
use crate::{ErasedRecord, Notification, Panel, RecordAbility, Resource, ResourcePage};
use crate::{PanelId, PanelUser};

pub(crate) async fn show<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, page))): Params<Segments<(String, String, String)>>,
    request: Request,
) -> laravel::Result<Response> {
    if let Some(lens) = panel.lens(&slug, &key, &page) {
        return resources::list(panel.shared(), user, lens, &request, Props::new(), IconNodes::new()).await;
    }
    let resource = panel.resource_at(&user, &slug).await?;
    for sub_page in resource.navigation().sub_navigation() {
        match sub_page.kind() {
            SubPage::Page(record_page) if record_page.slug() == page => {
                let (owner, sub_navigation) = owner(&panel, &user, &*resource, &key, &page).await?;
                let owner = outside_trash(&*resource, owner)?;
                enter_record_page(PageComponent::PagesShow, &*resource, &owner);
                let version = resource.reads().record_version(&owner).await?;
                let version = version.map(|version| etag(&key, &version));
                let title = record_page.label();
                let frame = RecordFrame {
                    slug: record_page_path(resource.identity().slug(), &key, &page),
                    key: key.clone(),
                    breadcrumbs: record_breadcrumbs(&panel, &*resource, &owner, &key, title)?,
                    sub_navigation,
                    sub_navigation_badges: sub_navigation_badges(panel.shared(), &user, &resource, &key).await?,
                };
                let mut props = record_page
                    .show(&panel, &user, &*resource, owner, version, frame)
                    .await?;
                let widgets = (record_page.header_widgets(), record_page.footer_widgets());
                let location = Location::Record(WidgetPage::View, key.clone());
                props.extend(placed_props(panel.shared(), &user, &resource, widgets, location, &request).await?);
                return Ok(inertia::render(PageComponent::PagesShow, props).into_response());
            }
            SubPage::Relation(manager) if relation_slug(manager.manager().relationship()) == page => {
                return relation_page(panel.shared(), &user, &resource, &key, manager, &request).await;
            }
            _ => {}
        }
    }
    let nested = panel
        .find_nested(&*resource, &page)
        .ok_or_else(|| laravel::abort(404))?;
    let (owner, items) = owner(&panel, &user, &*resource, &key, &page).await?;
    let nodes = icon_nodes::of(&items);
    let mut props = Props::new().with("subNavigation", items);
    if let Some(badges) = sub_navigation_badges(panel.shared(), &user, &resource, &key).await? {
        props.insert("subNavigationBadges", badges);
    }
    let nested = panel.nest(&*resource, &key, nested, owner)?;
    resources::list(panel.shared(), user, nested, &request, props, nodes).await
}

// A save that another came before goes back with the `conflict`, never as a `409`.
pub(crate) async fn update<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, page))): Params<Segments<(String, String, String)>>,
    headers: HeaderMap,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let resource = panel.resource_at(&user, &slug).await?;
    let record_page = find_record_page(&*resource, &page)?;
    let version = ExpectedVersion::of_request(&headers, &key);
    let write = Write::new(WriteKind::Form, input, version).asking(Precognition::current());
    let checks = write.check.is_some();
    let submitted = record_page.update(&panel, &user, &*resource, &key, write).await?;
    if checks {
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
            inertia::flash("conflict", conflict.flashed(&key))?;
            Ok(Redirect::back().into_response())
        }
        Err(error) => resources::respond(&panel, Err::<(), _>(error), String::new(), |()| Redirect::back()),
    }
}

pub(crate) async fn options<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, page, field))): Params<Segments<(String, String, String, String)>>,
    request: Request,
) -> laravel::Result<Json<FieldOptions>> {
    let resource = panel.resource_at(&user, &slug).await?;
    let Ok(record_page) = find_record_page(&*resource, &page) else {
        let nested = panel.resource_at(&user, &record_page_path(&slug, &key, &page)).await?;
        return super::field_options::options(&panel, &user, &*nested, &field, &request).await;
    };
    let owner = resource.authorization().owner(&user, ResourcePage::View(&key)).await?;
    let owner = outside_trash(&*resource, owner)?;
    let query = OptionsQuery::of(&request);
    Ok(Json(record_page.options(&panel, &user, &owner, &field, query).await?))
}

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

// The related policy authorizes each run, so a user who may only view the owner still works with its related records.
async fn relation_page<U: PanelUser>(
    panel: &Arc<AnyPanel<U>>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    key: &str,
    registered: &RelationManager<U>,
    request: &Request,
) -> laravel::Result<Response> {
    let manager = registered.manager();
    let name = manager.relationship();
    let slug = relation_slug(name);
    let (owner, items) = owner(panel, user, &**resource, key, &slug).await?;
    let related = related_for(panel, user, manager.related_model()).await?;
    if manager.has_visibility() && !manager.bind(&owner, related)?.is_visible(user) {
        return Err(laravel::abort(404));
    }
    let component = PageComponent::ResourcesRelated;
    enter_record_page(component, &**resource, &owner);
    let title = manager.title();
    let breadcrumbs = record_breadcrumbs(panel, &**resource, &owner, key, title.clone())?;
    let schema_prop = if partial::takes(request, component, "resource") {
        schema_prop(resource, list_answer(panel, user, &**resource).await?)?
    } else {
        inertia::null()
    };
    let identity = resource.identity();
    let mut record = Map::new();
    record.insert(identity.record_route_key_name().into(), Value::String(key.to_owned()));
    if let Some(attribute) = identity.record_title_attribute() {
        record.insert(attribute.into(), Value::String(identity.record_title(&owner)?));
    }
    let query_string = request.uri().query().unwrap_or_default().to_owned();
    let (table_panel, table_user, registered_manager) = (Arc::clone(panel), user.clone(), registered.clone());
    let owner_resource = Arc::clone(resource);
    let table = inertia::lazy(async move || {
        let manager = registered_manager.manager();
        let related = related_for(&table_panel, &table_user, manager.related_model()).await?;
        let bound = manager.bind(&owner, related)?;
        let header = OwnerHeader {
            resource: &*owner_resource,
            record: &owner,
            manager,
        };
        manager_page(
            &table_panel,
            &table_user,
            header,
            &*bound,
            &scoped_query(&query_string, name),
            false,
        )
        .await
    });
    let relation = RelationManagerTab {
        name: name.to_owned(),
        label: title.clone(),
        icon: manager.icon(),
        managers: Vec::new(),
    };
    let mut props = Props::new()
        .with("resource", schema_prop)
        .with("record", record)
        .with("iconNodes", icon_nodes::of(&(&relation, &items)))
        .with("relation", relation)
        .with("title", title)
        .with("breadcrumbs", breadcrumbs)
        .with("subNavigation", items)
        .with(prop_name(name), table);
    if let Some(badges) = sub_navigation_badges(panel, user, resource, key).await? {
        props = props.with("subNavigationBadges", badges);
    }
    Ok(inertia::render(component, props).into_response())
}

// The record of one of its own pages, which its policy's `view` lets `user` open, and the page's sub-navigation,
// which takes the same answer.
async fn owner<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    key: &str,
    page: &str,
) -> laravel::Result<(ErasedRecord<'static>, Vec<SubNavigationItem>)> {
    let authorization = resource.authorization();
    let owner = authorization.record(user, key).await?;
    let items = reading_erased(user, &owner, async {
        let view = authorization.access(user, &owner, RecordAbility::View).await?;
        view.authorize()?;
        sub_navigation(panel, user, resource, &owner, key, ActivePage::Slug(page)).await
    })
    .await?;
    Ok((owner, items))
}

fn enter_record_page<U>(component: PageComponent, resource: &dyn Resource<U>, record: &ErasedRecord<'_>) {
    render_hook::enter_resource(component, resource, resource.identity().record_key(record).ok());
}
