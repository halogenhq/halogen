use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use laravel::inertia::{self, Page, Prop, Props, props};
use laravel::prelude::*;
use laravel::str::Str;
use serde::Serialize;
use serde_json::{Map, Value};

use super::relation_managers::{self, manager_props};
use super::{action_runs, form_action_runs, saved_views};
use crate::PanelId;
use crate::cluster::member_sub_navigation;
use crate::errors::debug_detail;
use crate::form::{FieldAccess, file_urls, hydrate_extra_inputs, item_fields, save_alone};
use crate::http::middleware::{deny_guest, note_denial};
use crate::http::precognition::{self, Precognition};
use crate::http::{PanelUser, memo};
use crate::page::{ActivePage, sub_navigation};
use crate::panel::AnyPanel;
use crate::render_hook::{self, HookPage};
use crate::resource::{
    FormRecord, HeadingPage, IndexRecords, Narrowing, PageHeader, RecordLessPage, RecordOptions, RecordPage,
    SavedRecord, TableQuery, Update, key_segment,
};
use crate::resource_url::bracketed;
use crate::schema::{self, Operation, PageComponent, Status};
use crate::table::{EMPTY_OPTION, FilterValue, LazyStates, TAB};
use crate::tenancy::{FiveSegments, Segments};
use crate::widgets::{Location, WidgetPage, resource_props};
use crate::{ActionResult, Notification, NotificationAction, Panel, RedirectPage, Resource};

/// The list: the resource's schema, its filters with their related records, a page of its records
/// with what the user may do to each, its header's actions with what each is for the user, its
/// widgets and its tabs' counts. Each prop that reads more than the schema is a closure, which runs
/// only when the visit asks for its prop, so that a partial reload, such as the bell's or a widget's,
/// lists no records. The states of the table's expansion on the record that the query string's
/// `expand` names load as an optional prop, which a row asks for as it expands. A partial reload of
/// a list that scrolls infinitely reads the row of the record that the query string's [`ROW`] names
/// alone, which the list matches to the row it holds by its route key (see [`row_query`]). The values
/// of the table's lazy columns load as an optional prop too, for the records that the query string's
/// [`LAZY`] list names, or else for the page's.
///
/// A table that is read-only for the user lists its records without their record actions, bulk
/// actions and versions, so that no row offers an action or a selection. A panel with
/// [`guest_access`](Panel::guest_access) lists them to guests as well (see [`guest_list`]).
pub(crate) async fn index<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Params(Segments(slug)): Params<Segments<String>>,
    request: Request,
) -> laravel::Result<Response> {
    let resource = Arc::clone(panel.find(&slug)?);
    match request.user::<U>().await? {
        Some(user) => list(&panel, user, resource, &request, Vec::new()).await,
        None if panel.guest_access => guest_list(&panel, resource, &request).await,
        None => Err(laravel::abort(401)),
    }
}

/// `resource`'s list for `user`, as [`index`] describes it, with `sub_navigation`, the
/// sub-navigation of the parent record that a nested resource's list is a page of.
async fn list<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: U,
    resource: Arc<dyn Resource<U>>,
    request: &Request,
    sub_navigation: Vec<schema::SubNavigationItem>,
) -> laravel::Result<Response> {
    let (schema, _, schema_prop) = page_schema(panel, &user, &resource).await?;
    if let Some(default_view) = saved_views::default_view(panel, &user, &*resource, &schema.table, request).await? {
        return Ok(default_view.into_response());
    }
    let query_string = request.uri().query().unwrap_or_default();
    let query = applied(TableQuery::parse(query_string), &schema.table).with_defaults(&schema.table, query_string);
    let row = row_key(query_string)
        .filter(|_| schema.table.infinite_scroll && request.header("x-inertia-partial-data").is_some());
    let query = match &row {
        Some(_) => row_query(query),
        None => query,
    };
    let row = row.as_deref();
    if !resource.authorization().can_view_any(Some(&user)).await? {
        // Listing the records fails with the policy's denial and its message.
        records(&resource, Some(&user), &query, row).await?;
    }
    render_hook::enter(HookPage::resource(resource.identity().slug()));
    let counted: Vec<String> = schema
        .table
        .tabs
        .iter()
        .filter(|tab| tab.badge_count)
        .map(|tab| tab.name.clone())
        .collect();
    let has_tab_counts = !counted.is_empty();
    let tab_counts = match counted.is_empty() {
        true => inertia::null(),
        false => {
            let (resource, user) = (Arc::clone(&resource), user.clone());
            inertia::defer(async move || tab_counts(&*resource, Some(&user), counted).await)
        }
    };
    let widgets = resource_props(panel, &user, &*resource, Location::Index(query.clone()), query_string).await?;
    let filters = filters_prop(panel, &user, &resource, &schema);
    let action_modal = action_runs::modal_prop(panel, &user, &resource, query_string);
    let expansion = expansion_prop(Some(&user), &resource, query_string);
    let (header_actions, action_states) = header_props(&resource, &user, RecordLessPage::Index);
    let saved_views = saved_views::prop(panel, &user, &resource, &schema.table);
    let simple = resource.identity().is_simple();
    let record_modal = match simple {
        true => record_modal_prop(panel, &user, &resource, query_string),
        false => inertia::null(),
    };
    let heading = heading_prop(&user, &resource, HeadingPage::Index);
    let cluster_navigation = cluster_navigation_prop(panel, &user, &resource, sub_navigation.is_empty());
    let read_only = schema.table.read_only;
    let infinite = schema.table.infinite_scroll;
    let route_key = schema.record_route_key_name.clone();
    let page = (&resource, Some(&user), &query, row);
    // In a panel that broadcasts, each write of a record, and each event of the host's that the table follows,
    // reloads the rows of a list that pages. A list that scrolls infinitely merges its rows, which a live prop
    // can't, so its counts alone are live, and the page reloads its rows from the first page on the event they
    // bring.
    let listeners = match crate::broadcast::is_connected(panel) {
        true => crate::broadcast::resource_listeners(
            &panel.channel_path(),
            crate::tenancy::current_segment().as_deref(),
            &*resource,
        )?,
        false => Vec::new(),
    };
    // A list that scrolls infinitely appends each page's records, and what goes with them, to the
    // pages it shows.
    let row_prop = |pick| match infinite {
        true => records_prop(page, pick).merge(),
        false => live(records_prop(page, pick), &listeners),
    };
    let props = props! {
            resource => schema_prop,
            filters => filters,
            records => match infinite {
                true => scrolled(records(&resource, Some(&user), &query, row), &route_key),
                false => live(records_prop(page, |page| page.records.clone()), &listeners),
            },
            can => row_prop(|page| json(&page.can)),
            recordUrls => row_prop(|page| json(&page.record_urls)),
            recordActions => match read_only {
                true => inertia::null(),
                false => row_prop(|page| json(&page.record_actions)),
            },
            bulkActions => match read_only {
                true => inertia::null(),
                false => row_prop(|page| json(&page.bulk_actions)),
            },
            recordVersions => match read_only {
                true => inertia::null(),
                false => row_prop(|page| json(&page.record_versions)),
            },
            groups => row_prop(|page| json(&page.groups)),
            summaries => live(records_prop(page, |page| json(&page.summaries)), &listeners),
            lazyStates => lazy_states_prop(Some(&user), &resource, &query, lazy_keys(query_string)),
            query => inertia::lazy({
                let (query, page) = (query.clone(), records(&resource, Some(&user), &query, row));
                async move || page.await.map(|page| with_current_page(query, &page))
            }),
            filterIndicators => records_prop(page, |page| page.filter_indicators.clone()),
            searchCapped => live(records_prop(page, |page| page.search_capped), &listeners),
            tabCounts => match has_tab_counts {
                true => live(tab_counts, &listeners),
                false => tab_counts,
            },
            canCreate => inertia::lazy(async move || resource.authorization().can_create(&user).await),
            headerActions => header_actions,
            actionStates => action_states,
            actionModal => action_modal,
            expansion => expansion,
            savedViews => saved_views,
            simple => simple,
            recordModal => record_modal,
            heading => heading,
    };
    let mut props = props.into_iter().chain(widgets).collect::<Props>();
    if let Some(items) = cluster_navigation {
        props.insert("subNavigation", items);
    } else if !sub_navigation.is_empty() {
        props.insert("subNavigation", sub_navigation);
    }
    Ok(inertia::render(PageComponent::ResourcesIndex, props)
        .without_ssr()
        .into_response())
}

/// `resource`'s list for a guest, on a panel with [`guest_access`](Panel::guest_access), under the
/// policy's `view_any` for a guest: the table as a guest may see it, without the form, the actions,
/// the relationship filters, whose options are records, and the cluster's sub-navigation, and the
/// records of the resource's query for a guest, with what a guest may do to each. A guest whom the
/// policy denies goes to the login page (see [`deny_guest`]).
async fn guest_list<U: PanelUser>(
    panel: &AnyPanel<U>,
    resource: Arc<dyn Resource<U>>,
    request: &Request,
) -> laravel::Result<Response> {
    if !resource.authorization().can_view_any(None).await? {
        return deny_guest(panel, request, laravel::abort(403));
    }
    let (schema, _, schema_prop) = once_schema(
        panel,
        &*resource,
        (guest_schema(&*resource).await?, FieldAccess::default()),
    )?;
    let query_string = request.uri().query().unwrap_or_default();
    let query = applied(TableQuery::parse(query_string), &schema.table).with_defaults(&schema.table, query_string);
    let counted: Vec<String> = schema
        .table
        .tabs
        .iter()
        .filter(|tab| tab.badge_count)
        .map(|tab| tab.name.clone())
        .collect();
    let tab_counts = match counted.is_empty() {
        true => inertia::null(),
        false => {
            let resource = Arc::clone(&resource);
            inertia::defer(async move || tab_counts(&*resource, None, counted).await)
        }
    };
    let page = (&resource, None, &query, None);
    let props = props! {
        resource => schema_prop,
        filters => inertia::null(),
        records => match schema.table.infinite_scroll {
            true => scrolled(records(&resource, None, &query, None), &schema.record_route_key_name),
            false => records_prop(page, |page| page.records.clone()),
        },
        can => records_prop(page, |page| json(&page.can)),
        recordUrls => records_prop(page, |page| json(&page.record_urls)),
        recordActions => inertia::null(),
        bulkActions => inertia::null(),
        recordVersions => inertia::null(),
        groups => records_prop(page, |page| json(&page.groups)),
        summaries => records_prop(page, |page| json(&page.summaries)),
        lazyStates => lazy_states_prop(None, &resource, &query, lazy_keys(query_string)),
        query => inertia::lazy({
            let (query, page) = (query.clone(), records(&resource, None, &query, None));
            async move || page.await.map(|page| with_current_page(query, &page))
        }),
        filterIndicators => records_prop(page, |page| page.filter_indicators.clone()),
        searchCapped => records_prop(page, |page| page.search_capped),
        tabCounts => tab_counts,
        canCreate => false,
        headerActions => Vec::<schema::ActionItem>::new(),
        actionStates => BTreeMap::<String, schema::RecordActionState>::new(),
        expansion => expansion_prop(None, &resource, query_string),
        savedViews => inertia::null(),
        headerWidgets => Vec::<schema::Widget>::new(),
        footerWidgets => Vec::<schema::Widget>::new(),
        simple => resource.identity().is_simple(),
    };
    Ok(inertia::render(PageComponent::ResourcesIndex, props)
        .without_ssr()
        .into_response())
}

/// The resource's schema as a guest may see it on its list and View pages: the list's table and the
/// infolist without what a guest may not see, with no form, which a guest has no use for, no action
/// and no relationship filter, whose options would be records.
async fn guest_schema<U: PanelUser>(resource: &dyn Resource<U>) -> laravel::Result<schema::Resource> {
    let mut schema = schema::Resource {
        form: schema::Form::default(),
        ..resource.schema().index_schema(None, &[]).await?
    };
    without_actions(&mut schema.table);
    schema
        .table
        .filters
        .retain(|filter| !filter.props.contains_key("relationship"));
    Ok(schema)
}

/// What the list applies of the query that the request asks for, which the `query` prop returns,
/// so that the list shows what its records hold rather than what the query string said: the levels
/// of the sort by what the table sorts by, a group among the table's, a page size that the table
/// offers or else its default, a search of a table that searches, the searches of the columns that
/// search on their own, and the filters that the table has, a select filter with only the options
/// it offers.
pub(crate) fn applied(mut query: TableQuery, table: &schema::Table) -> TableQuery {
    let sorts = |name: &str| {
        table
            .columns
            .iter()
            .any(|column| column.sortable && column.name == name)
            || table
                .default_sort
                .iter()
                .chain(&table.default_sort_then)
                .any(|sort| sort.column == name)
    };
    query.sort.retain(|level| sorts(&level.name));
    if !query
        .group
        .as_ref()
        .is_some_and(|group| table.groups.iter().any(|known| known.name == group.name))
    {
        query.group = None;
    }
    query.search_columns.retain(|name, _| {
        table
            .columns
            .iter()
            .any(|column| column.searchable_individually && column.name == *name)
    });
    query.per_page = query
        .per_page
        .map(|size| match table.pagination_page_options.contains(&size) {
            true => size,
            false => table.default_pagination_page_option,
        });
    if !table.searchable {
        query.search = None;
    }
    query.filters.retain(|name, value| {
        if name == TAB {
            return true;
        }
        let Some(filter) = table.filters.iter().find(|filter| filter.name == *name) else {
            return false;
        };
        let (Some(Value::Object(options)), None) = (filter.props.get("options"), filter.props.get("relationship"))
        else {
            return true;
        };
        let empty = filter.props.get("emptyOption") == Some(&Value::Bool(true));
        let offered = |value: &String| options.contains_key(value) || (empty && value == EMPTY_OPTION);
        match value {
            FilterValue::One(one) => offered(one),
            FilterValue::Many(many) => {
                many.retain(offered);
                !many.is_empty()
            }
            FilterValue::Fields(_) => false,
        }
    });
    query
}

/// `query` with the page that the list's records show, which a page past the last one leaves for
/// the last, unless the request asks for none.
fn with_current_page(mut query: TableQuery, page: &IndexRecords) -> TableQuery {
    if query.page.is_some() {
        query.page = page.records.get("current_page").and_then(Value::as_u64).or(query.page);
    }
    query
}

/// The page of the list's records that `query` asks for, for `user` or a guest, or the row of the
/// record whose route key is `row` alone, which a request lists once however many of the list's
/// props read it.
fn records<U: PanelUser>(
    resource: &Arc<dyn Resource<U>>,
    user: Option<&U>,
    query: &TableQuery,
    row: Option<&str>,
) -> impl Future<Output = laravel::Result<Arc<IndexRecords>>> + Send + 'static {
    let inputs = (
        Arc::clone(resource),
        user.cloned(),
        query.clone(),
        row.map(str::to_owned),
    );
    memo::once(
        resource.identity().slug().to_owned(),
        inputs,
        |(resource, user, query, row)| async move {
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

/// The query-string key that names the record whose row a partial reload of a list that scrolls
/// infinitely reads alone, as the write of one of its cells goes back to the list with it.
pub(crate) const ROW: &str = "row";

/// The route key that the query string's [`ROW`] names, if any.
fn row_key(query: &str) -> Option<String> {
    form_urlencoded::parse(query.as_bytes())
        .filter(|(name, _)| name == ROW)
        .last()
        .map(|(_, key)| key.into_owned())
        .filter(|key| !key.is_empty())
}

/// `query` as the row of one record reads it: from the first of its records, which the query's
/// cursor would skip. The read keeps the trash filter's choice alone of the search, the filters and
/// the tab, so that a record that a cell's write moved out of the list's query comes back with its
/// fresh values and version.
fn row_query(query: TableQuery) -> TableQuery {
    TableQuery {
        cursor: None,
        page: None,
        total: None,
        ..query
    }
}

/// The records of a list that scrolls infinitely, as an infinite scroll prop over `page`, whose rows
/// the browser matches by their route key, `route_key`: a reload of one row replaces it where it is,
/// and a next page appends the rows it doesn't hold.
fn scrolled(page: impl Future<Output = laravel::Result<Arc<IndexRecords>>> + Send + 'static, route_key: &str) -> Prop {
    inertia::scroll_with(async move || page.await.map(ScrollPage)).match_on(format!("data.{route_key}"))
}

/// A page of the list's records with the cursors of the pages around it, as the records prop of a
/// list that scrolls infinitely holds it.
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

/// A value of the page of the list's records as JSON, which the props that a list merges share.
fn json(value: &impl Serialize) -> Value {
    serde_json::to_value(value).unwrap_or_default()
}

/// `prop` made live on `listeners`, or as it is without any.
fn live(prop: Prop, listeners: &[inertia::LiveListener]) -> Prop {
    match listeners.is_empty() {
        true => prop,
        false => crate::broadcast::live(prop, listeners),
    }
}

/// A prop of the list that `pick` reads from the page of its records, or the row of one of them
/// (see [`records`]).
fn records_prop<U: PanelUser, T: Serialize + Send + 'static>(
    (resource, user, query, row): (&Arc<dyn Resource<U>>, Option<&U>, &TableQuery, Option<&str>),
    pick: fn(&IndexRecords) -> T,
) -> Prop {
    let page = records(resource, user, query, row);
    inertia::lazy(async move || page.await.map(|page| pick(&page)))
}

/// The query-string key that names, as a list, the records whose lazy columns' values a page asks
/// for: the rows it shows that await them, which a list that scrolls infinitely appends past the
/// page that its URL names.
const LAZY: &str = "lazy";

/// The route keys that the query string's [`LAZY`] list names, as `lazy[]=a` or `lazy[0]=a`, at most
/// [`MAX_SELECTABLE_RECORDS`](crate::table::MAX_SELECTABLE_RECORDS) of them, if it names any.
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

/// The values of the table's lazy columns on the page's records, or on the records whose route keys
/// `keys` names, by route key, as an optional prop, which the page asks for as its rows show. Each
/// answer adds the values of its rows to those that the page holds, as a list that scrolls infinitely
/// appends its rows.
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

/// The states of the table's expansion's entries on the record that the query string's `expand`
/// names, as an optional prop, which a row asks for as it expands. A request without a record, or
/// for a table that doesn't expand, is a `404`.
fn expansion_prop<U: PanelUser>(user: Option<&U>, resource: &Arc<dyn Resource<U>>, query: &str) -> Prop {
    let key = form_urlencoded::parse(query.as_bytes())
        .find(|(name, _)| name == "expand")
        .map(|(_, key)| key.into_owned());
    let (user, resource) = (user.cloned(), Arc::clone(resource));
    inertia::optional(async move || {
        let key = key.ok_or_else(|| laravel::abort(404))?;
        resource
            .reads()
            .expansion(user.as_ref(), &key)
            .await?
            .ok_or_else(|| laravel::abort(404))
    })
}

/// The props of the header of the list or the create page, `page`: its actions, and what each is for
/// the user, which a request reads once for both.
fn header_props<U: PanelUser>(resource: &Arc<dyn Resource<U>>, user: &U, page: RecordLessPage) -> (Prop, Prop) {
    let header = || {
        let inputs = (Arc::clone(resource), user.clone());
        memo::once(
            (resource.identity().slug().to_owned(), page),
            inputs,
            move |(resource, user)| async move { resource.schema().page_header_for(&user, page).await.map(Arc::new) },
        )
    };
    let (actions, states): (_, _) = (header(), header());
    (
        inertia::lazy(async move || actions.await.map(|header: Arc<PageHeader>| header.actions.clone())),
        inertia::lazy(async move || states.await.map(|header: Arc<PageHeader>| header.states.clone())),
    )
}

/// What the page `page` of `resource` shows above its content in place of its defaults for `user`,
/// as the resource's `page_heading` sets it.
fn heading_prop<U: PanelUser>(user: &U, resource: &Arc<dyn Resource<U>>, page: HeadingPage<'static>) -> Prop {
    let (user, resource) = (user.clone(), Arc::clone(resource));
    inertia::lazy(async move || resource.navigation().page_heading(&user, page).await)
}

/// The sub-navigation of the cluster that `resource` joins, on its page, when the page shows no
/// sub-navigation of its own (`free`): none for a resource outside a cluster.
fn cluster_navigation_prop<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    free: bool,
) -> Option<Prop> {
    let cluster = resource.identity().cluster().filter(|_| free)?;
    let (panel, user, path) = (panel.clone(), user.clone(), resource.identity().slug().to_owned());
    Some(inertia::lazy(async move || {
        member_sub_navigation(&panel, &user, Some(cluster), &path).await
    }))
}

/// What the modal of a simple resource's list starts from: the record that the query string's `edit`
/// names, under the policy's `update`, or else a blank create, under its `create`. A visit to a URL
/// that opens the modal, with `edit` or `create`, sends it with the list, and a partial reload asks
/// for it alone as the modal opens; any other visit leaves it out.
fn record_modal_prop<U: PanelUser>(
    panel: &AnyPanel<U>,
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
    let (panel, user, resource) = (panel.clone(), user.clone(), Arc::clone(resource));
    let modal = async move || {
        let Some(key) = key else {
            if !resource.authorization().can_create(&user).await? {
                return Err(laravel::abort(403));
            }
            let form = resource.schema().create_form_for(&user, Map::new()).await?;
            let (schema, access) = with_form(&*resource, &user, form).await?;
            let labels = default_labels(&panel, &user, &*resource, &schema, &access).await?;
            return Ok(schema::props::RecordModal {
                option_labels: serde_json::from_value(Value::Object(labels))?,
                ..schema::props::RecordModal::default()
            });
        };
        let FormRecord {
            mut record,
            can_view,
            locked_form,
            ..
        } = resource.reads().edit_record(&user, &key).await?;
        hydrate_extra_inputs(&resource.schema().form_fields(), &mut record)?;
        let (schema, access) = visible_schema(&*resource, &user).await?;
        hide_fields(&access, &mut record);
        let labels = option_labels(&panel, &user, &*resource, &schema, &record, Operation::Edit).await?;
        let urls = file_urls(resource.schema().form_fields(), &record, can_view).await?;
        Ok(schema::props::RecordModal {
            record: Some(serde_json::from_value(record)?),
            option_labels: serde_json::from_value(Value::Object(labels))?,
            file_urls: serde_json::from_value(Value::Object(urls))?,
            locked_form: locked_form.map(|(form, _)| form),
        })
    };
    if opens {
        inertia::lazy(modal)
    } else {
        inertia::optional(modal)
    }
}

/// How many records each of `tabs` keeps for `user` or a guest, by name, which their badges show:
/// one count query each, which lists no records, however the table pages.
async fn tab_counts<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: Option<&U>,
    tabs: Vec<String>,
) -> laravel::Result<BTreeMap<String, u64>> {
    let mut counts = BTreeMap::new();
    for tab in tabs {
        let query = TableQuery {
            filters: BTreeMap::from([(TAB.to_owned(), FilterValue::One(tab.clone()))]),
            ..TableQuery::default()
        };
        counts.insert(tab, resource.reads().count(user, query).await?);
    }
    Ok(counts)
}

/// The create page, under the policy's `create`, with its header's actions. Its URL's `fill[..]`
/// starts fields with values, as `?fill[post_id]=12`, which `ResourceSchema::create_form_for` keeps or
/// leaves out.
pub(crate) async fn create<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(slug)): Params<Segments<String>>,
    request: Request,
) -> laravel::Result<Page> {
    let resource = Arc::clone(panel.find(&slug)?);
    create_page(&panel, user, resource, &request).await
}

/// `resource`'s create page for `user`, as [`create`] describes it.
async fn create_page<U: PanelUser>(
    panel: &AnyPanel<U>,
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
    let form = resource.schema().create_form_for(&user, fill).await?;
    let (schema, access, schema_prop) = once_schema(panel, &*resource, with_form(&*resource, &user, form).await?)?;
    let (header_actions, action_states) = header_props(&resource, &user, RecordLessPage::Create);
    let form_actions = form_action_runs::states(&*resource, &user, Operation::Create, None).await?;
    let heading = heading_prop(&user, &resource, HeadingPage::Create);
    let cluster_navigation = cluster_navigation_prop(panel, &user, &resource, true);
    let panel = panel.clone();
    let option_labels = inertia::lazy(async move || default_labels(&panel, &user, &*resource, &schema, &access).await);
    let mut props = props! {
        resource => schema_prop,
        optionLabels => option_labels,
        formActions => form_actions,
        headerActions => header_actions,
        actionStates => action_states,
        heading => heading,
    };
    if let Some(items) = cluster_navigation {
        props.insert("subNavigation", items);
    }
    Ok(inertia::render(PageComponent::ResourcesCreate, props).without_ssr())
}

/// The query string of a create: `_another=1` returns to a blank create form, as "Create & create
/// another" asks.
#[laravel::query]
pub(crate) struct StoreQuery {
    #[serde(rename = "_another")]
    #[default]
    another: bool,
}

/// Creates a record, or answers a Precognition request, which validates the create's input and
/// writes nothing (D29).
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(slug)): Params<Segments<String>>,
    Query(query): Query<StoreQuery>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let resource = panel.find(&slug)?;
    store_record(&panel, &user, &**resource, query, input).await
}

/// Creates a record of `resource` from `input`, as [`store`] describes it, then goes to its page
/// under the resource's slug.
async fn store_record<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    query: StoreQuery,
    input: Map<String, Value>,
) -> laravel::Result<Response> {
    let slug = resource.identity().slug();
    let related = panel.related_resources(resource);
    let stored = resource
        .writes()
        .ok_or_else(|| laravel::abort(404))?
        .store(user, input, &related, panel.database_transactions)
        .await;
    if Precognition::current().is_some() {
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
            (false, None) => saved_url(panel, slug, &saved, panel.create_page_redirect),
        })
    })
}

/// The View page: the record's infolist, or else its form read-only, under the policy's `view`, or
/// its `update` when the resource declares no `view`, with its header's actions, `EditAction` by
/// default, and its relation managers, read-only. Each lazy section of the infolist loads its entries as the optional
/// prop `lazyEntries.<key>`.
pub(crate) async fn show<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Params(Segments((slug, key))): Params<Segments<(String, String)>>,
    request: Request,
) -> laravel::Result<Response> {
    let resource = panel.find(&slug)?;
    let user = match request.user::<U>().await? {
        Some(user) => user,
        None if panel.guest_access => return guest_record_page(&panel, resource, &key, &request).await,
        None => return Err(laravel::abort(401)),
    };
    let record = resource
        .reads()
        .view_record(Some(&user), &key, &panel.entry_resources(&**resource))
        .await?;
    let page = record_page(&panel, &user, resource, &key, &request, record, Operation::View).await?;
    Ok(page.into_response())
}

/// The View page of the record whose key is `key` for a guest, on a panel with
/// [`guest_access`](Panel::guest_access), under the policy's `view` for a guest: the resource's
/// infolist as a guest may see it on the record, with its lazy sections, and no action, relation
/// manager, widget, sub-navigation, activity or discussion. A resource without an infolist shows a
/// guest none of its records. A guest whom the policy denies goes to the login page (see
/// [`deny_guest`]).
async fn guest_record_page<U: PanelUser>(
    panel: &AnyPanel<U>,
    resource: &Arc<dyn Resource<U>>,
    key: &str,
    request: &Request,
) -> laravel::Result<Response> {
    let related = panel.entry_resources(&**resource);
    let FormRecord {
        record,
        entry_urls,
        infolist,
        ..
    } = match resource.reads().view_record(None, key, &related).await {
        Ok(record) => record,
        Err(denial) => return deny_guest(panel, request, denial),
    };
    let mut schema = guest_schema(&**resource).await?;
    schema.infolist = infolist;
    let lazy_sections: Vec<String> = schema
        .infolist
        .as_ref()
        .map(|infolist| infolist.lazy_sections().into_iter().map(str::to_owned).collect())
        .unwrap_or_default();
    let (_, _, schema_prop) = once_schema(panel, &**resource, (schema, FieldAccess::default()))?;
    let mut props = Props::new();
    for section in lazy_sections {
        let (panel, resource, key) = (panel.clone(), Arc::clone(resource), key.to_owned());
        let prop = format!("lazyEntries.{section}");
        let entries = inertia::optional(async move || {
            let related = panel.entry_resources(&*resource);
            resource.reads().lazy_entries(None, &key, &section, &related).await
        });
        props = props.with(prop, entries);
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
    Ok(inertia::render(PageComponent::ResourcesView, props)
        .without_ssr()
        .into_response())
}

/// The edit page, under the policy's `update`, with its header's actions, `ViewAction` and
/// `DeleteAction` by default, and its relation managers.
pub(crate) async fn edit<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key))): Params<Segments<(String, String)>>,
    request: Request,
) -> laravel::Result<Page> {
    let resource = panel.find(&slug)?;
    let record = resource.reads().edit_record(&user, &key).await?;
    record_page(&panel, &user, resource, &key, &request, record, Operation::Edit).await
}

/// The edit or View page of `record`: its form as the user may see it, the record without the
/// fields they may not see, the labels of its relationship selects' records, the URLs of its
/// entries, its header's actions with what each is on the record, and the tabs of its relation
/// managers with their tables (see `relation_managers::manager_props`). A View page that shows an
/// infolist receives the states of its lazy sections' entries as optional props instead of option
/// labels.
async fn record_page<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    key: &str,
    request: &Request,
    record: FormRecord,
    operation: Operation,
) -> laravel::Result<Page> {
    // A simple resource edits its records in its list's modal.
    if operation == Operation::Edit && resource.identity().is_simple() {
        return Err(laravel::abort(404));
    }
    let FormRecord {
        key: record_key,
        mut record,
        entry_urls,
        header_actions,
        action_states,
        can_view,
        locked_form,
        infolist,
    } = record;
    render_hook::enter(HookPage::record(resource.identity().slug(), record_key.clone()));
    hydrate_extra_inputs(&resource.schema().form_fields(), &mut record)?;
    let (mut visible, access) = match locked_form.filter(|_| operation == Operation::Edit) {
        Some(locked) => with_form(&**resource, user, locked).await?,
        None => visible_schema(&**resource, user).await?,
    };
    if infolist.is_some() {
        visible.infolist = infolist;
    }
    let (schema, access, schema_prop) = once_schema(panel, &**resource, (visible, access))?;
    let mut props = Props::new();
    match schema.infolist.as_ref().filter(|_| operation == Operation::View) {
        Some(infolist) => {
            for section in infolist.lazy_sections() {
                let prop = format!("lazyEntries.{section}");
                let (panel, resource, user, key, section) = (
                    panel.clone(),
                    Arc::clone(resource),
                    user.clone(),
                    key.to_owned(),
                    section.to_owned(),
                );
                let entries = inertia::optional(async move || {
                    let related = panel.entry_resources(&*resource);
                    resource
                        .reads()
                        .lazy_entries(Some(&user), &key, &section, &related)
                        .await
                });
                props = props.with(prop, entries);
            }
        }
        None => {
            hide_fields(&access, &mut record);
            let (panel, user, labelled, shown) = (panel.clone(), user.clone(), Arc::clone(resource), record.clone());
            let labels =
                inertia::lazy(async move || option_labels(&panel, &user, &*labelled, &schema, &shown, operation).await);
            let (resource, shown) = (Arc::clone(resource), record.clone());
            let file_urls =
                inertia::lazy(async move || file_urls(resource.schema().form_fields(), &shown, can_view).await);
            props = props.with("optionLabels", labels).with("fileUrls", file_urls);
        }
    }
    let (component, page) = match operation {
        Operation::View => (PageComponent::ResourcesView, RecordPage::View),
        _ => (PageComponent::ResourcesEdit, RecordPage::Edit),
    };
    if operation == Operation::Edit {
        props = props.with(
            "formActions",
            form_action_runs::states(&**resource, user, operation, Some(key)).await?,
        );
    }
    let query_string = request.uri().query().unwrap_or_default();
    let (tabs, managers) = manager_props(panel, user, resource, key, query_string, page).await?;
    let location = match page {
        RecordPage::View => Location::Record(WidgetPage::View, key.to_owned()),
        RecordPage::Edit => Location::Record(WidgetPage::Edit, key.to_owned()),
    };
    let widgets = resource_props(panel, user, &**resource, location, query_string).await?;
    if !resource.navigation().sub_navigation().is_empty() {
        let active = match page {
            RecordPage::View => ActivePage::View,
            RecordPage::Edit => ActivePage::Edit,
        };
        let (panel, user, resource, key) = (panel.clone(), user.clone(), Arc::clone(resource), key.to_owned());
        let items = inertia::lazy(async move || {
            let owner = resource.authorization().owner(&user, &key, page).await?;
            sub_navigation(&panel, &user, &*resource, owner.record(), &key, active).await
        });
        props = props.with("subNavigation", items);
    } else if let Some(items) = cluster_navigation_prop(panel, user, resource, true) {
        props = props.with("subNavigation", items);
    }
    if resource.navigation().has_record_headings() {
        let (user, resource, key) = (user.clone(), Arc::clone(resource), key.to_owned());
        let heading = inertia::lazy(async move || {
            let owner = resource.authorization().owner(&user, &key, page).await?;
            let page = match page {
                RecordPage::View => HeadingPage::View(owner.record()),
                RecordPage::Edit => HeadingPage::Edit(owner.record()),
            };
            resource.navigation().page_heading(&user, page).await
        });
        props = props.with("heading", heading);
    }
    // In a panel that broadcasts, the edit form follows the saves that other browsers make, and shows
    // who else has the record open.
    let record = match operation {
        Operation::Edit => {
            let (record, presence) =
                crate::broadcast::edit_record(panel, resource.identity().slug(), &record_key, record);
            if let Some(presence) = presence {
                props = props.with("presence", presence);
            }
            record
        }
        _ => inertia::Prop::value(record),
    };
    if operation == Operation::View {
        props = crate::activity_log::timeline::record_props(panel, user, resource, key, props).await?;
        props = crate::ai::account::record_props(panel, user, resource, key, props);
    }
    props = crate::discussions::context::record_props(panel, user, resource, key, props).await?;
    let props = props
        .with("resource", schema_prop)
        .with("record", record)
        .with("entryUrls", entry_urls)
        .with("headerActions", header_actions)
        .with("actionStates", action_states)
        .with("canView", can_view)
        .with("relationManagers", tabs)
        .with(
            "actionModal",
            relation_managers::modal_prop(panel, user, resource, key, query_string)
                .unwrap_or_else(|| action_runs::modal_prop(panel, user, resource, query_string)),
        );
    Ok(inertia::render(
        component,
        props.into_iter().chain(managers).chain(widgets).collect::<Props>(),
    )
    .without_ssr())
}

/// The resource's schema, with its form and its table's actions as `user` may see them, and what
/// they may do with its fields.
pub(super) async fn form_schema<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: &U,
) -> laravel::Result<(schema::Resource, FieldAccess)> {
    let (form, access) = resource.schema().form_for(user).await?;
    let actions = resource.schema().table_actions_for(user).await?;
    let mut schema = schema::Resource {
        form,
        ..resource.schema().declared()
    };
    schema.table.record_actions = actions.record_actions;
    schema.table.toolbar_actions = actions.toolbar_actions;
    Ok((schema, access))
}

/// Leaves the values of the fields that the user may not see out of `record`.
pub(super) fn hide_fields(access: &FieldAccess, record: &mut Value) {
    if let Value::Object(record) = record {
        access.hide_in(record);
    }
}

/// The resource's schema as `user` may see it on every page of the resource, its list's table and
/// its form without what they may not see, with no relationship filter's options, which are records
/// rather than what the user may see; and what they may do with the form's fields.
pub(crate) async fn visible_schema<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: &U,
) -> laravel::Result<(schema::Resource, FieldAccess)> {
    with_form(resource, user, resource.schema().form_for(user).await?).await
}

/// The resource's schema as [`visible_schema`] gives it, with `form` as the user may see it. A
/// table that is read-only for the user offers no action, in its rows, its toolbar, its header or its
/// columns.
async fn with_form<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: &U,
    (form, access): (schema::Form, FieldAccess),
) -> laravel::Result<(schema::Resource, FieldAccess)> {
    let mut schema = schema::Resource {
        form,
        ..resource.schema().index_schema(Some(user), &[]).await?
    };
    if schema.table.read_only {
        without_actions(&mut schema.table);
    }
    Ok((schema, access))
}

/// `table` without its actions: those of its rows, its toolbar, its header, its columns and its
/// empty state.
fn without_actions(table: &mut schema::Table) {
    table.record_actions.clear();
    table.toolbar_actions.clear();
    table.header_actions.clear();
    table.empty_state_actions.clear();
    for column in &mut table.columns {
        column.props.remove("action");
    }
}

/// What an action that a request runs works on, which tells the pages besides the table that may
/// offer it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Run {
    /// One record, as a row's action or the record pages' header actions do.
    Record,
    /// No record, as a toolbar's action or a page's header actions do.
    NoRecord,
    /// The selected records, as a bulk action does.
    Selection,
}

/// Refuses with a `403` a run of `action`, which works on `run`, when the table of `resource` is
/// read-only for `user` and no page besides the table offers the action: the record pages' headers
/// for a record's action, and every page's header for one that runs on no record.
pub(super) async fn refuse_read_only<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: &U,
    action: &str,
    run: Run,
) -> laravel::Result<()> {
    if !resource.schema().is_table_read_only(user).await? {
        return Ok(());
    }
    let first = action.split('.').next().unwrap_or_default();
    let headers = resource.schema().page_headers();
    let pages = match run {
        Run::Record => vec![&headers.edit, &headers.view],
        Run::NoRecord => vec![&headers.index, &headers.create, &headers.edit, &headers.view],
        Run::Selection => Vec::new(),
    };
    let offered = pages
        .into_iter()
        .flatten()
        .flat_map(schema::ActionItem::actions)
        .any(|action| action.name == first);
    match offered {
        true => Ok(()),
        false => Err(laravel::abort(403)),
    }
}

/// The resource's [`visible_schema`] for `user`, with what they may do with its fields, and the
/// schema as a `once` prop (see [`once_schema`]).
pub(super) async fn page_schema<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
) -> laravel::Result<(schema::Resource, FieldAccess, Prop)> {
    once_schema(panel, &**resource, visible_schema(&**resource, user).await?)
}

/// The schema, with what the user may do with its fields, and the schema as a `once` prop that the
/// browser keeps from page to page, under a key that tells apart what each user may see in each
/// locale with no query: a hash of the visible schema. The list, the create and the record pages
/// send the same schema, so that a visit between them sends it once. The breadcrumbs of a resource
/// of a cluster start with the cluster's, and the table of a panel that broadcasts is live.
fn once_schema<U: PanelUser>(
    panel: &AnyPanel<U>,
    resource: &dyn Resource<U>,
    (mut schema, access): (schema::Resource, FieldAccess),
) -> laravel::Result<(schema::Resource, FieldAccess, Prop)> {
    if let Some(cluster) = resource.identity().cluster() {
        schema.breadcrumbs.insert(0, cluster.breadcrumb(panel));
    }
    schema.table.live = match panel.broadcasting {
        true => Some(schema.table.live.unwrap_or_default()),
        false => None,
    };
    let mut hasher = DefaultHasher::new();
    serde_json::to_string(&schema)?.hash(&mut hasher);
    let key = format!("halogen.schema.{}.{:016x}", schema.slug, hasher.finish());
    let sent = schema.clone();
    Ok((schema, access, inertia::lazy(async move || sent).once_as(key)))
}

/// The list's filters with the options of its relationship filters, which are related records the
/// user may see, rather than the schema the browser keeps: each visit to the list reads them again,
/// so that a related record created, renamed or deleted since shows, and a filter that has grown
/// past its options' limit turns searchable. A table without relationship filters has none, and a
/// partial reload of the list's records doesn't ask for them.
fn filters_prop<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    schema: &schema::Resource,
) -> Prop {
    let has_relationships = schema
        .table
        .filters
        .iter()
        .any(|filter| filter.props.contains_key("relationship"));
    if !has_relationships {
        return inertia::null();
    }
    let (panel, user, resource) = (panel.clone(), user.clone(), Arc::clone(resource));
    inertia::lazy(async move || {
        let mut related = Vec::new();
        for (column, _) in resource.identity().relationships() {
            if let Some(found) = panel.related(&user, &*resource, column).await? {
                related.push((column, found));
            }
        }
        Ok::<_, laravel::Error>(
            resource
                .schema()
                .index_schema(Some(&user), &related)
                .await?
                .table
                .filters,
        )
    })
}

/// The labels of the related records that the record's relationship selects have chosen, keyed by
/// field, so that `operation`'s page shows them before any search: a `#[belongs_to_many]` field's
/// as a list of options. A field the page hides or leaves out, or whose related records the user may
/// not see, has none. A relationship select in a list's items has the options that its items chose,
/// as a list too, under its path, as `sections.story.post_id`, which each item picks its own from.
pub(super) async fn option_labels<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    schema: &schema::Resource,
    record: &Value,
    operation: Operation,
) -> laravel::Result<Map<String, Value>> {
    let mut labels = Map::new();
    for (field, _) in resource.identity().relationships() {
        // A field that the user may not see has no value in the record.
        let Some(value) = record.get(field) else {
            continue;
        };
        let hidden = schema.form.components.iter().any(|component| {
            component.props.get("name").and_then(Value::as_str) == Some(field)
                && component
                    .props
                    .get("hiddenOn")
                    .and_then(Value::as_array)
                    .is_some_and(|pages| pages.iter().any(|page| page == operation.as_str()))
        });
        if hidden {
            continue;
        }
        let Some(related) = panel.related(user, resource, field).await? else {
            continue;
        };
        // A `#[belongs_to_many]` field's value is a list of keys, which gets a list of options.
        let keys = match value {
            Value::Array(keys) => keys.as_slice(),
            value => std::slice::from_ref(value),
        };
        let mut options = resource
            .reads()
            .relationship_options_for(user, field, related, keys)
            .await?
            .into_iter()
            .flatten();
        if value.is_array() {
            let options = options.map(serde_json::to_value).collect::<Result<Vec<_>, _>>()?;
            if !options.is_empty() {
                labels.insert(field.to_owned(), Value::Array(options));
            }
        } else if let Some(option) = options.next() {
            labels.insert(field.to_owned(), Value::String(option.label));
        }
    }
    let mut chosen: BTreeMap<String, (&RecordOptions, Vec<Value>)> = BTreeMap::new();
    if let Some(record) = record.as_object() {
        for item in item_fields(resource.schema().form_fields(), record) {
            let (Some(options), Some(value)) = (item.field.relationship(), item.values.get(item.field.name())) else {
                continue;
            };
            let (_, values) = chosen.entry(item.path).or_insert_with(|| (options, Vec::new()));
            if !value.is_null() && !values.contains(value) {
                values.push(value.clone());
            }
        }
    }
    for (path, (options, values)) in chosen {
        let related = options.model().and_then(|model| panel.resource_of(model));
        let Some(related) = related else {
            continue;
        };
        if values.is_empty() || !related.authorization().can_view_any(Some(user)).await? {
            continue;
        }
        let options = related
            .reads()
            .record_options_for(user, options, &values)
            .await?
            .into_iter()
            .flatten()
            .map(serde_json::to_value)
            .collect::<Result<Vec<_>, _>>()?;
        labels.insert(path, Value::Array(options));
    }
    Ok(labels)
}

/// The labels of the related records that the user's create page starts its relationship selects
/// with, which their `default_with` chooses (see [`option_labels`]).
pub(super) async fn default_labels<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    schema: &schema::Resource,
    access: &FieldAccess,
) -> laravel::Result<Map<String, Value>> {
    let defaults = Value::Object(access.defaults());
    option_labels(panel, user, resource, schema, &defaults, Operation::Create).await
}

/// The query string of an update: `_section=1` saves a section alone, as its
/// [`SaveSectionAction`](crate::action::SaveSectionAction) asks, and `_autosave=1` is the save
/// that the edit page makes on its own when its resource autosaves. Both stay on the edit page.
#[laravel::query]
pub(crate) struct UpdateQuery {
    #[serde(rename = "_section")]
    #[default]
    section: bool,
    #[serde(rename = "_autosave")]
    #[default]
    autosave: bool,
}

/// Updates a record, or answers a Precognition request, which validates the update's input and
/// writes nothing (D29). A section's save validates and writes the fields of its input alone, and
/// leaves the others as they are. An autosave shows no toast, since the form's bar says it saved,
/// and neither hook nor panel sends it elsewhere.
pub(crate) async fn update<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key))): Params<Segments<(String, String)>>,
    Query(query): Query<UpdateQuery>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let resource = panel.find(&slug)?;
    update_record(&panel, &user, &**resource, &key, query, input).await
}

/// Updates the record of `resource` whose route key is `key` from `input`, as [`update`] describes
/// it, then goes to its page under the resource's slug.
async fn update_record<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    key: &str,
    query: UpdateQuery,
    mut input: Map<String, Value>,
) -> laravel::Result<Response> {
    let slug = resource.identity().slug();
    let related = panel.related_resources(resource);
    if query.section {
        save_alone(input.keys().cloned().collect());
    }
    if Precognition::current().is_some() {
        // Validating isn't saving, so a save since the page opened is no conflict yet.
        input.remove("version");
        let updated = resource
            .writes()
            .ok_or_else(|| laravel::abort(404))?
            .update(user, key, input, &related, panel.database_transactions)
            .await;
        return precognition::respond(updated);
    }
    let updated = resource
        .writes()
        .ok_or_else(|| laravel::abort(404))?
        .update(user, key, input, &related, panel.database_transactions)
        .await;
    // A conflict goes back to the edit page, never as a 409 or a 423: Inertia reads a 409 as a
    // version or location change, and any other status that isn't a page opens its error modal.
    let saved = match updated {
        Ok(Update::Saved(saved)) => {
            crate::collaboration::sync::settle_attachments(panel, resource, &saved).await;
            Ok(saved)
        }
        Ok(Update::Conflict(mut conflict)) => {
            resource.schema().form_for(user).await?.1.hide_in(&mut conflict.theirs);
            inertia::flash("conflict", conflict)?;
            return Ok(Redirect::back().into_response());
        }
        Err(error) => Err(error),
    };
    let toast = |saved: &SavedRecord| match query.autosave {
        true => None,
        false => saved_toast(panel, resource, saved, "resources.notifications.saved"),
    };
    if resource.identity().is_simple() {
        return respond_with(panel, saved, toast, |_| Redirect::back());
    }
    respond_with(panel, saved, toast, |saved| {
        Redirect::to(match (query.section || query.autosave, saved.redirect.clone()) {
            (true, _) => saved_url(panel, slug, &saved, RedirectPage::Edit),
            (false, Some(redirect)) => redirect,
            (false, None) => saved_url(panel, slug, &saved, panel.edit_page_redirect),
        })
    })
}

/// Where a saved record's page goes when its resource has no hook that chooses (see [`saved_path`]).
fn saved_url<U: PanelUser>(panel: &AnyPanel<U>, slug: &str, saved: &SavedRecord, page: RedirectPage) -> String {
    panel.url(&saved_path(slug, saved, page))
}

/// The path in the panel of the panel's `page` for a saved record, at its key as saved. A record page
/// that the user may not open falls back to the edit page, then the View page, then the list.
fn saved_path(slug: &str, saved: &SavedRecord, page: RedirectPage) -> String {
    let key = key_segment(&saved.key);
    let (update, view) = (saved.can.contains(&"update"), saved.can.contains(&"view"));
    match page {
        RedirectPage::Index => format!("/{slug}"),
        RedirectPage::View if view => format!("/{slug}/{key}"),
        _ if update => format!("/{slug}/{key}/edit"),
        _ if view => format!("/{slug}/{key}"),
        _ => format!("/{slug}"),
    }
}

/// The result of a [`ReplicateAction`](crate::action::ReplicateAction)'s run that created `saved`, a copy
/// of a record of `resource`: the create's toast, then the copy's edit page, or else the page of it
/// that the user may open.
pub async fn replicated<U: PanelUser>(resource: &dyn Resource<U>, saved: SavedRecord) -> laravel::Result<ActionResult> {
    let panel = crate::panel::current::<U>().await?;
    let result = match saved_toast(&panel, resource, &saved, "resources.notifications.created") {
        Some(toast) => ActionResult::notify(toast),
        None => ActionResult::none(),
    };
    Ok(result.redirect(saved_url(
        &panel,
        resource.identity().slug(),
        &saved,
        RedirectPage::Edit,
    )))
}

/// The toast of a saved record: the one that the resource's hook gives, or else `message`, which
/// names the model, with the record's title and a link to its View page when the user may view it.
fn saved_toast<U: PanelUser>(
    panel: &AnyPanel<U>,
    resource: &dyn Resource<U>,
    saved: &SavedRecord,
    message: &str,
) -> Option<Notification> {
    if let Some(notification) = &saved.notification {
        return notification.clone();
    }
    let schema = resource.schema().declared();
    let label = panel.trans(message, &[("label", &schema.model_label)]).upper_first();
    let mut toast = Notification::new(label).status(Status::Success);
    if let Some(title) = &saved.title {
        toast = toast.body(title);
    }
    if saved.can.contains(&"view") {
        let url = panel.url(&format!("/{}/{}", schema.slug, key_segment(&saved.key)));
        toast = toast.actions([NotificationAction::new(panel.trans("actions.view", &[])).url(url)]);
    }
    Some(toast)
}

/// A write redirects to the URL that `to` gives its result, with `message` as a toast. A write that
/// fails goes back to the previous page with an error toast rather than replacing it with an error
/// page, so that its form keeps what the user typed: a write that the policy denies, or that a
/// resource hook halts with a client error such as `laravel::abort_with(409, "..")`, with the error's
/// message; a missing record, or a server error, which is reported, with Halogen's message or the
/// panel's wording of the status from [`error_notification`](Panel::error_notification). A panel
/// [`without_error_notifications`](Panel::without_error_notifications) renders the error page
/// instead. Invalid input stays a `422` with the fields' errors. With `APP_DEBUG`, a server error's
/// toast tells its message and where it originated.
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

/// A write responds as [`respond`] does, with the toast that `toast` gives its result, if any.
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
    let notifications = &panel.error_notifications;
    let toast = match status {
        StatusCode::NOT_FOUND => notifications.toast(status, || panel.trans("resources.missing", &[])),
        status if status.is_server_error() => notifications
            .toast(status, || panel.trans("resources.failed", &[]))
            .map(|toast| match debug_detail(&error, laravel::config().app.debug) {
                Some(detail) => toast.body(detail),
                None => toast,
            }),
        _ => notifications.message(error.to_string()),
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

/// The pages of a nested resource, under a parent record: `{panel}/{resource}/{key}/{page}`, its list,
/// which [`relation_pages::show`](super::relation_pages::show) routes to, and the create, edit and
/// View pages and the writes below it.
///
/// Each request finds the parent record as its View page does, in the user's query scope of the
/// parent's resource and under its policy's `view`, then binds the nested resource to it, whose
/// reads and writes reach the parent record's related records alone: a record of another parent is a
/// `404`, as an unknown one is.
pub(crate) mod nested {
    use super::*;
    use crate::relation_manager::Owner;
    use crate::resource::ParentRecord;

    /// The nested resource `nested` bound to `owner`, the record of `parent` whose route key is
    /// `key`, which its resource found and authorized.
    pub(crate) fn nest<U: PanelUser>(
        panel: &AnyPanel<U>,
        parent: &dyn Resource<U>,
        key: &str,
        nested: &Arc<dyn Resource<U>>,
        owner: Owner,
    ) -> laravel::Result<Arc<dyn Resource<U>>> {
        crate::resource::bind_parent(nested.identity().slug(), key);
        let path = format!("{}/{}", parent.identity().slug(), key_segment(key));
        let cluster = parent.identity().cluster().map(|cluster| cluster.breadcrumb(panel));
        let breadcrumbs = cluster.into_iter().chain([
            schema::Breadcrumb {
                title: parent.navigation().navigation_label(),
                url: Some(panel.url(&format!("/{}", parent.identity().slug()))),
            },
            schema::Breadcrumb {
                title: parent.identity().record_title(owner.record())?,
                url: Some(panel.url(&format!("/{path}"))),
            },
        ]);
        Arc::clone(nested).nest(ParentRecord {
            record: owner,
            path,
            breadcrumbs: breadcrumbs.collect(),
        })
    }

    /// The resource at `page` nested under the record of the resource at `slug` whose route key is
    /// `key`, bound to that record.
    async fn bound<U: PanelUser>(
        panel: &AnyPanel<U>,
        user: &U,
        slug: &str,
        key: &str,
        page: &str,
    ) -> laravel::Result<Arc<dyn Resource<U>>> {
        let parent = panel.find(slug)?;
        let nested = panel.find_nested(&**parent, page).ok_or_else(|| laravel::abort(404))?;
        let owner = parent.authorization().owner(user, key, RecordPage::View).await?;
        nest(panel, &**parent, key, nested, owner)
    }

    /// The nested resource's list under its parent record, with the parent record's sub-navigation.
    pub(crate) async fn index<U: PanelUser>(
        panel: &AnyPanel<U>,
        user: U,
        nested: Arc<dyn Resource<U>>,
        request: &Request,
        sub_navigation: Vec<schema::SubNavigationItem>,
    ) -> laravel::Result<Response> {
        list(panel, user, nested, request, sub_navigation).await
    }

    /// The nested resource's create page, `GET {panel}/{resource}/{key}/{page}/create`.
    pub(crate) async fn create<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, page))): Params<Segments<(String, String, String)>>,
        request: Request,
    ) -> laravel::Result<Page> {
        let nested = bound(&panel, &user, &slug, &key, &page).await?;
        create_page(&panel, user, nested, &request).await
    }

    /// Creates a record of the nested resource under its parent record, `POST
    /// {panel}/{resource}/{key}/{page}`, whose relation to the parent the create fills in.
    pub(crate) async fn store<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, page))): Params<Segments<(String, String, String)>>,
        Query(query): Query<StoreQuery>,
        Json(input): Json<Map<String, Value>>,
    ) -> laravel::Result<Response> {
        let nested = bound(&panel, &user, &slug, &key, &page).await?;
        store_record(&panel, &user, &*nested, query, input).await
    }

    /// The View page of a record of the nested resource, `GET {panel}/{resource}/{key}/{page}/{record}`.
    pub(crate) async fn show<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, page, record))): Params<Segments<(String, String, String, String)>>,
        request: Request,
    ) -> laravel::Result<Page> {
        let nested = bound(&panel, &user, &slug, &key, &page).await?;
        let shown = nested
            .reads()
            .view_record(Some(&user), &record, &panel.entry_resources(&*nested))
            .await?;
        record_page(&panel, &user, &nested, &record, &request, shown, Operation::View).await
    }

    /// The edit page of a record of the nested resource, `GET {panel}/{resource}/{key}/{page}/{record}/edit`.
    pub(crate) async fn edit<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, page, record))): Params<Segments<(String, String, String, String)>>,
        request: Request,
    ) -> laravel::Result<Page> {
        let nested = bound(&panel, &user, &slug, &key, &page).await?;
        let edited = nested.reads().edit_record(&user, &record).await?;
        record_page(&panel, &user, &nested, &record, &request, edited, Operation::Edit).await
    }

    /// Updates a record of the nested resource, `PATCH {panel}/{resource}/{key}/{page}/{record}`.
    pub(crate) async fn update<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, page, record))): Params<Segments<(String, String, String, String)>>,
        Query(query): Query<UpdateQuery>,
        Json(input): Json<Map<String, Value>>,
    ) -> laravel::Result<Response> {
        let nested = bound(&panel, &user, &slug, &key, &page).await?;
        update_record(&panel, &user, &*nested, &record, query, input).await
    }

    /// Runs a record action on a record of the nested resource,
    /// `POST {panel}/{resource}/{key}/{page}/{record}/actions/{action}`, as
    /// [`action_runs::store`](super::action_runs::store) runs one.
    pub(crate) async fn run_action<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, page, record, action))): Params<Segments<FiveSegments>>,
        request: Request,
    ) -> laravel::Result<Response> {
        let nested = bound(&panel, &user, &slug, &key, &page).await?;
        action_runs::run(&panel, &user, &nested, record, action, request).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_record_goes_to_the_panels_page_or_the_next_one_the_user_may_open() {
        let saved = |can: &[&'static str]| SavedRecord {
            key: "a b".into(),
            model_key: Value::from(1),
            can: can.to_vec(),
            title: None,
            redirect: None,
            notification: None,
        };
        let all = saved(&["view", "update"]);
        assert_eq!(saved_path("posts", &all, RedirectPage::Edit), "/posts/a%20b/edit");
        assert_eq!(saved_path("posts", &all, RedirectPage::View), "/posts/a%20b");
        assert_eq!(saved_path("posts", &all, RedirectPage::Index), "/posts");
        let viewer = saved(&["view"]);
        assert_eq!(saved_path("posts", &viewer, RedirectPage::Edit), "/posts/a%20b");
        let editor = saved(&["update"]);
        assert_eq!(saved_path("posts", &editor, RedirectPage::View), "/posts/a%20b/edit");
        for page in [RedirectPage::Edit, RedirectPage::View] {
            assert_eq!(saved_path("posts", &saved(&[]), page), "/posts");
        }
    }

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
