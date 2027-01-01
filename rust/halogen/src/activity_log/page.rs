// The store can't ask the policies, so the source reads the entries in chunks and keeps those that the viewer may see
// until it fills the page.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use laravel::auth::Authenticatable;
use laravel::http::Request;
use laravel::str::Str;
use serde::Serialize;
use serde_json::Value;

use super::runs::REORDER;
use super::store::{ActivityQuery, StoredActivity, UserActivity};
use super::timeline::{self, Narrowing, RunLabel, SECURITY, WRITES};
use super::{items, names};
use crate::events::FieldChange;
use crate::form::OPTIONS_LIMIT;
use crate::page::AnyPage;
use crate::panel::AnyPanel;
use crate::resource::key_segment;
use crate::schema;
use crate::table::{
    Constraint, DateFilter, FilterValue, Row, RowField, SelectFilter, SourcePage, SourceQuery, Table, TableSource,
    TableSpec, TernaryFilter, TextColumn,
};
use crate::tenancy::route_params_in;
use crate::{Admin, PanelId, PanelUser, Resource};

/// What a viewer may reach of the record of an entry of the activity log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActivityReach {
    /// The policy's `view` and `view_activity` let the viewer read the record's entries.
    Viewable {
        /// The record's route key, which its View page's URL holds, or none when it has no View page.
        route_key: Option<String>,
        /// The slugs of the record's pages that the viewer may open on it, whose own fields their
        /// entries show.
        pages: Vec<String>,
    },
    /// The record exists, and the viewer may not see it, or it is outside their scope.
    Hidden,
    /// No record has the key any more, so that the entry links nowhere.
    Gone,
}

pub(super) const CHUNK: u64 = 100;

/// What an entry of the page's own export is about.
pub(crate) const SLUG: &str = "activity";

const LOGINS: [&str; 2] = ["logged_in", "logged_out"];

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct ActivityRow {
    pub(super) id: String,
    pub(super) created_at: String,
    pub(super) actor: Option<String>,
    user_id: Option<String>,
    pub(super) resource: Option<String>,
    // The record's title, or its key, or else the resource or the page that the entry is about.
    pub(super) record: Option<String>,
    record_kind: Option<String>,
    pub(super) record_key: Option<String>,
    event: String,
    pub(super) label: String,
    pub(super) entry: schema::ActivityEntry,
}

#[allow(non_upper_case_globals)]
impl ActivityRow {
    const created_at: RowField<Self, laravel::time::Timestamp> = RowField::new("created_at");
    const actor: RowField<Self, Option<String>> = RowField::new("actor");
    const user_id: RowField<Self, Option<String>> = RowField::new("user_id");
    const resource: RowField<Self, Option<String>> = RowField::new("resource");
    const record: RowField<Self, Option<String>> = RowField::new("record");
    const record_kind: RowField<Self, Option<String>> = RowField::new("record_kind");
    const record_key: RowField<Self, Option<String>> = RowField::new("record_key");
    const event: RowField<Self, String> = RowField::new("event");
    const label: RowField<Self, String> = RowField::new("label");
    const logins: RowField<Self, bool> = RowField::new("logins");
}

impl Row for ActivityRow {
    const NAME: &'static str = "ActivityRow";
    const KEY: &'static str = "id";
}

/// Whether each user, by key, may access the request's tenant, asked once.
pub(crate) struct TenantMembers {
    request: Request,
    asked: Mutex<BTreeMap<String, bool>>,
}

impl TenantMembers {
    pub(crate) fn new(request: Request) -> Self {
        Self {
            request,
            asked: Mutex::default(),
        }
    }

    async fn has<U: PanelUser>(&self, panel: &AnyPanel<U>, user: &U) -> laravel::Result<bool> {
        let (Some(members), Some(_)) = (panel.tenancy.members(), crate::tenancy::current_key()) else {
            return Ok(true);
        };
        let key = actor_key(user)?;
        let asked = || self.asked.lock().unwrap_or_else(PoisonError::into_inner);
        let known = asked().get(&key).copied();
        if let Some(is_member) = known {
            return Ok(is_member);
        }
        let is_member = members.is_member(&self.request, user).await?;
        asked().insert(key, is_member);
        Ok(is_member)
    }
}

// A check of the tenant may cost a query, so a search asks it of this many of the people whom it finds.
const MEMBER_CHECKS: usize = 200;
// As long as it has nobody to offer, it goes on up to this many.
const MAX_MEMBER_CHECKS: usize = 1000;

/// The first people by name whose name holds `search`, whom the page's filter by user offers.
pub(crate) async fn found_actors<U: PanelUser>(
    panel: &AnyPanel<U>,
    store: &dyn UserActivity<U>,
    members: &TenantMembers,
    search: &str,
) -> laravel::Result<Vec<schema::SelectOption>> {
    let search = search.to_lowercase();
    let mut people = Vec::new();
    for actor in store.actors(panel.rows_place().key()).await? {
        let option = actor_option(panel, &actor)?;
        let name = option.label.to_lowercase();
        if name.contains(&search) {
            people.push((name, option, actor));
        }
    }
    people.sort_by(|(name, option, _), (other_name, other, _)| (name, &option.value).cmp(&(other_name, &other.value)));
    let mut found = Vec::new();
    for (checked, (_, option, actor)) in people.into_iter().take(MAX_MEMBER_CHECKS).enumerate() {
        if found.len() == OPTIONS_LIMIT as usize || checked >= MEMBER_CHECKS && !found.is_empty() {
            break;
        }
        if members.has(panel, &actor).await? {
            found.push(option);
        }
    }
    Ok(found)
}

/// Those of the users `keys` whom the filter offers: they have an entry, and may access the tenant.
pub(crate) async fn chosen_actors<U: PanelUser>(
    panel: &AnyPanel<U>,
    store: &dyn UserActivity<U>,
    members: &TenantMembers,
    keys: &[String],
) -> laravel::Result<Vec<schema::SelectOption>> {
    let mut chosen = Vec::new();
    for actor in store.actors(panel.rows_place().key()).await? {
        if keys.contains(&actor_key(&actor)?) && members.has(panel, &actor).await? {
            chosen.push(actor_option(panel, &actor)?);
        }
    }
    Ok(chosen)
}

fn actor_key<U: PanelUser>(actor: &U) -> laravel::Result<String> {
    Ok(super::key_text(&serde_json::to_value(actor.auth_id())?))
}

fn actor_option<U: PanelUser>(panel: &AnyPanel<U>, actor: &U) -> laravel::Result<schema::SelectOption> {
    let attributes = serde_json::to_value(actor)?;
    let shown = crate::http::middleware::panel_user(panel, actor, &attributes)?;
    Ok(schema::SelectOption::new(super::key_text(&shown.id), shown.name))
}

// `record_key` is the key that the query filters by, as a record's timeline links here, which the table then offers as
// its one choice.
pub(crate) async fn table<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    record_key: Option<&str>,
) -> laravel::Result<TableSpec> {
    let resources = listed(panel, user).await?;
    let pages = listed_pages(panel, user).await?;
    let mut events: Vec<(String, String)> = WRITES
        .iter()
        .map(|(event, _, key)| (*event, *key))
        .chain(SECURITY)
        .map(|(event, key)| (event.to_owned(), panel.trans(key, &[])))
        .collect();
    if resources
        .iter()
        .any(|resource| resource.schema().declared().table.reorderable)
    {
        events.push((REORDER.to_owned(), panel.trans("activity.event.reorder", &[])));
    }
    let mut actions = Vec::new();
    for resource in &resources {
        let schema = resource.schema().declared();
        let items = [
            &schema.table.record_actions,
            &schema.table.toolbar_actions,
            &schema.table.header_actions,
        ];
        let items = items.into_iter().flatten().flat_map(schema::ActionItem::actions);
        actions.extend(items.map(|action| RunLabel::of(action.clone())));
        actions.extend(timeline::form_action_labels(resource.schema().form_actions()));
    }
    actions.extend(pages.iter().flat_map(|page| page.action_labels()));
    actions.extend(panel.own_action_labels());
    for (name, label) in actions {
        if !events.iter().any(|(event, _)| *event == name) {
            let label = label.text(panel, &name);
            events.push((name, label));
        }
    }
    let trans = |key: &str| panel.trans(key, &[]);
    Ok(Table::new()
        .columns((
            TextColumn::new(ActivityRow::label)
                .label(trans("activity.column.event"))
                .card_title(),
            TextColumn::new(ActivityRow::record)
                .label(trans("activity.column.record"))
                .description(ActivityRow::record_kind)
                .searchable()
                .card_description(),
            TextColumn::new(ActivityRow::actor)
                .label(trans("activity.column.actor"))
                .wrap()
                .card_meta(),
            TextColumn::new(ActivityRow::created_at)
                .label(trans("activity.column.time"))
                .since()
                .card_meta(),
        ))
        .filters((
            SelectFilter::new(ActivityRow::user_id)
                .label(trans("activity.column.actor"))
                .multiple()
                .searches_server(),
            SelectFilter::new(ActivityRow::resource)
                .label(trans("activity.column.resource"))
                .options(labels(panel, &resources, &pages))
                .multiple(),
            SelectFilter::new(ActivityRow::event)
                .label(trans("activity.column.event"))
                .options(events)
                .multiple(),
            TernaryFilter::new(ActivityRow::logins)
                .label(trans("activity.logins.label"))
                .true_label(trans("activity.logins.only"))
                .false_label(trans("activity.logins.hidden"))
                .default(false),
            DateFilter::new(ActivityRow::created_at).label(trans("activity.column.time")),
        ))
        .filters(Vec::from_iter(record_key.map(|key| {
            SelectFilter::new(ActivityRow::record_key)
                .label(trans("activity.column.record"))
                .options([(key.to_owned(), key.to_owned())])
        })))
        .search_placeholder(panel.trans("activity.search", &[]))
        .empty_state_heading(panel.trans("activity.empty", &[]))
        .paginated([25, 50, 100])
        .into())
}

/// What the page calls each place that an entry may be about, by the name that the entry keeps of it.
pub(super) async fn place_labels<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
) -> laravel::Result<Vec<(String, String)>> {
    Ok(labels(
        panel,
        &listed(panel, user).await?,
        &listed_pages(panel, user).await?,
    ))
}

fn labels<U: PanelUser>(
    panel: &AnyPanel<U>,
    resources: &[&Arc<dyn Resource<U>>],
    pages: &[&Arc<dyn AnyPage<U>>],
) -> Vec<(String, String)> {
    let exports = panel
        .features
        .activity_log
        .as_ref()
        .is_some_and(|log| log.export.is_some());
    resources
        .iter()
        .map(|resource| {
            let schema = resource.schema().declared();
            (names::name_of(panel, &***resource), schema.navigation_label)
        })
        .chain(pages.iter().map(|page| (page.slug().to_owned(), page.title())))
        .chain(exports.then(|| (SLUG.to_owned(), panel.trans("activity.title", &[]))))
        .collect()
}

async fn listed<'a, U: PanelUser>(panel: &'a AnyPanel<U>, user: &U) -> laravel::Result<Vec<&'a Arc<dyn Resource<U>>>> {
    let mut listed = Vec::new();
    for resource in &panel.resources {
        if resource.activity_log().is_some() && resource.authorization().can_view_any(Some(user)).await? {
            listed.push(resource);
        }
    }
    Ok(listed)
}

async fn listed_pages<'a, U: PanelUser>(
    panel: &'a AnyPanel<U>,
    user: &U,
) -> laravel::Result<Vec<&'a Arc<dyn AnyPage<U>>>> {
    let mut listed = Vec::new();
    for page in &panel.pages {
        let has_entries = page.has_submit() || !page.action_labels().is_empty();
        // The home dashboard's actions are the panel's own.
        let is_listed = page.has_activity_log() && has_entries && !page.slug().is_empty();
        if is_listed && page.can_access(user).await? {
            listed.push(page);
        }
    }
    Ok(listed)
}

/// The URL of the panel's Activity page with the filters that it opens with, such as the entries of
/// one staff member, which their View page links to:
///
/// ```ignore
/// UrlAction::new("Activity").url_with(|member: &User| ActivityUrl::new().actor(member).url().ok())
/// ```
pub struct ActivityUrl<U: Authenticatable> {
    actors: Vec<U::Id>,
    record: Option<(String, String)>,
}

impl<U: Authenticatable> std::fmt::Debug for ActivityUrl<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ActivityUrl")
            .field("record", &self.record)
            .finish_non_exhaustive()
    }
}

impl<U: PanelUser> ActivityUrl<U> {
    /// The page, as it opens by default.
    pub fn new() -> Self {
        Self {
            actors: Vec::new(),
            record: None,
        }
    }

    /// Shows the entries of `user`, as the page's Actor filter does. Each call adds a user.
    pub fn actor(mut self, user: &U) -> Self {
        self.actors.push(user.auth_id());
        self
    }

    pub(crate) fn record(mut self, resource: &str, key: &str) -> Self {
        self.record = Some((resource.to_owned(), key.to_owned()));
        self
    }

    pub(crate) fn query(&self) -> laravel::Result<String> {
        let mut pairs = Vec::new();
        for actor in &self.actors {
            let key = super::key_text(&serde_json::to_value(actor)?);
            pairs.push(format!("filter[user_id][]={}", key_segment(&key)));
        }
        if let Some((resource, key)) = &self.record {
            pairs.push(format!("filter[resource][]={}", key_segment(resource)));
            pairs.push(format!("filter[record_key]={}", key_segment(key)));
        }
        Ok(pairs.join("&"))
    }

    /// The page's absolute URL, in the panel that the request's tenant, if any, is a tenant of.
    ///
    /// # Errors
    ///
    /// Fails when the panel has no Activity page.
    pub fn url(self) -> laravel::Result<String> {
        self.url_in::<Admin>()
    }

    /// The page's absolute URL in the panel `W`, as `ActivityUrl::new().actor(&member).url_in::<Write>()`.
    ///
    /// # Errors
    ///
    /// Fails when the panel `W` has no Activity page.
    pub fn url_in<W: PanelId>(self) -> laravel::Result<String> {
        let page = laravel::url::route(crate::http::routes::activity_page::<U, W>, route_params_in::<W>())?;
        let query = self.query()?;
        Ok(if query.is_empty() {
            page
        } else {
            format!("{page}?{query}")
        })
    }
}

impl<U: PanelUser> Default for ActivityUrl<U> {
    fn default() -> Self {
        Self::new()
    }
}

pub(crate) struct ActivitySource<U> {
    pub(crate) panel: Arc<AnyPanel<U>>,
    pub(crate) store: Arc<dyn UserActivity<U>>,
    pub(crate) members: TenantMembers,
}

impl<U: PanelUser> TableSource<U> for ActivitySource<U> {
    type Row = ActivityRow;

    const SORTABLE: &'static [&'static str] = &["id"];
    const SEARCHABLE: bool = true;
    const FILTERABLE: &'static [&'static str] = &["user_id", "resource", "event", "logins", "created_at", "record_key"];

    async fn records(&self, asked: &SourceQuery, user: &U) -> laravel::Result<SourcePage<ActivityRow>> {
        self.read(asked, user, None).await
    }
}

impl<U: PanelUser> ActivitySource<U> {
    /// The page that `asked` names of the entries that the user sees, of those older than the entry `before`.
    pub(super) async fn read(
        &self,
        asked: &SourceQuery,
        user: &U,
        before: Option<String>,
    ) -> laravel::Result<SourcePage<ActivityRow>> {
        let resources = listed(&self.panel, user).await?;
        let pages = listed_pages(&self.panel, user).await?;
        let mut query = ActivityQuery {
            panel: self.panel.rows_place().key().to_owned(),
            resources: resources
                .iter()
                .map(|resource| names::name_of(&self.panel, &***resource))
                .chain(pages.iter().map(|page| page.slug().to_owned()))
                .chain([SLUG.to_owned()])
                .collect(),
            without_record: true,
            tenant: crate::tenancy::current_key(),
            shared_resources: crate::tenancy::shared_resources(&self.panel),
            search: asked.search.clone(),
            limit: CHUNK,
            before,
            ..ActivityQuery::default()
        };
        let record_key = asked.filters.get("record_key").and_then(FilterValue::as_str);
        let table = table(&self.panel, user, record_key).await?;
        for constraint in table.constraints(None, &asked.filters) {
            narrow(&mut query, constraint);
        }
        if query.record_key.is_some() || query.search.is_some() {
            query.without_record = false;
        }
        if !query.actors.is_empty() {
            let chosen = chosen_actors(&self.panel, &*self.store, &self.members, &query.actors).await?;
            if chosen.is_empty() {
                return Ok(SourcePage::new(Vec::new()));
            }
            query.actors = chosen.into_iter().map(|actor| actor.value).collect();
        }

        let mut narrowings: BTreeMap<String, Narrowing<'_>> = BTreeMap::new();
        let (mut skipped, mut rows, mut kept) = (0, Vec::new(), Vec::new());
        loop {
            let chunk = self.store.list(&query).await?;
            let is_last = (chunk.len() as u64) < CHUNK;
            query.before = chunk.last().map(|entry| entry.id.clone());
            let reach = reach(&self.panel, &resources, user, &chunk).await?;
            for (mut entry, reach) in chunk.into_iter().zip(reach) {
                let is_shown = match &entry.actor {
                    // A login belongs to no tenant, but its user may access some.
                    Some(actor) if entry.resource.is_none() && entry.tenant.is_none() => {
                        self.members.has(&self.panel, actor).await?
                    }
                    _ => is_shown(&entry, reach.as_ref(), query.tenant.as_deref()),
                };
                if !is_shown {
                    continue;
                }
                let place = entry.resource.clone().filter(|_| !timeline::is_security(&entry));
                let resource = resources
                    .iter()
                    .find(|resource| Some(names::name_of(&self.panel, &****resource)) == place);
                let page = pages.iter().find(|page| Some(page.slug()) == place.as_deref());
                if place.is_some() && resource.is_none() && page.is_none() {
                    continue;
                }
                // The profile page shows its viewer their own account alone.
                if page.is_some_and(|page| self.panel.is_profile(page.page_type()))
                    && !entry
                        .actor
                        .as_ref()
                        .is_some_and(|actor| actor.auth_id() == user.auth_id())
                {
                    entry.changes.clear();
                }
                let url = match (resource, &reach) {
                    (
                        Some(resource),
                        Some(ActivityReach::Viewable {
                            route_key: Some(route_key),
                            ..
                        }),
                    ) if resource.identity().parent_model().is_none() => {
                        let slug = resource.identity().slug();
                        Some(self.panel.url(&format!("/{slug}/{}", key_segment(route_key))))
                    }
                    _ => None,
                };
                if let Some(slug) = &place
                    && !narrowings.contains_key(slug)
                {
                    let narrowing = match (resource, page) {
                        (Some(resource), _) => Some(Narrowing::of(&self.panel, &***resource, user).await?),
                        (None, Some(page)) => Some(page.narrowing(user).await?),
                        (None, None) => None,
                    };
                    narrowings.extend(narrowing.map(|narrowing| (slug.clone(), narrowing)));
                }
                let narrowing = place.as_ref().and_then(|slug| narrowings.get(slug));
                let title = narrowing
                    .filter(|narrowing| narrowing.shows_titles())
                    .and(entry.record_title.take());
                // The store finds a title that the viewer may not see, which a match would tell them.
                if asked.search.is_some() && title.is_none() && entry.record_key != asked.search {
                    continue;
                }
                if skipped < asked.offset() {
                    skipped += 1;
                    continue;
                }
                let opened = match &reach {
                    Some(ActivityReach::Viewable { pages, .. }) => pages.as_slice(),
                    _ => &[],
                };
                kept.push((place, entry.tenant.clone(), entry.changes.clone()));
                rows.push(row(&self.panel, entry, title, narrowing, opened, url)?);
                if rows.len() as u64 >= asked.per_page {
                    name(&self.panel, user, &narrowings, &kept, &mut rows).await?;
                    return Ok(SourcePage::new(rows));
                }
            }
            if is_last {
                name(&self.panel, user, &narrowings, &kept, &mut rows).await?;
                return Ok(SourcePage::new(rows));
            }
        }
    }
}

// The policy says who sees the entries of a record. It can't for one that is gone, nor for an entry of no record, so
// under a tenant the page keeps only its own tenant's.
fn is_shown<U>(entry: &StoredActivity<U>, reach: Option<&ActivityReach>, tenant: Option<&str>) -> bool {
    let is_under = tenant.is_none_or(|tenant| entry.tenant.as_deref() == Some(tenant));
    match reach {
        Some(ActivityReach::Hidden) => false,
        Some(ActivityReach::Viewable { .. }) => true,
        Some(ActivityReach::Gone) | None => is_under,
    }
}

fn narrow(query: &mut ActivityQuery, constraint: Constraint) {
    let texts = |values: Vec<Value>| values.iter().map(super::key_text).collect::<Vec<_>>();
    let (column, values) = match constraint {
        Constraint::Equals(column, value) => (column, vec![value]),
        Constraint::In(column, values) => (column, values),
        Constraint::Gte(_, from) => {
            query.from = Some(super::key_text(&from));
            return;
        }
        Constraint::Lte(_, until) => {
            query.until = Some(super::key_text(&until));
            return;
        }
        Constraint::Between(_, from, until) => {
            query.from = Some(super::key_text(&from));
            query.until = Some(super::key_text(&until));
            return;
        }
        _ => return,
    };
    match column {
        "user_id" => query.actors = texts(values),
        "event" => keep_events(query, &texts(values)),
        "logins" if values == [Value::Bool(true)] => keep_events(query, &LOGINS.map(str::to_owned)),
        "logins" => query.without_events = LOGINS.map(str::to_owned).into(),
        "record_key" => query.record_key = texts(values).pop(),
        "resource" => {
            let chosen = texts(values);
            query.resources.retain(|slug| chosen.contains(slug));
            query.without_record = false;
        }
        _ => {}
    }
}

fn keep_events(query: &mut ActivityQuery, events: &[String]) {
    if query.events.is_empty() {
        query.events = events.to_vec();
        return;
    }
    query.events.retain(|event| events.contains(event));
    if query.events.is_empty() {
        query.resources.clear();
        query.without_record = false;
    }
}

async fn reach<U: PanelUser>(
    panel: &AnyPanel<U>,
    resources: &[&Arc<dyn Resource<U>>],
    user: &U,
    chunk: &[StoredActivity<U>],
) -> laravel::Result<Vec<Option<ActivityReach>>> {
    let mut keys: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for entry in chunk {
        if let (Some(resource), Some(key)) = (&entry.resource, &entry.record_key) {
            let keys = keys.entry(resource).or_default();
            if !keys.contains(key) {
                keys.push(key.clone());
            }
        }
    }
    let mut reached: BTreeMap<(&str, String), ActivityReach> = BTreeMap::new();
    for (slug, keys) in keys {
        let Some((resource, log)) = resources
            .iter()
            .find(|resource| names::name_of(panel, &****resource) == slug)
            .and_then(|resource| Some((resource, resource.activity_log()?)))
        else {
            continue;
        };
        let parent = panel.parent_of(&***resource).map(|parent| &**parent);
        for (key, reach) in keys.iter().zip(log.activity_reach(user, &keys, parent).await?) {
            reached.insert((slug, key.clone()), reach);
        }
    }
    Ok(chunk
        .iter()
        .map(|entry| match (&entry.resource, &entry.record_key) {
            (Some(resource), Some(key)) => Some(
                reached
                    .get(&(resource.as_str(), key.clone()))
                    .cloned()
                    .unwrap_or(ActivityReach::Hidden),
            ),
            _ => None,
        })
        .collect())
}

// Gives `rows` the titles of the records that their changes name, the rows of each resource and page together. `kept`
// holds the place, the tenant and the changes of each row's entry.
async fn name<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    narrowings: &BTreeMap<String, Narrowing<'_>>,
    kept: &[(Option<String>, Option<String>, Vec<FieldChange>)],
    rows: &mut [ActivityRow],
) -> laravel::Result<()> {
    for (slug, narrowing) in narrowings {
        let mut entries: Vec<_> = kept
            .iter()
            .zip(rows.iter_mut())
            .filter(|((place, ..), _)| place.as_ref() == Some(slug))
            .map(|((_, tenant, changes), row)| items::Shown {
                stored: changes,
                tenant: tenant.as_deref(),
                changes: &mut row.entry.changes,
            })
            .collect();
        narrowing.name(panel, user, &mut entries).await?;
    }
    Ok(())
}

fn row<U: PanelUser>(
    panel: &AnyPanel<U>,
    entry: StoredActivity<U>,
    title: Option<String>,
    narrowing: Option<&Narrowing<'_>>,
    opened: &[String],
    url: Option<String>,
) -> laravel::Result<ActivityRow> {
    let entry = timeline::entry(panel, entry, narrowing, opened, url)?;
    let kind = narrowing.map(|narrowing| Str::upper_first(narrowing.model_label.as_str()));
    let (record, record_kind) = match title.or_else(|| entry.record_key.clone()) {
        Some(record) => (Some(record), kind),
        None => (kind, None),
    };
    Ok(ActivityRow {
        id: entry.id.clone(),
        created_at: entry.created_at.clone(),
        actor: timeline::actor_name(panel, &entry),
        user_id: entry.actor.as_ref().map(|actor| super::key_text(&actor.id)),
        resource: entry.resource.clone(),
        record,
        record_kind,
        record_key: entry.record_key.clone(),
        event: entry.event.clone(),
        label: match entry.batch_size {
            Some(count @ 2..) => panel
                .trans_choice("activity.with_others", count as usize - 1)
                .replace(":label", &entry.label),
            _ => entry.label.clone(),
        },
        entry,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn entry(tenant: Option<&str>) -> StoredActivity<()> {
        StoredActivity {
            id: "01K7XRWX0E4CMFRGZ8F5T0XFJN".into(),
            actor: None,
            origin: crate::events::Origin::Panel,
            impersonator: None,
            resource: Some("posts".into()),
            record_key: Some("7".into()),
            record_title: None,
            event: "deleted".into(),
            batch: None,
            batch_size: None,
            tenant: tenant.map(str::to_owned),
            changes: Vec::new(),
            restored_from: None,
            created_at: "2026-12-09T09:00:00Z".into(),
        }
    }

    #[test]
    fn what_no_policy_decides_shows_under_its_own_tenant_alone() {
        let gone = ActivityReach::Gone;
        let shown =
            |entry: &StoredActivity<()>, tenant| [Some(&gone), None].map(|reach| is_shown(entry, reach, tenant));
        assert_eq!(shown(&entry(Some("forge")), Some("forge")), [true; 2]);
        assert_eq!(shown(&entry(Some("anvil")), Some("forge")), [false; 2]);
        assert_eq!(shown(&entry(None), Some("forge")), [false; 2]);
        assert_eq!(shown(&entry(Some("anvil")), None), [true; 2]);
        assert_eq!(shown(&entry(None), None), [true; 2]);

        let login = |tenant| StoredActivity {
            resource: None,
            record_key: None,
            ..entry(tenant)
        };
        assert!(is_shown(&login(None), None, None));
        assert!(!is_shown(&login(None), None, Some("forge")));
        assert!(!is_shown(&login(Some("anvil")), None, Some("forge")));
        let viewable = ActivityReach::Viewable {
            route_key: None,
            pages: Vec::new(),
        };
        assert!(is_shown(&entry(Some("anvil")), Some(&viewable), Some("forge")));
        assert!(!is_shown(
            &entry(Some("forge")),
            Some(&ActivityReach::Hidden),
            Some("forge")
        ));
    }

    #[derive(Clone, Serialize)]
    struct Member(&'static str);

    impl Authenticatable for Member {
        type Id = String;

        fn auth_id(&self) -> String {
            self.0.to_owned()
        }

        fn auth_password(&self) -> Option<&laravel::hash::PasswordHash> {
            None
        }

        fn remember_token(&self) -> Option<&str> {
            None
        }
    }

    #[test]
    fn the_url_presets_the_filters_with_their_brackets_as_they_are() {
        let url = ActivityUrl::new().actor(&Member("01J9 Z")).actor(&Member("7"));
        assert_eq!(url.query().unwrap(), "filter[user_id][]=01J9%20Z&filter[user_id][]=7");
        let url = ActivityUrl::<Member>::new().record("posts", "a b/c");
        assert_eq!(
            url.query().unwrap(),
            "filter[resource][]=posts&filter[record_key]=a%20b%2Fc"
        );
        assert_eq!(ActivityUrl::<Member>::new().query().unwrap(), "");
    }

    #[test]
    fn the_filters_narrow_the_query() {
        let mut query = ActivityQuery {
            resources: vec!["posts".into(), "users".into()],
            without_record: true,
            ..ActivityQuery::default()
        };
        narrow(&mut query, Constraint::In("resource", vec![json!("posts")]));
        narrow(&mut query, Constraint::In("user_id", vec![json!("7")]));
        narrow(&mut query, Constraint::Equals("event", json!("publish")));
        narrow(
            &mut query,
            Constraint::Between(
                "created_at",
                json!("2026-12-01T00:00:00Z"),
                json!("2026-12-08T00:00:00Z"),
            ),
        );
        narrow(&mut query, Constraint::Equals("logins", json!(false)));
        narrow(&mut query, Constraint::Equals("record_key", json!("42")));
        assert_eq!(query.without_events, LOGINS);
        assert_eq!(query.record_key.as_deref(), Some("42"));
        assert_eq!(query.resources, ["posts"]);
        assert!(!query.without_record);
        assert_eq!(query.actors, ["7"]);
        assert_eq!(query.events, ["publish"]);
        assert_eq!(query.from.as_deref(), Some("2026-12-01T00:00:00Z"));
        assert_eq!(query.until.as_deref(), Some("2026-12-08T00:00:00Z"));
    }

    #[test]
    fn the_logins_alone_are_no_other_events() {
        let every = || ActivityQuery {
            resources: vec!["posts".into()],
            without_record: true,
            ..ActivityQuery::default()
        };
        let mut query = every();
        narrow(&mut query, Constraint::Equals("logins", json!(true)));
        assert_eq!(query.events, LOGINS);
        for event in ["logged_out", "publish"] {
            let mut query = every();
            narrow(&mut query, Constraint::In("event", vec![json!(event)]));
            narrow(&mut query, Constraint::Equals("logins", json!(true)));
            let is_login = event == "logged_out";
            assert_eq!(query.events, if is_login { vec![event] } else { Vec::new() });
            assert_eq!(query.without_record, is_login);
        }
    }
}
