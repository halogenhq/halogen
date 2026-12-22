use std::collections::BTreeMap;
use std::iter;
use std::sync::Arc;

use laravel::inertia::{self, Page, Prop, Props, props};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::{Map, Value};

use super::record_navigation::{keeping_list, record_navigation_prop};
use super::relation_managers::manager_props;
use super::{form_action_runs, saved_views};
use crate::cluster::{self, ClusterInfo, member_props};
use crate::entries::InfolistAccess;
use crate::errors::debug_detail;
use crate::form::options::{icon_labels, item_option_labels};
use crate::form::{
    FieldAccess, download_urls, file_urls, hydrate_extra_inputs, item_search_result_labels, search_result_labels,
};
use crate::http::middleware::{deny_guest, note_denial};
use crate::http::precognition::{self, Precognition};
use crate::http::{memo, partial};
use crate::icon_nodes;
use crate::macro_support::boxed;
use crate::page::{ActivePage, record_page_path, sub_navigation, sub_navigation_badges};
use crate::panel::AnyPanel;
use crate::render_hook::{self, HookPage};
use crate::resource::pages::{applied, offer_related, saved_toast, saved_url, summarizes, table_schema};
use crate::resource::{
    IndexRecords, Narrowing, PageAnswer, PageForm, PageHeader, PageReader, RecordLessPage, RecordOptions, SavedRecord,
    Seen, TableQuery, Update, Write, WriteKind, key_segment, lens_items,
};
use crate::resource_url::bracketed;
use crate::schema::{self, IconNodes, Operation, PageComponent, Status};
use crate::table::LazyStates;
use crate::tenancy::Segments;
use crate::widgets::{Location, WidgetPage, resource_props};
use crate::{Notification, Panel, PanelId, PanelUser, RedirectPage, Resource, ResourcePage};

// Each prop that reads more than the schema is a closure, so that a partial reload, such as the bell's, lists no
// records.
pub(crate) async fn index<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Params(Segments(slug)): Params<Segments<String>>,
    request: Request,
) -> laravel::Result<Response> {
    let resource = Arc::clone(panel.find(&slug)?);
    match request.user::<U>().await? {
        Some(user) => list(panel.shared(), user, resource, &request, Props::new(), IconNodes::new()).await,
        None if panel.auth.guest_access => guest_list(&panel, resource, &request).await,
        None => Err(laravel::abort(401)),
    }
}

pub(super) async fn list<U: PanelUser>(
    panel: &Arc<AnyPanel<U>>,
    user: U,
    resource: Arc<dyn Resource<U>>,
    request: &Request,
    sub_navigation: Props,
    sub_navigation_icon_nodes: IconNodes,
) -> laravel::Result<Response> {
    let page = PageComponent::ResourcesIndex;
    // Each poll and each notification of an open list reloads the bell alone, which needs no table.
    if partial::takes_shared_alone(request, page) {
        authorize_list(&resource, &user, &TableQuery::default(), None).await?;
        render_hook::enter(HookPage::resource(resource.identity().slug()));
        return Ok(inertia::render(page, Props::new()).into_response());
    }
    let table = table_schema(&*resource, Some(&user)).await?;
    if let Some(default_view) = saved_views::default_view(panel, &user, &*resource, &table, request).await? {
        return Ok(default_view.into_response());
    }
    let schema_prop = if partial::takes(request, page, "resource") {
        schema_prop(&resource, list_answer(panel, &user, &*resource).await?)?
    } else {
        inertia::null()
    };
    let query_string = request.uri().query().unwrap_or_default();
    let query = applied(TableQuery::parse(query_string), &table).apply_defaults(&table, query_string);
    let row =
        row_key(query_string).filter(|_| table.infinite_scroll && request.header("x-inertia-partial-data").is_some());
    let query = match &row {
        Some(_) => row_query(query),
        None => query,
    };
    let row = row.as_deref();
    authorize_list(&resource, &user, &query, row).await?;
    render_hook::enter(HookPage::resource(resource.identity().slug()));
    let counted: Vec<String> = table
        .tabs
        .iter()
        .filter(|tab| tab.badge_count)
        .map(|tab| tab.name.clone())
        .collect();
    let has_tab_counts = !counted.is_empty();
    let tab_counts = if counted.is_empty() {
        inertia::null()
    } else {
        let (resource, user) = (Arc::clone(&resource), user.clone());
        inertia::defer(async move || resource.reads().tab_counts(Some(&user), counted).await)
    };
    let (sub_navigation, sub_navigation_icon_nodes) = match list_navigation(panel, &*resource) {
        Some(items) => {
            let nodes = icon_nodes::of(&items);
            (Props::new().with("subNavigation", items), nodes)
        }
        None => (sub_navigation, sub_navigation_icon_nodes),
    };
    let widgets = resource_props(
        panel,
        &user,
        &resource,
        Location::Index(Box::new(query.clone())),
        query_string,
    )
    .await?;
    let filters = filters_prop(panel, &user, &resource, &table);
    let (header_actions, action_states) = header_props(&resource, &user, RecordLessPage::Index);
    let action_badges = action_badges(&resource, &user, RecordLessPage::Index, request).await?;
    let icon_nodes = icon_nodes_prop(
        panel,
        &user,
        &resource,
        RecordLessPage::Index,
        sub_navigation.is_empty(),
        sub_navigation_icon_nodes,
    );
    let saved_views = saved_views::prop(panel, &user, &resource, &table);
    let simple = resource.identity().is_simple();
    let record_modal = if simple {
        record_modal_prop(panel, &user, &resource, query_string)
    } else {
        inertia::null()
    };
    let heading = heading_prop(&user, &resource, ResourcePage::Index);
    let cluster_navigation = cluster_navigation_props(panel, &user, &resource, sub_navigation.is_empty()).await?;
    let read_only = table.read_only;
    let infinite = table.infinite_scroll;
    let route_key = resource.identity().record_route_key_name();
    let page = (&resource, Some(&user), &query, row);
    // In a panel that broadcasts, each write of a record, and each event of the host's that the table follows,
    // reloads the rows of a list that pages. A list that scrolls infinitely merges its rows, which a live prop
    // can't, so its counts alone are live, and the page reloads its rows from the first page on the event they
    // bring.
    let listeners = if crate::broadcast::is_connected(panel) {
        crate::broadcast::resource_listeners(
            &panel.channel_path(),
            crate::tenancy::current_segment().as_deref(),
            &*resource,
        )?
    } else {
        Vec::new()
    };
    // The browser sums up a client-side table's records, which it searches.
    let summarized = summarizes(&table) && !table.client_side;
    let after_page = loaded_after_page(table.lazy_loaded);
    // A list that scrolls infinitely appends each page's records, and what goes with them, to the
    // pages it shows.
    let row_prop = |pick| {
        after_page(if infinite {
            records_prop(page, pick).merge()
        } else {
            live(records_prop(page, pick), &listeners)
        })
    };
    let props = props! {
            resource => schema_prop,
            filters => filters,
            records => after_page(if infinite {
                scrolled(records(&resource, Some(&user), &query, row), route_key)
            } else {
                live(records_prop(page, |page| page.records.clone()), &listeners)
            }),
            can => row_prop(|page| json(&page.can)),
            recordUrls => row_prop(|page| json(&page.record_urls)),
            recordActions => if read_only {
                inertia::null()
            } else {
                row_prop(|page| json(&page.record_actions))
            },
            bulkActions => if read_only {
                inertia::null()
            } else {
                row_prop(|page| json(&page.bulk_actions))
            },
            recordVersions => if read_only {
                inertia::null()
            } else {
                row_prop(|page| json(&page.record_versions))
            },
            recordIconNodes => row_prop(|page| json(&page.record_icon_nodes)),
            groups => row_prop(|page| json(&page.groups)),
            boardColumns => row_prop(|page| json(&page.board_columns)),
            pageSummaries => if summarized {
                after_page(live(records_prop(page, |page| json(&page.page_summaries)), &listeners))
            } else {
                inertia::null()
            },
            allSummaries => if summarized {
                live(all_summaries_prop(Some(&user), &resource, &query), &listeners)
            } else {
                inertia::null()
            },
            lazyStates => lazy_states_prop(Some(&user), &resource, &query, lazy_keys(query_string)),
            query => after_page(inertia::lazy({
                let (query, page) = (query.clone(), records(&resource, Some(&user), &query, row));
                async move || page.await.map(|page| with_current_page(query, &page))
            })),
            filterIndicators => after_page(records_prop(page, |page| page.filter_indicators.clone())),
            searchCapped => after_page(live(records_prop(page, |page| page.search_capped), &listeners)),
            tabCounts => if has_tab_counts {
                live(tab_counts, &listeners)
            } else {
                tab_counts
            },
            canCreate => inertia::lazy(async move || resource.authorization().can_create(&user).await),
            headerActions => header_actions,
            actionStates => action_states,
            iconNodes => icon_nodes,
            savedViews => saved_views,
            simple => simple,
            recordModal => record_modal,
            heading => heading,
    };
    let mut props = props.into_iter().chain(widgets).collect::<Props>();
    props.extend(action_badges.map(|(name, badges)| (name, live(badges, &listeners))));
    props.extend(cluster_navigation.unwrap_or(sub_navigation));
    Ok(inertia::render(PageComponent::ResourcesIndex, props).into_response())
}

// The list and its lenses, which a cluster's sub-navigation has among its own items.
fn list_navigation<U: PanelUser>(
    panel: &AnyPanel<U>,
    resource: &dyn Resource<U>,
) -> Option<Vec<schema::SubNavigationItem>> {
    let (identity, navigation) = (resource.identity(), resource.navigation());
    if navigation.lenses().is_empty() || identity.cluster().is_some() {
        return None;
    }
    let list = schema::SubNavigationItem {
        label: navigation.navigation_label(),
        icon: navigation.navigation_icon(),
        url: panel.link(&format!("/{}", identity.slug())),
        is_active: navigation.lens().is_none(),
    };
    let active = identity.list_path();
    Some(
        iter::once(list)
            .chain(lens_items(panel, resource, Some(&active)))
            .collect(),
    )
}

// Listing the records fails with the policy's denial and its message.
async fn authorize_list<U: PanelUser>(
    resource: &Arc<dyn Resource<U>>,
    user: &U,
    query: &TableQuery,
    row: Option<&str>,
) -> laravel::Result<()> {
    if !resource.authorization().can_view_any(Some(user)).await? {
        records(resource, Some(user), query, row).await?;
    }
    Ok(())
}

async fn guest_list<U: PanelUser>(
    panel: &AnyPanel<U>,
    resource: Arc<dyn Resource<U>>,
    request: &Request,
) -> laravel::Result<Response> {
    if !resource.authorization().can_view_any(None).await? {
        return deny_guest(panel, request, laravel::abort(403));
    }
    let answer = PageAnswer::of(&*resource, None, None, None)
        .await?
        .in_panel(panel, &*resource);
    let table = answer.table(&*resource);
    let schema_prop = schema_prop(&resource, answer)?;
    let query_string = request.uri().query().unwrap_or_default();
    let query = applied(TableQuery::parse(query_string), &table).apply_defaults(&table, query_string);
    let counted: Vec<String> = table
        .tabs
        .iter()
        .filter(|tab| tab.badge_count)
        .map(|tab| tab.name.clone())
        .collect();
    let tab_counts = if counted.is_empty() {
        inertia::null()
    } else {
        let resource = Arc::clone(&resource);
        inertia::defer(async move || resource.reads().tab_counts(None, counted).await)
    };
    let page = (&resource, None, &query, None);
    // A guest's list is the same table as a member's, and loads its records after its page as theirs does.
    let summarized = summarizes(&table) && !table.client_side;
    let after_page = loaded_after_page(table.lazy_loaded);
    let props = props! {
        resource => schema_prop,
        filters => inertia::null(),
        records => after_page(if table.infinite_scroll {
            scrolled(records(&resource, None, &query, None), resource.identity().record_route_key_name())
        } else {
            records_prop(page, |page| page.records.clone())
        }),
        can => after_page(records_prop(page, |page| json(&page.can))),
        recordUrls => after_page(records_prop(page, |page| json(&page.record_urls))),
        recordActions => inertia::null(),
        bulkActions => inertia::null(),
        recordVersions => inertia::null(),
        recordIconNodes => after_page(records_prop(page, |page| json(&page.record_icon_nodes))),
        groups => after_page(records_prop(page, |page| json(&page.groups))),
        boardColumns => after_page(records_prop(page, |page| json(&page.board_columns))),
        pageSummaries => if summarized {
            after_page(records_prop(page, |page| json(&page.page_summaries)))
        } else {
            inertia::null()
        },
        allSummaries => if summarized {
            all_summaries_prop(None, &resource, &query)
        } else {
            inertia::null()
        },
        lazyStates => lazy_states_prop(None, &resource, &query, lazy_keys(query_string)),
        query => after_page(inertia::lazy({
            let (query, page) = (query.clone(), records(&resource, None, &query, None));
            async move || page.await.map(|page| with_current_page(query, &page))
        })),
        filterIndicators => after_page(records_prop(page, |page| page.filter_indicators.clone())),
        searchCapped => after_page(records_prop(page, |page| page.search_capped)),
        tabCounts => tab_counts,
        canCreate => false,
        headerActions => Vec::<schema::ActionItem>::new(),
        actionStates => BTreeMap::<String, schema::RecordActionState>::new(),
        savedViews => inertia::null(),
        headerWidgets => Vec::<schema::Widget>::new(),
        footerWidgets => Vec::<schema::Widget>::new(),
        simple => resource.identity().is_simple(),
    };
    Ok(inertia::render(PageComponent::ResourcesIndex, props).into_response())
}

fn with_current_page(mut query: TableQuery, page: &IndexRecords) -> TableQuery {
    if query.page.is_some() {
        query.page = page.records.get("current_page").and_then(Value::as_u64).or(query.page);
    }
    query
}

// Read once a request, however many of the list's props ask for it.
fn records<U: PanelUser>(
    resource: &Arc<dyn Resource<U>>,
    user: Option<&U>,
    query: &TableQuery,
    row: Option<&str>,
) -> impl Future<Output = laravel::Result<Arc<IndexRecords>>> + Send + 'static {
    let read = (query.clone(), row.map(str::to_owned));
    memo::once(
        (resource.identity().list_path().into_owned(), read.clone()),
        (Arc::clone(resource), user.cloned(), read),
        |(resource, user, (query, row))| async move {
            let narrowing = match row {
                Some(key) => Narrowing::of_rows(vec![key], LazyStates::Deferred),
                None => Narrowing::of_list(LazyStates::Deferred),
            };
            resource
                .reads()
                .index(user.as_ref(), query, narrowing)
                .await
                .map(Arc::new)
        },
    )
}

pub(crate) const ROW: &str = "row";

fn row_key(query: &str) -> Option<String> {
    form_urlencoded::parse(query.as_bytes())
        .filter(|(name, _)| name == ROW)
        .last()
        .map(|(_, key)| key.into_owned())
        .filter(|key| !key.is_empty())
}

// From the first of its records, which the query's cursor would skip, with the trash filter alone, so that a record
// that a write moved out of the list's query comes back with its fresh values.
fn row_query(query: TableQuery) -> TableQuery {
    TableQuery {
        cursor: None,
        page: None,
        total: None,
        ..query
    }
}

fn scrolled(page: impl Future<Output = laravel::Result<Arc<IndexRecords>>> + Send + 'static, route_key: &str) -> Prop {
    inertia::scroll_with(async move || page.await.map(ScrollPage)).match_on(format!("data.{route_key}"))
}

struct ScrollPage(Arc<IndexRecords>);

impl Serialize for ScrollPage {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.records.serialize(serializer)
    }
}

impl inertia::ProvidesScrollMetadata for ScrollPage {
    fn scroll_metadata(&self) -> inertia::ScrollMetadata {
        self.0.scroll.clone().unwrap_or_else(|| inertia::ScrollMetadata {
            page_name: "cursor".to_owned(),
            previous_page: None,
            next_page: None,
            current_page: None,
        })
    }
}

fn json(value: &impl Serialize) -> Value {
    serde_json::to_value(value).unwrap_or_default()
}

fn loaded_after_page(lazy: bool) -> impl Fn(Prop) -> Prop + Copy {
    move |prop| if lazy { prop.deferred() } else { prop }
}

fn live(prop: Prop, listeners: &[inertia::LiveListener]) -> Prop {
    if listeners.is_empty() {
        prop
    } else {
        crate::broadcast::live(prop, listeners)
    }
}

fn records_prop<U: PanelUser, T: Serialize + Send + 'static>(
    (resource, user, query, row): (&Arc<dyn Resource<U>>, Option<&U>, &TableQuery, Option<&str>),
    pick: fn(&IndexRecords) -> T,
) -> Prop {
    let page = records(resource, user, query, row);
    inertia::lazy(async move || page.await.map(|page| pick(&page)))
}

// A request of its own, so that neither the rows nor the tabs' counts wait for an aggregate of every matching record.
fn all_summaries_prop<U: PanelUser>(user: Option<&U>, resource: &Arc<dyn Resource<U>>, query: &TableQuery) -> Prop {
    let (user, resource, query) = (user.cloned(), Arc::clone(resource), query.clone());
    inertia::defer(async move || resource.reads().summaries(user.as_ref(), query, Vec::new()).await).group("summaries")
}

// A list that scrolls infinitely appends rows past the page that its URL names.
const LAZY: &str = "lazy";

fn lazy_keys(query: &str) -> Option<Vec<String>> {
    let keys: Vec<String> = form_urlencoded::parse(query.as_bytes())
        .filter(|(name, _)| {
            name.strip_prefix(LAZY)
                .and_then(|rest| rest.strip_prefix('['))
                .is_some_and(|rest| rest.ends_with(']'))
        })
        .map(|(_, key)| key.into_owned())
        .filter(|key| !key.is_empty())
        .take(crate::table::MAX_SELECTABLE_RECORDS as usize)
        .collect();
    (!keys.is_empty()).then_some(keys)
}

fn lazy_states_prop<U: PanelUser>(
    user: Option<&U>,
    resource: &Arc<dyn Resource<U>>,
    query: &TableQuery,
    keys: Option<Vec<String>>,
) -> Prop {
    let (user, resource) = (user.cloned(), Arc::clone(resource));
    let (query, narrowing) = match keys {
        Some(keys) => (row_query(query.clone()), Narrowing::of_rows(keys, LazyStates::Loaded)),
        None => (query.clone(), Narrowing::of_list(LazyStates::Loaded)),
    };
    inertia::optional(async move || {
        resource
            .reads()
            .index(user.as_ref(), query, narrowing)
            .await
            .map(|page| page.lazy_states)
    })
    .merge()
}

pub(crate) async fn expansion<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Params(Segments((slug, key))): Params<Segments<(String, String)>>,
    request: Request,
) -> laravel::Result<Response> {
    let user = request.user::<U>().await?;
    let resource = match &user {
        Some(user) => panel.list_at(user, &slug).await?,
        None if panel.auth.guest_access => Arc::clone(panel.find(&slug)?),
        None => return Err(laravel::abort(401)),
    };
    let states = resource
        .reads()
        .expansion(user.as_ref(), &key)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    Ok(super::uncached(states))
}

// Read once a request, however many of the page's props ask for it.
fn header<U: PanelUser>(
    resource: &Arc<dyn Resource<U>>,
    user: &U,
    page: RecordLessPage,
) -> impl Future<Output = laravel::Result<Arc<PageHeader>>> + Send + 'static {
    memo::once(
        (resource.identity().slug().to_owned(), page),
        (Arc::clone(resource), user.clone()),
        move |(resource, user)| async move { resource.schema().page_header_for(&user, page).await.map(Arc::new) },
    )
}

fn header_props<U: PanelUser>(resource: &Arc<dyn Resource<U>>, user: &U, page: RecordLessPage) -> (Prop, Prop) {
    let (actions, states) = (header(resource, user, page), header(resource, user, page));
    (
        inertia::lazy(async move || actions.await.map(|header| header.actions.clone())),
        inertia::lazy(async move || states.await.map(|header| header.states.clone())),
    )
}

// The page has the prop only when an action that the user sees reads a badge, which takes the header's states. Those are
// read for a response that has the prop, and not for each poll of a list whose actions read none.
async fn action_badges<U: PanelUser>(
    resource: &Arc<dyn Resource<U>>,
    user: &U,
    page: RecordLessPage,
    request: &Request,
) -> laravel::Result<Option<(&'static str, Prop)>> {
    let component = match page {
        RecordLessPage::Index => PageComponent::ResourcesIndex,
        RecordLessPage::Create => PageComponent::ResourcesCreate,
    };
    if !resource.schema().has_count_badges(page) || !partial::takes(request, component, "actionBadges") {
        return Ok(None);
    }
    Ok(header(resource, user, page).await?.badges.prop())
}

// `nodes`, and the drawings of the header's actions and of the cluster's sub-navigation.
fn icon_nodes_prop<U: PanelUser>(
    panel: &Arc<AnyPanel<U>>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    page: RecordLessPage,
    free: bool,
    nodes: IconNodes,
) -> Prop {
    let header = header(resource, user, page);
    let cluster = cluster::icon_nodes(
        panel,
        user,
        free_cluster(resource, free),
        &resource.identity().list_path(),
    );
    icon_nodes::prop(nodes, async move {
        let header = header.await?;
        let mut nodes = icon_nodes::of(&(&header.actions, &header.states));
        nodes.extend(cluster.await?);
        Ok(nodes)
    })
}

fn free_cluster<U: PanelUser>(resource: &Arc<dyn Resource<U>>, free: bool) -> Option<ClusterInfo> {
    resource.identity().cluster().filter(|_| free)
}

fn heading_prop<U: PanelUser>(
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    page: ResourcePage<'static, crate::ErasedRecord<'static>>,
) -> Prop {
    let (user, resource) = (user.clone(), Arc::clone(resource));
    inertia::lazy(async move || resource.navigation().page_heading(&user, page).await)
}

async fn cluster_navigation_props<U: PanelUser>(
    panel: &Arc<AnyPanel<U>>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    free: bool,
) -> laravel::Result<Option<Props>> {
    let Some(cluster) = free_cluster(resource, free) else {
        return Ok(None);
    };
    Ok(Some(
        member_props(panel, user, cluster, &resource.identity().list_path()).await?,
    ))
}

fn record_modal_prop<U: PanelUser>(
    panel: &Arc<AnyPanel<U>>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    query: &str,
) -> Prop {
    let (mut key, mut opens) = (None, false);
    for (name, value) in form_urlencoded::parse(query.as_bytes()) {
        match &*name {
            "edit" => key = Some(value.into_owned()),
            "create" => opens = true,
            _ => {}
        }
    }
    let opens = opens || key.is_some();
    let (panel, user, resource) = (Arc::clone(panel), user.clone(), Arc::clone(resource));
    let modal = async move || {
        let Some(key) = key else {
            if !resource.authorization().can_create(&user).await? {
                return Err(laravel::abort(403));
            }
            let access = resource.schema().create_form_access(&user, Map::new()).await?;
            let labels = default_labels(&panel, &user, &*resource, &access).await?;
            return Ok(schema::props::RecordModal {
                option_labels: serde_json::from_value(Value::Object(labels))?,
                ..schema::props::RecordModal::default()
            });
        };
        let mut seen = resource.reads().edit_record(&user, &key).await?;
        let mut record = seen.take_values();
        hydrate_extra_inputs(&resource.schema().form_fields(), &mut record)?;
        let labels = option_labels(&panel, Some(&user), &*resource, &record, Operation::Edit).await?;
        let fields = resource.schema().form_fields();
        Ok(schema::props::RecordModal {
            file_urls: file_urls(fields.iter().copied(), &record, seen.can_view()).await?,
            download_urls: download_urls(fields, &record, seen.can_view()).await?,
            record: Some(serde_json::from_value(record)?),
            option_labels: serde_json::from_value(Value::Object(labels))?,
            locked_form: seen.own_form().cloned(),
        })
    };
    if opens {
        inertia::lazy(modal)
    } else {
        inertia::optional(modal)
    }
}

pub(crate) async fn create<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(slug)): Params<Segments<String>>,
    request: Request,
) -> laravel::Result<Page> {
    let resource = panel.resource_at(&user, &slug).await?;
    create_page(panel.shared(), user, resource, &request).await
}

async fn create_page<U: PanelUser>(
    panel: &Arc<AnyPanel<U>>,
    user: U,
    resource: Arc<dyn Resource<U>>,
    request: &Request,
) -> laravel::Result<Page> {
    if !resource.authorization().has_create_page() {
        return Err(laravel::abort(404));
    }
    if !resource.authorization().can_create(&user).await? {
        return Err(laravel::abort(403));
    }
    render_hook::enter(HookPage::resource(resource.identity().slug()));
    let fill = bracketed(request.uri().query().unwrap_or_default(), "fill");
    let access = resource.schema().create_form_access(&user, fill).await?;
    let schema_prop = if partial::takes(request, PageComponent::ResourcesCreate, "resource") {
        let form = PageForm::Seen(Box::new(access.clone()));
        schema_prop(
            &resource,
            member_answer(panel, &user, &*resource, Some(form), None).await?,
        )?
    } else {
        inertia::null()
    };
    let (header_actions, action_states) = header_props(&resource, &user, RecordLessPage::Create);
    let action_badges = action_badges(&resource, &user, RecordLessPage::Create, request).await?;
    let form_actions = form_action_runs::states(&*resource, &user, Operation::Create, None).await?;
    let heading = heading_prop(&user, &resource, ResourcePage::Create);
    let cluster_navigation = cluster_navigation_props(panel, &user, &resource, true).await?;
    let icon_nodes = icon_nodes_prop(
        panel,
        &user,
        &resource,
        RecordLessPage::Create,
        true,
        icon_nodes::of(&form_actions),
    );
    let panel = Arc::clone(panel);
    let option_labels = inertia::lazy(async move || default_labels(&panel, &user, &*resource, &access).await);
    let mut props = props! {
        resource => schema_prop,
        optionLabels => option_labels,
        formActions => form_actions,
        headerActions => header_actions,
        actionStates => action_states,
        iconNodes => icon_nodes,
        heading => heading,
    };
    props.extend(action_badges);
    props.extend(cluster_navigation.into_iter().flatten());
    Ok(inertia::render(PageComponent::ResourcesCreate, props))
}

#[laravel::query]
pub(crate) struct StoreQuery {
    #[serde(rename = "_another")]
    #[default]
    another: bool,
}

pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(slug)): Params<Segments<String>>,
    Query(query): Query<StoreQuery>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let resource = panel.resource_at(&user, &slug).await?;
    store_record(&panel, &user, &*resource, query, input).await
}

pub(crate) async fn store_nested<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((parent, key, slug))): Params<Segments<(String, String, String)>>,
    Query(query): Query<StoreQuery>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let resource = panel
        .resource_at(&user, &record_page_path(&parent, &key, &slug))
        .await?;
    store_record(&panel, &user, &*resource, query, input).await
}

async fn store_record<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    query: StoreQuery,
    input: Map<String, Value>,
) -> laravel::Result<Response> {
    let slug = resource.identity().slug();
    let related = panel.related_resources(resource);
    let check = Precognition::current();
    let stored = resource
        .writes()
        .ok_or_else(|| laravel::abort(404))?
        .store(user, Write::sent(WriteKind::Form, input, check.clone()), &related)
        .await;
    if check.is_some() {
        return precognition::respond(stored);
    }
    let toast = |saved: &SavedRecord| saved_toast(panel, resource, saved, "resources.notifications.created");
    // A simple resource's modal saved from the list, which it goes back to, or creates another in.
    if resource.identity().is_simple() {
        return respond_with(panel, stored, toast, |_| Redirect::back());
    }
    respond_with(panel, stored, toast, |saved| {
        Redirect::to(match (query.another, saved.redirect.clone()) {
            (true, _) => panel.url(&format!("/{slug}/create")),
            (false, Some(redirect)) => redirect,
            (false, None) => saved_url(panel, resource, &saved, panel.writes.create_page_redirect),
        })
    })
}

pub(crate) async fn show<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Params(Segments((slug, key))): Params<Segments<(String, String)>>,
    request: Request,
) -> laravel::Result<Response> {
    let user = match request.user::<U>().await? {
        Some(user) => user,
        None if panel.auth.guest_access => {
            return guest_record_page(panel.shared(), panel.find(&slug)?, &key, &request).await;
        }
        None => return Err(laravel::abort(401)),
    };
    let resource = &panel.resource_at(&user, &slug).await?;
    if !resource.authorization().has_view_page() {
        return Err(laravel::abort(404));
    }
    let record = resource
        .reads()
        .view_record(Some(&user), &key, &panel.entry_resources(&**resource))
        .await?;
    let page = boxed(|| record_page(panel.shared(), &user, resource, &key, &request, record, Operation::View)).await?;
    Ok(page.into_response())
}

async fn guest_record_page<U: PanelUser>(
    panel: &Arc<AnyPanel<U>>,
    resource: &Arc<dyn Resource<U>>,
    key: &str,
    request: &Request,
) -> laravel::Result<Response> {
    let related = panel.entry_resources(&**resource);
    let mut seen = match resource.reads().view_record(None, key, &related).await {
        Ok(seen) => seen,
        Err(denial) => return deny_guest(panel, request, denial),
    };
    let (record, entry_urls) = (seen.take_values(), seen.take_entry_urls());
    let nodes = value_icons(&**resource, &seen, &record);
    let mut props = Props::new();
    // Without an infolist, the page shows a guest the form read-only.
    if seen.infolist().is_none() {
        let labels = option_labels(panel, None, &**resource, &record, Operation::View).await?;
        let fields = resource.schema().form_fields();
        props = props
            .with("optionLabels", labels)
            .with(
                "fileUrls",
                file_urls(fields.iter().copied(), &record, seen.can_view()).await?,
            )
            .with("downloadUrls", download_urls(fields, &record, seen.can_view()).await?);
    }
    let answer = PageAnswer::of(&**resource, None, seen.form().cloned(), seen.infolist().cloned())
        .await?
        .in_panel(panel, &**resource);
    let schema_prop = schema_prop(resource, answer)?;
    for section in seen.lazy_sections() {
        let (panel, resource, key, section) =
            (Arc::clone(panel), Arc::clone(resource), key.to_owned(), section.clone());
        let prop = format!("lazyEntries.{section}");
        let entries = inertia::optional(async move || {
            let related = panel.entry_resources(&*resource);
            resource.reads().lazy_entries(None, &key, &section, &related).await
        });
        props = props.with(prop, entries);
    }
    if let Some(navigation) = record_navigation_prop(resource, None, seen.key(), request.uri().query(), Operation::View)
    {
        props = props.with("recordNavigation", navigation);
    }
    if !nodes.is_empty() {
        props = props.with("iconNodes", nodes);
    }
    let props = props
        .with("resource", schema_prop)
        .with("record", record)
        .with("entryUrls", entry_urls)
        .with("headerActions", Vec::<schema::ActionItem>::new())
        .with("actionStates", BTreeMap::<String, schema::RecordActionState>::new())
        .with("canView", true)
        .with("relationManagers", Vec::<schema::props::RelationManagerTab>::new())
        .with("headerWidgets", Vec::<schema::Widget>::new())
        .with("footerWidgets", Vec::<schema::Widget>::new());
    Ok(inertia::render(PageComponent::ResourcesView, props).into_response())
}

pub(crate) async fn record_view<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Params(Segments((slug, key))): Params<Segments<(String, String)>>,
    request: Request,
) -> laravel::Result<Response> {
    let view = match request.user::<U>().await? {
        Some(user) => member_record_view(&panel, &user, &panel.resource_at(&user, &slug).await?, &key).await?,
        None if panel.auth.guest_access => guest_record_view(&panel, panel.find(&slug)?, &key).await?,
        None => return Err(laravel::abort(401)),
    };
    Ok(super::uncached(view))
}

// The View page's infolist as the user sees it on the record, narrowed to what the card shows.
pub(crate) async fn peek<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key))): Params<Segments<(String, String)>>,
    request: Request,
) -> laravel::Result<Response> {
    let resource = panel.resource_at(&user, &slug).await?;
    let infolist = resource.schema().infolist();
    let infolist = infolist.filter(|_| resource.authorization().has_view_page());
    let infolist = infolist.ok_or_else(|| laravel::abort(404))?;
    let related = panel.entry_resources(&*resource);
    let mut seen = resource.reads().view_record(Some(&user), &key, &related).await?;
    let query = form_urlencoded::parse(request.uri().query().unwrap_or_default().as_bytes());
    let chosen: Vec<String> = query
        .filter(|(name, _)| name == "entries[]")
        .map(|(_, entry)| entry.into_owned())
        .collect();
    let access = seen.infolist().cloned().unwrap_or_default();
    let peeked = infolist.peeked(&access, (!chosen.is_empty()).then_some(&chosen));
    let mut states = schema::EntryStates::default();
    if let Value::Object(values) = seen.take_values() {
        peeked.add_states(&mut states, values, seen.take_entry_urls());
    }
    for section in &peeked.sections {
        let loaded = resource
            .reads()
            .lazy_entries(Some(&user), &key, section, &related)
            .await?;
        peeked.add_states(&mut states, loaded.values, loaded.urls);
    }
    states.icon_nodes = infolist.value_icons(&states.values);
    Ok(super::uncached(schema::props::RecordPeek {
        icon_nodes: icon_nodes::of(&peeked.schema),
        infolist: peeked.schema,
        states,
    }))
}

pub(crate) async fn member_record_view<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    key: &str,
) -> laravel::Result<schema::props::RecordView> {
    if !resource.authorization().has_view_page() {
        return Err(laravel::abort(404));
    }
    let related = panel.entry_resources(&**resource);
    let seen = resource.reads().view_record(Some(user), key, &related).await?;
    record_view_of(panel, Some(user), resource, key, &related, seen).await
}

// The View page's record as JSON: the infolist with its lazy sections, or else the form read-only.
async fn record_view_of<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: Option<&U>,
    resource: &Arc<dyn Resource<U>>,
    key: &str,
    related: &[(&str, &dyn Resource<U>)],
    mut seen: Seen<PageReader>,
) -> laravel::Result<schema::props::RecordView> {
    let (mut record, entry_urls) = (seen.take_values(), seen.take_entry_urls());
    if user.is_some() {
        hydrate_extra_inputs(&resource.schema().form_fields(), &mut record)?;
    }
    let mut view = schema::props::RecordView {
        entry_urls,
        ..schema::props::RecordView::default()
    };
    if seen.infolist().is_some() {
        let sections = seen.lazy_sections().to_vec();
        view.lazy_entries = all_lazy_entries(resource, user, key, sections, related).await?;
    } else {
        let labels = option_labels(panel, user, &**resource, &record, Operation::View).await?;
        let fields = resource.schema().form_fields();
        view.option_labels = Some(serde_json::from_value(Value::Object(labels))?);
        view.file_urls = Some(file_urls(fields.iter().copied(), &record, seen.can_view()).await?);
        view.download_urls = Some(download_urls(fields, &record, seen.can_view()).await?);
    }
    let nodes = value_icons(&**resource, &seen, &record);
    view.record = serde_json::from_value(record)?;
    let form = schema_form(&**resource, user, &seen).await?;
    let answer = PageAnswer::of(&**resource, user, form, seen.infolist().cloned()).await?;
    view.resource = drawn_schema(&**resource, &answer);
    view.resource.icon_nodes.extend(nodes);
    Ok(view)
}

// The drawings of the icons that the values of the infolist's icon entries name, when the page shows it.
fn value_icons<U: PanelUser>(resource: &dyn Resource<U>, seen: &Seen<PageReader>, record: &Value) -> IconNodes {
    let infolist = resource.schema().infolist().filter(|_| seen.infolist().is_some());
    match (infolist, record.as_object()) {
        (Some(infolist), Some(values)) => infolist.value_icons(values),
        _ => IconNodes::new(),
    }
}

// The form of a record page's schema: the one that shows the record, or beside a member's infolist, the resource's form
// as the user sees it.
async fn schema_form<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: Option<&U>,
    seen: &Seen<PageReader>,
) -> laravel::Result<Option<PageForm>> {
    match (seen.form(), user) {
        (Some(form), _) => Ok(Some(form.clone())),
        (None, Some(user)) => {
            let access = resource.schema().form_access(user).await?;
            Ok(Some(PageForm::Seen(Box::new(FieldAccess::clone(&access)))))
        }
        (None, None) => Ok(None),
    }
}

// A guest reads the infolist, or else the form read-only, without the fields that a guest may not see.
async fn guest_record_view<U: PanelUser>(
    panel: &AnyPanel<U>,
    resource: &Arc<dyn Resource<U>>,
    key: &str,
) -> laravel::Result<schema::props::RecordView> {
    if !resource.authorization().has_view_page() {
        return Err(laravel::abort(404));
    }
    let related = panel.entry_resources(&**resource);
    let seen = resource.reads().view_record(None, key, &related).await?;
    record_view_of(panel, None, resource, key, &related, seen).await
}

async fn all_lazy_entries<U: PanelUser>(
    resource: &Arc<dyn Resource<U>>,
    user: Option<&U>,
    key: &str,
    sections: Vec<String>,
    related: &[(&str, &dyn Resource<U>)],
) -> laravel::Result<Option<BTreeMap<String, schema::EntryStates>>> {
    let mut lazy_entries = BTreeMap::new();
    for section in sections {
        let entries = resource.reads().lazy_entries(user, key, &section, related).await?;
        lazy_entries.insert(section, entries);
    }
    Ok((!lazy_entries.is_empty()).then_some(lazy_entries))
}

pub(crate) async fn edit<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key))): Params<Segments<(String, String)>>,
    request: Request,
) -> laravel::Result<Page> {
    let resource = &panel.resource_at(&user, &slug).await?;
    if !resource.authorization().has_edit_page() {
        return Err(laravel::abort(404));
    }
    let record = resource.reads().edit_record(&user, &key).await?;
    boxed(|| record_page(panel.shared(), &user, resource, &key, &request, record, Operation::Edit)).await
}

async fn record_page<U: PanelUser>(
    panel: &Arc<AnyPanel<U>>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    key: &str,
    request: &Request,
    mut seen: Seen<PageReader>,
    operation: Operation,
) -> laravel::Result<Page> {
    // A simple resource edits its records in its list's modal.
    if operation == Operation::Edit && resource.identity().is_simple() {
        return Err(laravel::abort(404));
    }
    let (mut record, entry_urls, header) = (seen.take_values(), seen.take_entry_urls(), seen.take_header());
    render_hook::enter(HookPage::record(resource.identity().slug(), seen.key().clone()));
    hydrate_extra_inputs(&resource.schema().form_fields(), &mut record)?;
    let (component, page) = match operation {
        Operation::View => (PageComponent::ResourcesView, Operation::View),
        _ => (PageComponent::ResourcesEdit, Operation::Edit),
    };
    let mut nodes = icon_nodes::of(&(&header.actions, &header.states));
    nodes.extend(value_icons(&**resource, &seen, &record));
    let mut props = if seen.infolist().is_some() {
        lazy_entries(panel, user, resource, key, seen.lazy_sections().to_vec())
    } else {
        form_props(panel, user, resource, &record, operation, seen.can_view())
    };
    props.extend(header.badges.prop());
    let schema_prop = if partial::takes(request, component, "resource") {
        let form = boxed(|| schema_form(&**resource, Some(user), &seen)).await?;
        let infolist = seen.infolist().cloned();
        schema_prop(
            resource,
            boxed(|| member_answer(panel, user, &**resource, form, infolist)).await?,
        )?
    } else {
        inertia::null()
    };
    if operation == Operation::Edit {
        let form_actions =
            boxed(|| form_action_runs::states(&**resource, user, operation, Some(seen.record()))).await?;
        nodes.extend(icon_nodes::of(&form_actions));
        props = props.with("formActions", form_actions);
    }
    let query_string = request.uri().query().unwrap_or_default();
    let (tabs, managers) = boxed(|| manager_props(panel, user, resource, &seen, query_string, page)).await?;
    nodes.extend(icon_nodes::of(&tabs));
    let location = match page {
        Operation::View => Location::Record(WidgetPage::View, key.to_owned()),
        _ => Location::Record(WidgetPage::Edit, key.to_owned()),
    };
    let widgets = boxed(|| resource_props(panel, user, resource, location, query_string)).await?;
    let icon_nodes = if resource.navigation().sub_navigation().is_empty() {
        if let Some(cluster_navigation) = boxed(|| cluster_navigation_props(panel, user, resource, true)).await? {
            props.extend(cluster_navigation);
        }
        let cluster = resource.identity().cluster();
        icon_nodes::prop(
            nodes,
            cluster::icon_nodes(panel, user, cluster, resource.identity().slug()),
        )
    } else {
        if let Some(badges) = boxed(|| sub_navigation_badges(panel, user, resource, key)).await? {
            props = props.with("subNavigationBadges", badges);
        }
        let (items, icon_nodes) = sub_navigation_props(panel, user, resource, &seen, key, page, nodes);
        props = props.with("subNavigation", items);
        icon_nodes
    };
    if resource.navigation().has_record_headings() {
        props = props.with("heading", heading(user, resource, &seen, page));
    }
    if let Some(navigation) = record_navigation_prop(resource, Some(user), seen.key(), request.uri().query(), page) {
        props = props.with("recordNavigation", navigation);
    }
    // In a panel that broadcasts, the edit form follows the saves that other browsers make, and shows
    // who else has the record open.
    let record = match operation {
        Operation::Edit => {
            let (record, presence) =
                crate::broadcast::edit_record(panel, resource.identity().slug(), seen.key(), record);
            if let Some(presence) = presence {
                props = props.with("presence", presence);
            }
            record
        }
        _ => inertia::Prop::value(record),
    };
    if operation == Operation::View {
        props = boxed(|| crate::activity_log::timeline::record_props(panel, user, resource, &seen, key, props)).await?;
        props = crate::ai::account::record_props(panel, user, resource, &seen, key, props);
    }
    props = boxed(|| crate::discussions::context::record_props(panel, user, &**resource, &seen, props)).await?;
    let props = props
        .with("resource", schema_prop)
        .with("record", record)
        .with("entryUrls", entry_urls)
        .with("headerActions", header.actions)
        .with("actionStates", header.states)
        .with("iconNodes", icon_nodes)
        .with("canView", seen.can_view() && resource.authorization().has_view_page())
        .with("relationManagers", tabs);
    Ok(inertia::render(
        component,
        props.into_iter().chain(managers).chain(widgets).collect::<Props>(),
    ))
}

fn lazy_entries<U: PanelUser>(
    panel: &Arc<AnyPanel<U>>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    key: &str,
    sections: Vec<String>,
) -> Props {
    let mut props = Props::new();
    for section in sections {
        let prop = format!("lazyEntries.{section}");
        let (panel, resource, user, key) = (Arc::clone(panel), Arc::clone(resource), user.clone(), key.to_owned());
        let entries = inertia::optional(async move || {
            let related = panel.entry_resources(&*resource);
            resource
                .reads()
                .lazy_entries(Some(&user), &key, &section, &related)
                .await
        });
        props = props.with(prop, entries);
    }
    props
}

fn form_props<U: PanelUser>(
    panel: &Arc<AnyPanel<U>>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    record: &Value,
    operation: Operation,
    can_view: bool,
) -> Props {
    let (panel, user, labelled, shown) = (Arc::clone(panel), user.clone(), Arc::clone(resource), record.clone());
    let labels = inertia::lazy(async move || option_labels(&panel, Some(&user), &*labelled, &shown, operation).await);
    let (shown_by, shown) = (Arc::clone(resource), record.clone());
    let files = inertia::lazy(async move || file_urls(shown_by.schema().form_fields(), &shown, can_view).await);
    let (shown_by, shown) = (Arc::clone(resource), record.clone());
    let downloads = inertia::lazy(async move || download_urls(shown_by.schema().form_fields(), &shown, can_view).await);
    Props::new()
        .with("optionLabels", labels)
        .with("fileUrls", files)
        .with("downloadUrls", downloads)
}

fn sub_navigation_props<U: PanelUser>(
    panel: &Arc<AnyPanel<U>>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    owner: &Seen<PageReader>,
    key: &str,
    page: Operation,
    nodes: IconNodes,
) -> (Prop, Prop) {
    let (items, named) = (
        record_sub_navigation(panel, user, resource, owner, key, page),
        record_sub_navigation(panel, user, resource, owner, key, page),
    );
    (
        inertia::lazy(async move || items.await.map(|items| items.to_vec())),
        icon_nodes::prop(nodes, async move { named.await.map(|items| icon_nodes::of(&*items)) }),
    )
}

fn heading<U: PanelUser>(user: &U, resource: &Arc<dyn Resource<U>>, owner: &Seen<PageReader>, page: Operation) -> Prop {
    let (user, resource, owner) = (user.clone(), Arc::clone(resource), owner.read().clone());
    inertia::lazy(async move || {
        let page = ResourcePage::of_record(page, owner.record());
        resource.navigation().page_heading(&user, page).await
    })
}

// Read once a request, however many of the page's props ask for it.
fn record_sub_navigation<U: PanelUser>(
    panel: &Arc<AnyPanel<U>>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    owner: &Seen<PageReader>,
    key: &str,
    page: Operation,
) -> impl Future<Output = laravel::Result<Arc<Vec<schema::SubNavigationItem>>>> + Send + 'static {
    memo::once(
        (resource.identity().slug().to_owned(), key.to_owned()),
        (
            Arc::clone(panel),
            user.clone(),
            Arc::clone(resource),
            owner.read().clone(),
            key.to_owned(),
        ),
        move |(panel, user, resource, owner, key)| async move {
            let active = match page {
                Operation::View => ActivePage::View,
                _ => ActivePage::Edit,
            };
            let items = sub_navigation(&panel, &user, &*resource, owner.record(), &key, active);
            owner.reading(Some(&user), items).await.map(Arc::new)
        },
    )
}

pub(super) async fn list_answer<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
) -> laravel::Result<PageAnswer> {
    let access = resource.schema().form_access(user).await?;
    let form = PageForm::Seen(Box::new(FieldAccess::clone(&access)));
    member_answer(panel, user, resource, Some(form), None).await
}

async fn member_answer<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    form: Option<PageForm>,
    infolist: Option<InfolistAccess>,
) -> laravel::Result<PageAnswer> {
    let answer = PageAnswer::of(resource, Some(user), form, infolist).await?;
    Ok(answer.in_panel(panel, resource))
}

// The list, the create and the record pages send the same schema, which the browser keeps until its key changes, so a
// visit that finds it there builds none of it.
pub(super) fn schema_prop<U: PanelUser>(resource: &Arc<dyn Resource<U>>, answer: PageAnswer) -> laravel::Result<Prop> {
    let key = answer.key(&**resource)?;
    let resource = Arc::clone(resource);
    Ok(inertia::lazy(async move || drawn_schema(&*resource, &answer)).once_as(key))
}

// The drawings follow from the schema, so its key leaves them out.
fn drawn_schema<U: PanelUser>(resource: &dyn Resource<U>, answer: &PageAnswer) -> schema::Resource {
    let mut schema = answer.schema(resource);
    schema.icon_nodes = icon_nodes::of(&schema);
    schema
}

// Read on each visit, so that a related record created, renamed or deleted since shows, and so that the options
// that a filter reads for the user stay out of the schema, which other users share.
fn filters_prop<U: PanelUser>(
    panel: &Arc<AnyPanel<U>>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    table: &schema::Table,
) -> Prop {
    let has_relationships = table
        .filters
        .iter()
        .any(|filter| filter.props.contains_key("relationship"));
    if !has_relationships && !resource.schema().loads_filter_options() {
        return inertia::null();
    }
    let (panel, user, resource) = (Arc::clone(panel), user.clone(), Arc::clone(resource));
    let mut table = schema::Table {
        filters: table.filters.clone(),
        ..schema::Table::default()
    };
    inertia::lazy(async move || {
        offer_related(&panel, &user, &*resource, &mut table).await?;
        Ok::<_, laravel::Error>(table.filters)
    })
}

pub(super) async fn option_labels<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: Option<&U>,
    resource: &dyn Resource<U>,
    record: &Value,
    operation: Operation,
) -> laravel::Result<Map<String, Value>> {
    let mut labels = Map::new();
    let fields = resource.schema().form_fields();
    for (name, _) in resource.schema().relationships() {
        // A field that the user may not see has no value in the record.
        let Some(value) = record.get(name) else {
            continue;
        };
        // A form may declare the column twice, such as a hidden field that fills it on create beside the select that
        // shows it on edit.
        if !fields
            .iter()
            .any(|field| field.name() == name && !field.is_hidden_on(operation))
        {
            continue;
        }
        let Some(related) = panel.related(user, resource, name).await? else {
            continue;
        };
        // A `#[belongs_to_many]` field's value is a list of keys, which gets a list of options.
        let keys = match value {
            Value::Array(keys) => keys.as_slice(),
            value => std::slice::from_ref(value),
        };
        let mut options = resource
            .reads()
            .relationship_options_for(user, name, related, keys)
            .await?
            .into_iter()
            .flatten();
        if value.is_array() {
            let options = options.map(serde_json::to_value).collect::<Result<Vec<_>, _>>()?;
            if !options.is_empty() {
                labels.insert(name.to_owned(), Value::Array(options));
            }
        } else if let Some(option) = options.next() {
            labels.insert(name.to_owned(), Value::String(option.label));
        }
    }
    let values = record.as_object();
    for field in fields.iter().filter(|field| !field.is_hidden_on(operation)) {
        let (Some(values), Some(_)) = (values, field.morph()) else {
            continue;
        };
        let (Some(options), Some(key)) = (
            field.record_options_in(values),
            values.get(field.name()).filter(|key| !key.is_null()),
        ) else {
            continue;
        };
        let chosen = chosen_options(panel, user, options, std::slice::from_ref(key)).await?;
        if let Some(option) = chosen.into_iter().flatten().next() {
            labels.insert(field.name().to_owned(), Value::String(option.label));
        }
    }
    for field in &fields {
        if let Some(value) = record.get(field.name())
            && let Some(label) = search_result_labels(field, value).await?
        {
            labels.insert(field.name().to_owned(), label);
        }
    }
    if let Some(record) = record.as_object() {
        labels.extend(item_search_result_labels(resource.schema().form_fields(), record).await?);
        for (path, options) in item_option_labels(Some(panel), user, resource.schema().form_fields(), record).await? {
            labels.insert(path, serde_json::to_value(options)?);
        }
        for (path, nodes) in icon_labels(fields, record) {
            labels.insert(path, serde_json::to_value(nodes)?);
        }
    }
    Ok(labels)
}

// `None` when the panel lets the user see none of the records' resource.
async fn chosen_options<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: Option<&U>,
    options: &RecordOptions,
    keys: &[Value],
) -> laravel::Result<Option<Vec<schema::SelectOption>>> {
    let Some(related) = options.model().and_then(|model| panel.resource_of(model)) else {
        return Ok(None);
    };
    if !related.authorization().can_view_any(user).await? {
        return Ok(None);
    }
    let found = related.reads().record_options_for(user, options, keys).await?;
    Ok(Some(found.into_iter().flatten().collect()))
}

pub(super) async fn default_labels<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    access: &FieldAccess,
) -> laravel::Result<Map<String, Value>> {
    let defaults = Value::Object(access.defaults());
    option_labels(panel, Some(user), resource, &defaults, Operation::Create).await
}

#[laravel::query]
pub(crate) struct UpdateQuery {
    #[serde(rename = "_section")]
    #[default]
    section: bool,
    #[serde(rename = "_autosave")]
    #[default]
    autosave: bool,
    // The query of the list that the record was opened from, which its pages keep.
    list: Option<String>,
}

// An autosave shows no toast, since the form's bar says it saved.
pub(crate) async fn update<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key))): Params<Segments<(String, String)>>,
    Query(query): Query<UpdateQuery>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let resource = panel.resource_at(&user, &slug).await?;
    update_record(&panel, &user, &*resource, &key, query, input).await
}

async fn update_record<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    key: &str,
    query: UpdateQuery,
    input: Map<String, Value>,
) -> laravel::Result<Response> {
    if !resource.authorization().has_edit_page() {
        return Err(laravel::abort(404));
    }
    let slug = resource.identity().slug();
    let related = panel.related_resources(resource);
    let kind = if query.section {
        WriteKind::Section
    } else {
        WriteKind::Form
    };
    let check = Precognition::current();
    let updated = resource
        .writes()
        .ok_or_else(|| laravel::abort(404))?
        .update(user, key, Write::sent(kind, input, check.clone()), &related)
        .await;
    if check.is_some() {
        return precognition::respond(updated);
    }
    // A conflict goes back to the edit page, never as a 409 or a 423: Inertia reads a 409 as a
    // version or location change, and any other status that isn't a page opens its error modal.
    let saved = match updated {
        Ok(Update::Saved(saved)) => {
            crate::collaboration::sync::settle_attachments(panel, resource, &saved).await;
            Ok(saved)
        }
        Ok(Update::Conflict(mut conflict)) => {
            let access = resource.schema().form_access(user).await?;
            access.unseen().leave_out_of(&mut conflict.theirs);
            inertia::flash("conflict", conflict)?;
            return Ok(Redirect::back().into_response());
        }
        Err(error) => Err(error),
    };
    let toast = |saved: &SavedRecord| {
        if query.autosave {
            None
        } else {
            saved_toast(panel, resource, saved, "resources.notifications.saved")
        }
    };
    if resource.identity().is_simple() {
        return respond_with(panel, saved, toast, |_| Redirect::back());
    }
    respond_with(panel, saved, toast, |saved| {
        let url = match (query.section || query.autosave, saved.redirect.clone()) {
            (true, _) => saved_url(panel, resource, &saved, RedirectPage::Edit),
            (false, Some(redirect)) => redirect,
            (false, None) => saved_url(panel, resource, &saved, panel.writes.edit_page_redirect),
        };
        let record = panel.url(&format!("/{slug}/{}", key_segment(&saved.key)));
        Redirect::to(keeping_list(url, &record, query.list.as_deref()))
    })
}

// A failed write goes back with a toast rather than an error page, so that its form keeps what the user typed.
pub(super) fn respond<U: PanelUser, T>(
    panel: &AnyPanel<U>,
    result: laravel::Result<T>,
    message: String,
    to: impl FnOnce(T) -> Redirect,
) -> laravel::Result<Response> {
    respond_with(
        panel,
        result,
        |_| Some(Notification::new(message).status(Status::Success)),
        to,
    )
}

pub(super) fn respond_with<U: PanelUser, T>(
    panel: &AnyPanel<U>,
    result: laravel::Result<T>,
    toast: impl FnOnce(&T) -> Option<Notification>,
    to: impl FnOnce(T) -> Redirect,
) -> laravel::Result<Response> {
    let error = match result {
        Ok(value) => {
            if let Some(toast) = toast(&value) {
                toast.send()?;
            }
            return Ok(to(value).into_response());
        }
        Err(error) if error.status() == StatusCode::UNPROCESSABLE_ENTITY => return Err(error),
        Err(error) => error,
    };
    let status = error.status();
    let notifications = &panel.notifications.errors;
    let toast = match status {
        StatusCode::NOT_FOUND => notifications.toast(status, || panel.trans("resources.missing", &[])),
        status if status.is_server_error() => notifications
            .toast(status, || panel.trans("resources.failed", &[]))
            .map(|toast| match debug_detail(&error, laravel::config().app.debug) {
                Some(detail) => toast.body(detail),
                None => toast,
            }),
        _ => notifications.message(laravel::errors::public_message(&error)),
    };
    let Some(toast) = toast else {
        return Err(error);
    };
    if status.is_server_error() {
        laravel::report(error);
    }
    if status == StatusCode::FORBIDDEN {
        note_denial();
    }
    toast.send()?;
    Ok(Redirect::back().into_response())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_reload_reads_the_last_row_that_the_query_names_from_the_first_record() {
        assert_eq!(row_key("tab=pending&row=7"), Some("7".to_owned()));
        assert_eq!(row_key("row=7&row=a%20b"), Some("a b".to_owned()));
        assert_eq!(row_key("row=&search=rust"), None);
        let query = row_query(TableQuery::parse("search=rust&tab=pending&cursor=abc&page=2&total=40"));
        assert_eq!((query.cursor, query.page, query.total), (None, None, None));
        assert_eq!(query.search.as_deref(), Some("rust"));
    }

    #[test]
    fn a_page_asks_for_the_lazy_values_of_the_rows_that_its_query_lists() {
        assert_eq!(
            lazy_keys("cursor=abc&lazy%5B%5D=7&lazy%5B%5D=a%20b&lazy%5B%5D="),
            Some(vec!["7".to_owned(), "a b".to_owned()])
        );
        assert_eq!(
            lazy_keys("lazy%5B0%5D=7&lazy%5B1%5D=8"),
            Some(vec!["7".to_owned(), "8".to_owned()])
        );
        assert_eq!(lazy_keys("lazy=7&lazyStates%5B%5D=8&search=rust"), None);
        let many = (0..=crate::table::MAX_SELECTABLE_RECORDS)
            .map(|key| format!("lazy[]={key}"))
            .collect::<Vec<_>>();
        assert_eq!(
            lazy_keys(&many.join("&")).map(|keys| keys.len() as u64),
            Some(crate::table::MAX_SELECTABLE_RECORDS)
        );
    }
}
