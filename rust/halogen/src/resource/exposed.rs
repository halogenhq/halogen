// The entry points of both the MCP server and the HTTP API, so that neither has a second implementation of the
// policies, the projection or the hooks (D47).

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use laravel::queue::BatchId;
use laravel::task;
use laravel::validation::InvalidInput;
use schemars::Schema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::{
    Exposure, Narrowing, RecordAbility, RunsOn, SavedRecord, SchemaAnswer, TableAnswer, TableQuery, Update, UserTable,
    index_attributes, view_attributes,
};
use crate::action::{
    ActionName, ActionResult, ActionsSpec, BulkActionsSpec, BulkOutcome, DeleteAction, MAX_QUEUED_RECORDS, QueuedRun,
    Selection, version_text,
};
use crate::broadcast::gathered;
use crate::entries::infolist::InfolistSpec;
use crate::events::FieldChange;
use crate::form::{FieldAccess, FormSpec, Operation, json_schema};
use crate::http::precognition;
use crate::panel::AnyPanel;
use crate::resource::pages::refuse_read_only;
use crate::resource::withheld::Withheld;
use crate::resource::{Write, WriteKind};
use crate::schema::props::{ColumnSummaries, RecordGroup, TableSummaries};
use crate::schema::{RECORD_TITLE, TableGroup};
use crate::table::spec::TableSpec;
use crate::table::{FilterValue, PaginationMode};
use crate::{PanelUser, Resource, ResourcePage};

/// The most records that one page of a client's list holds, whatever the table's page sizes.
pub const MAX_PER_PAGE: u64 = 50;

const CURSOR_LIFETIME_SECONDS: i64 = 3_600;

const SEARCH_BUDGET: Duration = Duration::from_secs(2);
const SEARCH_CONCURRENCY: usize = 4;

const MAX_SEARCH_LENGTH: usize = 1_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Interface {
    Ai,
    Api,
}

impl Interface {
    pub(crate) fn exposure<U>(self, resource: &dyn Resource<U>) -> &Exposure {
        match self {
            Self::Ai => resource.schema().ai_access(),
            Self::Api => resource.schema().api_access(),
        }
    }

    // A model reads a label best, where a script compares the value alone.
    const fn labels_values(self) -> bool {
        matches!(self, Self::Ai)
    }
}

/// A resource as a client outside the panel's pages reads and writes it, for one user through one
/// interface, which [`ResourceSchema::exposed_schema`](crate::resource::ResourceSchema::exposed_schema) builds
/// from the typed form, table and actions. Every JSON Schema is 2020-12, inline.
#[derive(Debug, Clone, PartialEq)]
pub struct ExposedSchema {
    /// The form's fields that the user may see, but those that the interface keeps out.
    pub fields: Vec<ExposedField>,
    /// The JSON Schema of the list's filters, by name.
    pub filters: Value,
    /// What the list may be sorted by.
    pub sorts: Vec<&'static str>,
    /// What the list may be grouped by.
    pub groups: Vec<TableGroup>,
    /// Whether the list searches its records.
    pub is_searchable: bool,
    /// The columns that the list's search looks in.
    pub search_columns: Vec<&'static str>,
    /// The JSON Schema of what a create takes.
    pub create: Value,
    /// The fields that a create requires and a client can't fill: uploads, and fields that the
    /// interface keeps out. A create isn't open while any is.
    pub create_requires: Vec<&'static str>,
    /// The JSON Schema of what an update takes, every field optional.
    pub update: Value,
    /// The actions and bulk actions that the interface opens.
    pub actions: Vec<ExposedAction>,
    /// The page sizes that the list offers.
    pub page_sizes: Vec<u64>,
    /// The page size that the list reads when a client asks for none.
    pub default_page_size: u64,
    /// How the list pages its records.
    pub pagination: PaginationMode,
    /// The most records that the list counts, when it counts up to a limit (D42).
    pub count_limit: Option<u64>,
}

/// A field of an [`ExposedSchema`].
#[derive(Debug, Clone, PartialEq)]
pub struct ExposedField {
    /// The field's name, its column's.
    pub name: &'static str,
    /// The field's label in the request's locale.
    pub label: String,
    /// The JSON Schema of its value, with its options as titled constants.
    pub schema: Value,
}

/// An action of an [`ExposedSchema`].
#[derive(Debug, Clone, PartialEq)]
pub struct ExposedAction {
    /// The action's wire name.
    pub name: String,
    /// The action's label in the request's locale.
    pub label: String,
    /// What it runs on.
    pub target: ActionTarget,
    /// Whether it changes what can't be changed back, which a client confirms with the user first.
    pub is_destructive: bool,
    /// Whether the panel asks the user before it runs.
    pub requires_confirmation: bool,
    /// Whether the panel asks for the user's password before it runs, which no client outside the
    /// panel's pages can give.
    pub requires_password_confirmation: bool,
    /// Whether a run carries the version of each record as the client read it.
    pub requires_version: bool,
    /// Whether it runs on the queue.
    pub is_queued: bool,
    /// The JSON Schema of its input, or none for an action that opens a URL.
    pub input: Option<Value>,
}

impl ExposedSchema {
    /// The schema of a resource without its version check, whose reads give no version for a run to carry.
    pub(crate) fn without_versions(mut self) -> Self {
        for action in &mut self.actions {
            action.requires_version = false;
        }
        self
    }
}

impl ExposedAction {
    pub(crate) fn of(
        definition: crate::schema::Action,
        target: ActionTarget,
        is_destructive: bool,
        input: Option<Value>,
    ) -> Self {
        Self {
            name: definition.name,
            label: definition.label,
            target,
            is_destructive,
            requires_confirmation: definition.requires_confirmation,
            requires_password_confirmation: definition.requires_password_confirmation,
            requires_version: definition.requires_version,
            is_queued: definition.queued,
            input,
        }
    }

    /// Whether the user confirms a client's run first: a destructive action's, and one that the
    /// panel asks the user about.
    pub fn needs_confirmation(&self) -> bool {
        self.is_destructive || self.requires_confirmation
    }
}

/// What an [`ExposedAction`] runs on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionTarget {
    /// One record.
    Record,
    /// The resource as a whole, on no record.
    Resource,
    /// The records of a selection, as a bulk action.
    Records,
}

impl ActionTarget {
    /// The target's wire name: `record`, `resource` or `records`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Record => "record",
            Self::Resource => "resource",
            Self::Records => "records",
        }
    }
}

/// The action lists of a resource that [`exposed_schema`] finds the opened actions in: those of its
/// rows and its pages' headers, and its table's toolbar.
#[derive(Debug)]
pub struct ExposedActions<'a, U> {
    /// The rows' actions and the pages' headers'.
    pub records: &'a [&'a ActionsSpec<U>],
    /// The table's toolbar, with its bulk actions.
    pub toolbar: &'a BulkActionsSpec<U>,
}

/// A record that [`ResourceGlobalSearch::search_records`](crate::resource::ResourceGlobalSearch::search_records)
/// finds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundRecord {
    /// The record's route key.
    pub key: String,
    /// The record's title, as the global search shows it.
    pub title: String,
    /// The details that the global search shows under the title, by label.
    pub details: Vec<(String, String)>,
}

/// The [`ExposedSchema`] of a resource, for `user` through an interface that opens `exposure`, which
/// the code that `#[halogen::resource]` generates calls with its form, what the user may do with its
/// fields, the table as they see it and its action lists.
///
/// # Errors
///
/// Fails when an action's input can't be checked.
pub async fn exposed_schema<U: Clone + Send + Sync + 'static>(
    form: &FormSpec,
    access: &FieldAccess,
    table: &UserTable,
    actions: ExposedActions<'_, U>,
    user: &U,
    exposure: &Exposure,
) -> laravel::Result<ExposedSchema> {
    let excluded = exposure.excluded_fields();
    let table = table.without(excluded);
    let fields = form
        .fields()
        .filter(|field| {
            !access.is_hidden(field.name()) && !excluded.contains(&field.name()) && !field.is_current_password()
        })
        .map(|field| ExposedField {
            name: field.name(),
            label: field.label(),
            schema: field.json_schema_for(Operation::Edit, access).to_value(),
        })
        .collect();
    let mut create_requires = form.required_uploads(Operation::Create, access);
    let create = write_schema(
        form.json_schema(Operation::Create, access).to_value(),
        excluded,
        &mut create_requires,
    );
    let update = write_schema(
        form.json_schema(Operation::Edit, access).to_value(),
        excluded,
        &mut Vec::new(),
    );
    let update = without_required(update);
    let search_columns = table.searchable_columns();
    Ok(ExposedSchema {
        fields,
        filters: table.filters_json_schema().to_value(),
        sorts: table.sort_names(),
        groups: table.groups_schema(),
        is_searchable: table.has_search_callback() || !search_columns.is_empty(),
        search_columns,
        create,
        create_requires,
        update,
        actions: exposed_actions(&actions, user, exposure).await?,
        page_sizes: table.pagination_page_options(),
        default_page_size: table.default_per_page(),
        pagination: table.pagination_mode(),
        count_limit: table.counts_up_to(),
    })
}

fn write_schema(mut schema: Value, excluded: &[&'static str], requires: &mut Vec<&'static str>) -> Value {
    if let Some(properties) = schema.get_mut("properties").and_then(Value::as_object_mut) {
        properties.retain(|name, _| !excluded.contains(&name.as_str()));
    }
    if let Some(required) = schema.get_mut("required").and_then(Value::as_array_mut) {
        required.retain(|name| {
            let Some(&column) = excluded.iter().find(|column| name.as_str() == Some(**column)) else {
                return true;
            };
            requires.push(column);
            false
        });
    }
    schema
}

pub(crate) fn without_required(mut schema: Value) -> Value {
    if let Some(object) = schema.as_object_mut() {
        object.remove("required");
    }
    schema
}

async fn exposed_actions<U: Clone + Send + Sync + 'static>(
    actions: &ExposedActions<'_, U>,
    user: &U,
    exposure: &Exposure,
) -> laravel::Result<Vec<ExposedAction>> {
    let mut exposed = Vec::new();
    for &name in exposure.actions() {
        if let Some(action) = actions.records.iter().find_map(|list| list.find(name).ok()) {
            let input = action.input_json_schema(user).await?.map(schemars::Schema::to_value);
            exposed.push(ExposedAction::of(
                action.localized_schema(),
                ActionTarget::Record,
                action.is_destructive(),
                input,
            ));
            continue;
        }
        let record_less = actions
            .records
            .iter()
            .find_map(|list| list.find_record_less(name).ok())
            .or_else(|| actions.toolbar.find_record_less(name).ok());
        if let Some(action) = record_less {
            let input = action.input_json_schema(user).await?.map(schemars::Schema::to_value);
            exposed.push(ExposedAction::of(
                action.localized_schema(),
                ActionTarget::Resource,
                action.is_destructive(),
                input,
            ));
        }
    }
    for &name in exposure.bulk_actions() {
        if let Ok(action) = actions.toolbar.find(name) {
            let input = Some(action.input_json_schema(user).await?.to_value());
            exposed.push(ExposedAction::of(
                action.localized_schema(),
                ActionTarget::Records,
                action.is_destructive(),
                input,
            ));
        }
    }
    Ok(exposed)
}

pub(crate) struct Exposed<'a, U> {
    panel: &'a AnyPanel<U>,
    user: &'a U,
    resource: &'a dyn Resource<U>,
    interface: Interface,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct ListRequest {
    pub(crate) read: Option<String>,
    pub(crate) search: Option<String>,
    pub(crate) filters: Map<String, Value>,
    pub(crate) sort: Option<String>,
    pub(crate) group: Option<String>,
    pub(crate) summaries: bool,
    pub(crate) per_page: Option<u64>,
    pub(crate) cursor: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ExposedRecords {
    pub(crate) page: Value,
    pub(crate) groups: Option<Vec<RecordGroup>>,
    pub(crate) summaries: Option<TableSummaries>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ExposedPage {
    pub(crate) rows: Vec<Value>,
    pub(crate) count: Option<u64>,
    pub(crate) is_count_capped: bool,
    pub(crate) next: Option<String>,
    pub(crate) groups: Option<Value>,
    pub(crate) summaries: Option<Value>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ExposedRecord {
    pub(crate) key: String,
    pub(crate) title: Option<String>,
    pub(crate) attributes: Map<String, Value>,
    pub(crate) version: Option<Value>,
    pub(crate) related: Vec<RelatedRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RelatedRecord {
    pub(crate) field: &'static str,
    pub(crate) resource: String,
    pub(crate) key: String,
}

#[derive(Debug, Clone, PartialEq)]
#[expect(
    clippy::large_enum_variant,
    reason = "an update's result lives only until the tool that asked for it answers"
)]
pub(crate) enum Updated {
    Saved(SavedRecord),
    Stale { values: Map<String, Value>, version: Value },
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum RunOn {
    Record {
        key: String,
        version: Option<String>,
    },
    Resource,
    Records {
        selection: ClientSelection,
        versions: BTreeMap<String, String>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ClientSelection {
    Keys(Vec<String>),
    All {
        read: Option<String>,
        search: Option<String>,
        filters: Map<String, Value>,
        except: Vec<String>,
    },
}

#[derive(Debug)]
pub(crate) enum Ran {
    Result(ActionResult),
    Outcome(BulkOutcome),
    Queued {
        batch: BatchId,
        label: String,
        records: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FoundRecords {
    pub(crate) resource: String,
    pub(crate) records: Vec<FoundRecord>,
}

#[derive(Serialize, Deserialize)]
struct Cursor {
    panel: String,
    user: Value,
    resource: String,
    lens: Option<String>,
    query: TableQuery,
    expires: i64,
}

impl<'a, U: PanelUser> Exposed<'a, U> {
    pub(crate) fn new(
        panel: &'a AnyPanel<U>,
        user: &'a U,
        resource: &'a dyn Resource<U>,
        interface: Interface,
    ) -> Self {
        Self {
            panel,
            user,
            resource,
            interface,
        }
    }

    fn exposure(&self) -> &'a Exposure {
        self.interface.exposure(self.resource)
    }

    pub(crate) async fn schema(&self) -> laravel::Result<ExposedSchema> {
        self.resource.schema().exposed_schema(self.user, self.exposure()).await
    }

    // Takes the name of a lens out of `read`, since none of the resource's tabs are the lens's.
    fn lens(&self, read: &mut Option<String>) -> Option<Arc<dyn Resource<U>>> {
        let lens = read.as_deref().and_then(|name| self.resource.lens(name))?;
        *read = None;
        Some(lens)
    }

    fn over<'b>(&'b self, lens: Option<&'b Arc<dyn Resource<U>>>) -> Exposed<'b, U> {
        let resource = lens.map_or(self.resource, |lens| &**lens);
        Exposed::new(self.panel, self.user, resource, self.interface)
    }

    pub(crate) async fn list(&self, mut request: ListRequest) -> laravel::Result<ExposedPage> {
        let Some(cursor) = request.cursor.take() else {
            let lens = self.lens(&mut request.read);
            let list = self.over(lens.as_ref());
            let (schema, summaries) = (list.schema().await?, request.summaries);
            let query = client_query(&schema, &list.resource.schema().declared().table, request)?;
            return list.read_page(schema, query, summaries).await;
        };
        let asks = request.search.is_some()
            || request.read.is_some()
            || !request.filters.is_empty()
            || request.sort.is_some()
            || request.group.is_some()
            || request.per_page.is_some();
        if asks {
            return Err(InvalidInput::new()
                .with("cursor", "A cursor reads on the list it came from: send it alone.")
                .into());
        }
        let mut cursor = self.read_cursor(&cursor)?;
        let lens = self.lens(&mut cursor.lens);
        let list = self.over(lens.as_ref());
        list.read_page(list.schema().await?, cursor.query, request.summaries)
            .await
    }

    async fn read_page(
        &self,
        schema: ExposedSchema,
        query: TableQuery,
        summaries: bool,
    ) -> laravel::Result<ExposedPage> {
        let kept_out = self.kept_out();
        let narrowing = Narrowing::of_client(self.interface, kept_out.fields.to_vec(), MAX_PER_PAGE);
        let narrowing = if summaries { narrowing.summarizing() } else { narrowing };
        let index = self
            .resource
            .reads()
            .index(Some(self.user), query.clone(), narrowing)
            .await?;
        let summaries = if summaries {
            self.summaries(query.clone(), index.page_summaries).await?
        } else {
            None
        };
        let declared = with_every_column(self.resource);
        let labels = column_labels(&declared.table);
        let rows = index
            .records
            .get("data")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .map(|row| {
                let mut row = row.as_object().cloned().unwrap_or_default();
                let key = row
                    .get(&declared.record_route_key_name)
                    .and_then(text)
                    .unwrap_or_default();
                let computed = row.remove(RECORD_TITLE).filter(|_| kept_out.is_empty());
                let title = computed.or_else(|| {
                    let attribute = declared.record_title_attribute.as_deref()?;
                    row.get(attribute).filter(|_| !kept_out.holds(attribute)).cloned()
                });
                let title = title.as_ref().and_then(text);
                let attributes = shaped(row, &kept_out, &labels);
                serde_json::json!({ "key": key, "title": title, "attributes": attributes })
            })
            .collect();
        let total = index.records.get("total").and_then(Value::as_u64);
        let (count, is_count_capped) = match (schema.pagination, total, schema.count_limit) {
            // Past its limit, the count tells only that more records match than the limit (D42).
            (PaginationMode::Default, Some(total), Some(limit)) if total > limit => (Some(limit), true),
            (PaginationMode::Default, total, _) => (total, false),
            _ => (None, false),
        };
        let next = self
            .next_query(&index.records, query)
            .map(|query| self.cursor(query))
            .transpose()?;
        let groups = index.groups.map(serde_json::to_value).transpose()?;
        Ok(ExposedPage {
            rows,
            count,
            is_count_capped,
            next,
            groups,
            summaries: summaries.map(serde_json::to_value).transpose()?,
        })
    }

    pub(crate) async fn page(&self, mut request: ListRequest, page: Option<u64>) -> laravel::Result<ExposedRecords> {
        let lens = self.lens(&mut request.read);
        let list = self.over(lens.as_ref());
        let schema = list.schema().await?;
        let (summaries, cursor) = (request.summaries, request.cursor.clone());
        let declared = list.resource.schema().declared();
        let mut query = client_query(&schema, &declared.table, request)?;
        (query.page, query.cursor) = (page, cursor);
        let kept_out = self.kept_out();
        let narrowing = Narrowing::of_client(self.interface, kept_out.fields.to_vec(), MAX_PER_PAGE);
        let narrowing = if summaries { narrowing.summarizing() } else { narrowing };
        let index = list
            .resource
            .reads()
            .index(Some(self.user), query.clone(), narrowing)
            .await?;
        let summaries = if summaries {
            list.summaries(query, index.page_summaries).await?
        } else {
            None
        };
        let mut records = index.records;
        if let Some(Value::Array(rows)) = records.get_mut("data") {
            let listed: Vec<Map<String, Value>> = rows
                .drain(..)
                .map(|row| match row {
                    Value::Object(row) => row,
                    _ => Map::new(),
                })
                .collect();
            *rows = match self.exposure().representation {
                Some(_) => {
                    let withheld = self.withheld().await?;
                    let keys: Vec<String> = listed
                        .iter()
                        .filter_map(|row| row.get(&declared.record_route_key_name).and_then(text))
                        .collect();
                    let mut represented = self.represented(&keys, &withheld).await?;
                    // A record that the user may list but not view is left out of the page.
                    keys.iter()
                        .filter_map(|key| represented.remove(key))
                        .map(|value| Value::Object(shaped(value, &kept_out, &Map::new())))
                        .collect()
                }
                None => listed
                    .into_iter()
                    .map(|row| Value::Object(shaped(row, &kept_out, &Map::new())))
                    .collect(),
            };
        }
        Ok(ExposedRecords {
            page: records,
            groups: index.groups,
            summaries,
        })
    }

    async fn summaries(
        &self,
        query: TableQuery,
        page: Option<ColumnSummaries>,
    ) -> laravel::Result<Option<TableSummaries>> {
        let withheld = self.exposure().excluded_fields().to_vec();
        let all = self
            .resource
            .reads()
            .summaries(Some(self.user), query, withheld)
            .await?;
        Ok(all.map(|all| TableSummaries { page, all }))
    }

    // The page's records are read in one query, by their keys, rather than one each.
    async fn represented(
        &self,
        keys: &[String],
        withheld: &Withheld,
    ) -> laravel::Result<BTreeMap<String, Map<String, Value>>> {
        let records = self.resource.authorization().viewable(self.user, keys).await?;
        // A `visible_with` may read what the View page loads with its record, which the host's type never sees here.
        let infolist = self.resource.schema().infolist();
        let viewed = if infolist.is_some_and(InfolistSpec::has_record_checks) {
            let entries = self.panel.entry_resources(self.resource);
            let reads = self.resource.reads();
            let viewed = reads.viewed_records(self.user, keys, &entries).await?;
            viewed.filter(|viewed| viewed.is_complete)
        } else {
            None
        };
        let mut represented = BTreeMap::new();
        for (key, record) in records {
            let viewed = viewed.as_ref().and_then(|viewed| viewed.records.get(&key));
            if let Some(value) = self.representation_of(&record, viewed, withheld)? {
                represented.insert(key, value);
            }
        }
        Ok(represented)
    }

    // The host's type serializes the record whole, so what the panel hides of it leaves it here: what a `visible_with`
    // refuses, and what one may refuse where no record can answer it. `viewed` is the record as the View page reads it.
    // A row's expansion reads no more than the record, and a lens's, what the lens's query loads.
    fn representation_of(
        &self,
        record: &crate::ErasedRecord<'_>,
        viewed: Option<&crate::ErasedRecord<'_>>,
        withheld: &Withheld,
    ) -> laravel::Result<Option<Map<String, Value>>> {
        let Some(represented) = self.exposure().represent(record).transpose()? else {
            return Ok(None);
        };
        let Value::Object(mut represented) = represented else {
            return Ok(Some(Map::new()));
        };
        let schema = self.resource.schema();
        let names: Vec<String> = represented.keys().cloned().collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let attributes = self.resource.reads().record_attributes(record, &names)?;
        match (schema.infolist(), viewed) {
            (Some(infolist), Some(viewed)) => infolist.leave_out_rejected(viewed, &attributes, &mut represented)?,
            (Some(infolist), None) => infolist.leave_out_rejectable(&mut represented),
            (None, _) => {}
        }
        if let Some(expansion) = schema.expansion() {
            expansion.leave_out_rejected(record, &attributes, &mut represented)?;
        }
        for expansion in schema.other_tables().into_iter().filter_map(TableSpec::expansion) {
            expansion.leave_out_rejectable(&mut represented);
        }
        Ok(Some(withheld.left_out_of(Value::Object(represented))))
    }

    async fn withheld(&self) -> laravel::Result<Withheld> {
        Withheld::of(self.panel, self.resource, self.user).await
    }

    fn next_query(&self, records: &Value, mut query: TableQuery) -> Option<TableQuery> {
        if let Some(cursor) = records.get("next_cursor").and_then(Value::as_str) {
            query.cursor = Some(cursor.to_owned());
            return Some(query);
        }
        records.get("next_page_url").and_then(Value::as_str)?;
        let page = records.get("current_page").and_then(Value::as_u64).unwrap_or(1);
        query.page = Some(page + 1);
        Some(query)
    }

    fn cursor(&self, query: TableQuery) -> laravel::Result<String> {
        laravel::crypt::encrypt(&Cursor {
            panel: self.panel.path.to_string(),
            user: serde_json::to_value(self.user.auth_id())?,
            resource: self.resource.identity().slug().to_owned(),
            lens: self.resource.navigation().lens().map(|lens| lens.name().to_owned()),
            query,
            expires: now() + CURSOR_LIFETIME_SECONDS,
        })
    }

    fn read_cursor(&self, cursor: &str) -> laravel::Result<Cursor> {
        let user = serde_json::to_value(self.user.auth_id())?;
        laravel::crypt::decrypt::<Cursor>(cursor)
            .ok()
            .filter(|cursor| {
                cursor.panel == self.panel.path
                    && cursor.user == user
                    && cursor.resource == self.resource.identity().slug()
                    && cursor
                        .lens
                        .as_deref()
                        .is_none_or(|lens| self.resource.lens(lens).is_some())
                    && cursor.expires >= now()
            })
            .ok_or_else(|| {
                laravel::abort_with(
                    410,
                    "The cursor has expired or belongs to another list: list the records again.",
                )
            })
    }

    pub(crate) async fn read(&self, key: &str) -> laravel::Result<ExposedRecord> {
        if self.exposure().representation.is_some() {
            return self.read_represented(key).await;
        }
        let entries = self.panel.entry_resources(self.resource);
        let record = self
            .resource
            .reads()
            .view_record(Some(self.user), key, &entries)
            .await?;
        let owner = record.model.record();
        let labels = match (self.interface.labels_values(), &record.infolist) {
            (false, _) => Map::new(),
            (true, Some(infolist)) => {
                let schema = self.resource.schema();
                let answer = SchemaAnswer {
                    infolist: infolist.clone(),
                    ..schema.schema_answer(Some(self.user)).await?
                };
                match &schema.schema_for(&answer).infolist {
                    Some(infolist) => entry_labels(infolist)?,
                    None => Map::new(),
                }
            }
            (true, None) => field_labels(&self.schema().await?.fields),
        };
        let mut drawn = match record.record {
            Value::Object(attributes) => attributes,
            _ => Map::new(),
        };
        // The View page shows the form then, whose hidden fields its handler takes out too, with those that the
        // policies of the related records hide of this record.
        if record.infolist.is_none() {
            match &record.locked_form {
                Some((_, access)) => access.hide_in(&mut drawn),
                None => self.resource.schema().form_access(self.user).await?.hide_in(&mut drawn),
            }
        }
        let attributes = self.uncomputed(owner, drawn).await?;
        self.answer(key, owner, attributes, &labels).await
    }

    // The host's type reads the record with what the View page loads for it. The page itself isn't drawn, since it fails
    // where a `visible_with` reads a relation whose records the user may not view.
    async fn read_represented(&self, key: &str) -> laravel::Result<ExposedRecord> {
        let (reads, authorization) = (self.resource.reads(), self.resource.authorization());
        let entries = self.panel.entry_resources(self.resource);
        let viewed = reads.viewed_records(self.user, &[key.to_owned()], &entries).await?;
        let is_complete = viewed.as_ref().is_some_and(|viewed| viewed.is_complete);
        let record = match viewed.and_then(|viewed| viewed.records.into_values().next()) {
            Some(record) => {
                let access = authorization.access(self.user, &record, RecordAbility::View).await?;
                access.authorize()?;
                record
            }
            None => authorization.owner(self.user, ResourcePage::View(key)).await?,
        };
        let withheld = self.withheld().await?;
        let represented = self.representation_of(&record, is_complete.then_some(&record), &withheld)?;
        let mut attributes = represented.unwrap_or_default();
        let access = self.resource.schema().record_form_access(self.user, &record).await?;
        access.hide_in(&mut attributes);
        self.answer(key, &record, attributes, &Map::new()).await
    }

    async fn answer(
        &self,
        key: &str,
        record: &crate::ErasedRecord<'_>,
        mut attributes: Map<String, Value>,
        labels: &Map<String, Value>,
    ) -> laravel::Result<ExposedRecord> {
        let version = self.resource.reads().page_version(record).await?;
        attributes.remove(RECORD_TITLE);
        // The edit page's record, which the View page shows without an infolist, carries the version,
        // which the client reads beside the attributes.
        if version.is_some() {
            attributes.remove("version");
        }
        let title = self.title_of(record).ok();
        let key = attributes
            .get(self.resource.identity().record_route_key_name())
            .and_then(text)
            .unwrap_or_else(|| key.to_owned());
        let attributes = shaped(attributes, &self.kept_out(), labels);
        let related = self.related(record).await?;
        Ok(ExposedRecord {
            key,
            title,
            attributes,
            version,
            related,
        })
    }

    // A closure or a hook may read a field that the exposure keeps out, which Halogen can't see, so a
    // client kept from some fields reads the record's own attributes, as the model serializes them,
    // and what the infolist shows of its relations.
    async fn uncomputed(
        &self,
        record: &crate::ErasedRecord<'_>,
        values: Map<String, Value>,
    ) -> laravel::Result<Map<String, Value>> {
        if self.exposure().excluded_fields().is_empty() {
            return Ok(values);
        }
        // A name that an entry or a column computes may mask the attribute of that name, an item's too.
        let schema = self.resource.schema();
        let names = values.keys().map(String::as_str);
        let names: Vec<&str> = names.filter(|name| schema.attribute_schema(name).is_some()).collect();
        let own = self.resource.reads().record_attributes(record, &names)?;
        let mut kept = own.clone();
        if let Some(infolist) = schema.infolist() {
            infolist.leave_out_rejected(record, &own, &mut kept)?;
        }
        let mut withheld = self.withheld().await?;
        withheld.add_paths(&schema.computed_entries());
        let mut own = withheld.left_out_of(Value::Object(kept));
        let relations = self.resource.schema().entry_relations();
        for (name, value) in values {
            if relations.iter().any(|(relation, _)| shows_relation(&name, relation)) {
                own.insert(name, value);
            }
        }
        Ok(own)
    }

    fn kept_out(&self) -> KeptOut<'_> {
        KeptOut::of(self.resource, self.exposure().excluded_fields())
    }

    fn title_of(&self, record: &crate::ErasedRecord<'_>) -> laravel::Result<String> {
        match self.exposure().excluded_fields() {
            [] => self.resource.identity().record_title(record),
            excluded => withheld_title(self.resource, record, excluded),
        }
    }

    async fn related(&self, record: &crate::ErasedRecord<'_>) -> laravel::Result<Vec<RelatedRecord>> {
        let kept_out = self.kept_out();
        let resources = self.panel.related_resources(self.resource);
        if resources.is_empty() {
            return Ok(Vec::new());
        }
        let withheld = self.withheld().await?;
        let fields = self.resource.schema().form_fields();
        let morphs: Vec<_> = fields
            .into_iter()
            .filter_map(|field| Some((field, field.morph()?.kind)))
            .collect();
        let columns: Vec<&str> = resources
            .iter()
            .map(|(column, _)| *column)
            .chain(morphs.iter().map(|(_, kind)| *kind))
            .collect();
        let values = self.resource.reads().record_attributes(record, &columns)?;
        let mut related = Vec::new();
        for (column, resource) in resources {
            // A polymorphic relation's key is of the record that its type names.
            if let Some((field, _)) = morphs.iter().find(|(field, _)| field.name() == column)
                && field.record_options_in(&values).and_then(super::RecordOptions::model)
                    != Some(resource.identity().model())
            {
                continue;
            }
            let Some(value) = values.get(column).and_then(text) else {
                continue;
            };
            let reachable = !kept_out.holds(column)
                && !withheld.holds(column)
                && resource.identity().parent_model().is_none()
                && self.interface.exposure(resource).reads
                && resource.authorization().can_view_any(Some(self.user)).await?;
            if !reachable {
                continue;
            }
            if let Some(key) = resource.reads().route_key_of(self.user, &value).await? {
                related.push(RelatedRecord {
                    field: column,
                    resource: resource.identity().slug().to_owned(),
                    key,
                });
            }
        }
        Ok(related)
    }

    pub(crate) async fn create(&self, values: Map<String, Value>) -> laravel::Result<SavedRecord> {
        let schema = self.schema().await?;
        if !schema.create_requires.is_empty() {
            return Err(InvalidInput::new()
                .with(
                    "values",
                    format!(
                        "A record can't be created here: it requires {}, which only the panel's pages fill.",
                        schema.create_requires.join(", ")
                    ),
                )
                .into());
        }
        let values = self.input(values, &schema.create)?;
        let related = self.panel.related_resources(self.resource);
        self.writes()?
            .store(self.user, Write::new(WriteKind::Program, values, None), &related)
            .await
    }

    pub(crate) async fn update(
        &self,
        key: &str,
        version: Value,
        values: Map<String, Value>,
    ) -> laravel::Result<Updated> {
        let schema = self.schema().await?;
        let values = self.input(values, &schema.update)?;
        let write = Write::new(WriteKind::Program, values, Some(version));
        let related = self.panel.related_resources(self.resource);
        let updated = self.writes()?.update(self.user, key, write, &related).await?;
        match updated {
            Update::Saved(saved) => {
                crate::collaboration::sync::settle_attachments(self.panel, self.resource, &saved).await;
                Ok(Updated::Saved(saved))
            }
            Update::Conflict(mut conflict) => {
                let access = self.resource.schema().form_access(self.user).await?;
                access.hide_in(&mut conflict.theirs);
                let kept_out = self.kept_out();
                conflict.theirs.retain(|name, _| !kept_out.holds(name));
                Ok(Updated::Stale {
                    values: conflict.theirs,
                    version: conflict.version,
                })
            }
        }
    }

    // What `create` would write, which writes nothing.
    pub(crate) async fn preview_create(&self, values: Map<String, Value>) -> laravel::Result<Vec<FieldChange>> {
        let schema = self.schema().await?;
        let values = self.input(values, &schema.create)?;
        let related = self.panel.related_resources(self.resource);
        let write = Write::new(WriteKind::Program, values, None);
        self.writes()?.preview(self.user, None, write, &related).await
    }

    // What `update` would write, which writes nothing. A version that a save overtook is a `409`.
    pub(crate) async fn preview_update(
        &self,
        key: &str,
        version: Value,
        values: Map<String, Value>,
    ) -> laravel::Result<Vec<FieldChange>> {
        let schema = self.schema().await?;
        let values = self.input(values, &schema.update)?;
        let related = self.panel.related_resources(self.resource);
        let write = Write::new(WriteKind::Program, values, Some(version));
        self.writes()?.preview(self.user, Some(key), write, &related).await
    }

    // The locked record must still be at `version`, as the client read it.
    pub(crate) async fn delete(&self, key: &str, version: Option<&str>) -> laravel::Result<()> {
        refuse_read_only(self.resource, self.user, DeleteAction::NAME, RunsOn::Record(key)).await?;
        let related = self.panel.related_resources(self.resource);
        self.resource
            .actions()
            .run_action(self.user, key, DeleteAction::NAME, Map::new(), version, &related)
            .await?;
        Ok(())
    }

    pub(crate) async fn check_delete(&self, key: &str) -> laravel::Result<()> {
        precognition::check(self.delete(key, None)).await
    }

    pub(crate) async fn action(&self, name: &str, run: &RunOn) -> laravel::Result<ExposedAction> {
        let target = match run {
            RunOn::Record { .. } => ActionTarget::Record,
            RunOn::Resource => ActionTarget::Resource,
            RunOn::Records { .. } => ActionTarget::Records,
        };
        self.schema()
            .await?
            .actions
            .into_iter()
            .find(|action| action.name == name && action.target == target)
            .ok_or_else(|| laravel::abort(404))
    }

    pub(crate) async fn keys(&self, action: &ExposedAction, run: &RunOn) -> laravel::Result<Vec<String>> {
        let selection = match run {
            RunOn::Record { key, .. } => return Ok(vec![key.clone()]),
            RunOn::Resource => return Ok(Vec::new()),
            RunOn::Records { selection, .. } => selection,
        };
        let mut lens = None;
        let (selection, query) = match selection {
            ClientSelection::Keys(keys) => (Selection::Keys(keys.clone()), TableQuery::default()),
            ClientSelection::All { .. } if action.requires_version => {
                return Err(InvalidInput::new()
                    .with(
                        "selection",
                        "This action runs on the records whose versions it sends: select them by their keys.",
                    )
                    .into());
            }
            ClientSelection::All {
                read,
                search,
                filters,
                except,
            } => {
                let mut read = read.clone();
                lens = self.lens(&mut read);
                let request = ListRequest {
                    read,
                    search: search.clone(),
                    filters: filters.clone(),
                    ..ListRequest::default()
                };
                let list = self.over(lens.as_ref());
                let query = client_query(&list.schema().await?, &list.resource.schema().declared().table, request)?;
                (Selection::All { except: except.clone() }, query)
            }
        };
        let list = self.over(lens.as_ref()).resource;
        let max = if action.is_queued {
            MAX_QUEUED_RECORDS
        } else {
            list.schema().declared().table.max_selectable_records
        };
        selection.resolve(list, self.user, query, max).await?.ok_or_else(|| {
            InvalidInput::new()
                .with("selection", format!("The selection holds more than {max} records."))
                .into()
        })
    }

    pub(crate) async fn titles(&self, keys: &[String], limit: usize) -> laravel::Result<Vec<String>> {
        let mut titles = Vec::new();
        for key in keys.iter().take(limit) {
            let owner = self
                .resource
                .authorization()
                .owner(self.user, ResourcePage::View(key))
                .await?;
            titles.push(self.title_of(&owner)?);
        }
        Ok(titles)
    }

    // A client never asks the user to confirm a run that would fail.
    pub(crate) async fn check_action(
        &self,
        action: &ExposedAction,
        run: &RunOn,
        keys: &[String],
        input: Map<String, Value>,
    ) -> laravel::Result<()> {
        self.refuse_run(action, run).await?;
        let related = self.panel.related_resources(self.resource);
        let actions = self.resource.actions();
        precognition::check(async {
            match run {
                RunOn::Record { key, version } => actions
                    .run_action(self.user, key, &action.name, input, version.as_deref(), &related)
                    .await
                    .map(drop),
                RunOn::Resource => actions
                    .run_record_less_action(self.user, &action.name, input)
                    .await
                    .map(drop),
                RunOn::Records { versions, .. } => {
                    self.stale_versions(keys, versions).await?;
                    actions
                        .run_bulk_action(self.user, &action.name, &[], BTreeMap::new(), input)
                        .await
                        .map(drop)
                }
            }
        })
        .await
    }

    pub(crate) async fn run_action(
        &self,
        action: &ExposedAction,
        run: RunOn,
        keys: Vec<String>,
        input: Map<String, Value>,
    ) -> laravel::Result<Ran> {
        self.refuse_run(action, &run).await?;
        let slug = self.resource.identity().slug().to_owned();
        let related = self.panel.related_resources(self.resource);
        let actions = self.resource.actions();
        match run {
            RunOn::Record { key, version } => {
                let mut result = actions
                    .run_action(self.user, &key, &action.name, input, version.as_deref(), &related)
                    .await?;
                if let Some((input, label)) = result.take_pending_queue() {
                    let run = QueuedRun::record(self.user, (&slug, &action.name, &label), key, version, input);
                    let batch = actions.queue_run(self.user, run).await?;
                    return Ok(Ran::Queued {
                        batch,
                        label,
                        records: 1,
                    });
                }
                Ok(Ran::Result(refuse_download(result)?))
            }
            RunOn::Resource => {
                let result = actions.run_record_less_action(self.user, &action.name, input).await?;
                Ok(Ran::Result(refuse_download(result)?))
            }
            RunOn::Records { versions, .. } => {
                // A client's run checks every version before any record runs, where the panel's
                // skips each record that changed; one that changes between this check and its lock
                // is still skipped as stale.
                self.stale_versions(&keys, &versions).await?;
                if action.is_queued {
                    // A run on no record checks the input and counts the run against the rate limit;
                    // the queue's jobs then run it on the selected records.
                    actions
                        .run_bulk_action(self.user, &action.name, &[], BTreeMap::new(), input.clone())
                        .await?;
                    let records = keys.len();
                    let mut run =
                        QueuedRun::bulk(self.user, (&slug, &action.name, &action.label), keys, versions, input);
                    if !self.exposure().excluded_fields().is_empty() {
                        run = run.withholding_titles();
                    }
                    let batch = actions.queue_run(self.user, run).await?;
                    return Ok(Ran::Queued {
                        batch,
                        label: action.label.clone(),
                        records,
                    });
                }
                let run = actions.run_bulk_action(self.user, &action.name, &keys, versions, input);
                let mut outcome = gathered(run).await?;
                if !self.exposure().excluded_fields().is_empty() {
                    outcome.without_titles();
                }
                Ok(Ran::Outcome(outcome))
            }
        }
    }

    // A client can't give the password that the action asks for.
    async fn refuse_run(&self, action: &ExposedAction, run: &RunOn) -> laravel::Result<()> {
        if action.requires_password_confirmation {
            return Err(laravel::abort_with(
                423,
                "This action asks for the user's password, which only the panel's pages take: run it there.",
            ));
        }
        let on = match run {
            RunOn::Record { key, .. } => RunsOn::Record(key),
            RunOn::Resource => RunsOn::NoRecord,
            RunOn::Records { .. } => RunsOn::Selection,
        };
        refuse_read_only(self.resource, self.user, &action.name, on).await
    }

    // A client's run of the selection checks every version before it runs, where the panel's skips each such record.
    async fn stale_versions(&self, keys: &[String], versions: &BTreeMap<String, String>) -> laravel::Result<()> {
        for key in keys {
            let Some(sent) = versions.get(key) else {
                continue;
            };
            let owner = self
                .resource
                .authorization()
                .owner(self.user, ResourcePage::View(key))
                .await?;
            let current = self.resource.reads().page_version(&owner).await?;
            if current.as_ref().is_some_and(|current| version_text(current) != *sent) {
                return Err(laravel::abort_with(
                    409,
                    format!("The record `{key}` changed since its version was read."),
                ));
            }
        }
        Ok(())
    }

    fn writes(&self) -> laravel::Result<&'a dyn crate::resource::ResourceWrites<U>> {
        self.resource.writes().ok_or_else(|| laravel::abort(404))
    }

    fn input(&self, values: Map<String, Value>, schema: &Value) -> laravel::Result<Map<String, Value>> {
        if let Some(values) = self.exposure().form_values(values.clone()) {
            return values;
        }
        let properties = schema.get("properties").and_then(Value::as_object);
        let mut invalid = InvalidInput::new();
        for name in values.keys() {
            if !properties.is_some_and(|properties| properties.contains_key(name)) {
                invalid.add(name.clone(), format!("`{name}` isn't a field that this write takes."));
            }
        }
        if invalid.is_empty() {
            Ok(values)
        } else {
            Err(invalid.into())
        }
    }
}

/// The title of `record` for a client that `withheld` keeps from some fields: the value of the
/// resource's `record_title_attribute`, unless it is one of them, or else the route key, since the
/// title that the resource's `record_title` computes may read them.
///
/// # Errors
///
/// When `record` isn't a record of the resource's model.
pub fn withheld_title<U>(
    resource: &dyn Resource<U>,
    record: &crate::ErasedRecord<'_>,
    withheld: &[&'static str],
) -> laravel::Result<String> {
    let declared = resource.schema().declared();
    let column = declared
        .record_title_attribute
        .as_deref()
        .filter(|attribute| !KeptOut::of(resource, withheld).holds(attribute))
        .unwrap_or(declared.record_route_key_name.as_str());
    let values = resource.reads().record_attributes(record, &[column])?;
    Ok(values.get(column).and_then(text).unwrap_or_default())
}

pub(crate) async fn search<U: PanelUser>(
    user: &U,
    resources: &[&dyn Resource<U>],
    interface: Interface,
    search: &str,
) -> laravel::Result<Vec<FoundRecords>> {
    let search: String = search.trim().chars().take(MAX_SEARCH_LENGTH).collect();
    let search = search.trim_end();
    if search.is_empty() {
        return Ok(Vec::new());
    }
    let deadline = Instant::now() + SEARCH_BUDGET;
    let found = task::map(
        resources.iter(),
        SEARCH_CONCURRENCY,
        async |resource: &&dyn Resource<U>| {
            let Some(searchable) = resource.global_search() else {
                return Ok::<_, laravel::Error>(None);
            };
            let excluded = interface.exposure(*resource).excluded_fields();
            let left = deadline.saturating_duration_since(Instant::now());
            match task::timeout(left, searchable.search_records(user, search, excluded)).await {
                Ok(records) => Ok(Some(FoundRecords {
                    resource: resource.identity().slug().to_owned(),
                    records: records?,
                })),
                Err(_) => {
                    tracing::warn!(
                        resource = resource.identity().slug(),
                        "a client's search left out a resource whose query ran over its budget"
                    );
                    Ok(None)
                }
            }
        },
    )
    .await?;
    Ok(found
        .into_iter()
        .flatten()
        .filter(|found| !found.records.is_empty())
        .collect())
}

// Unlike the panel's list, which drops what it doesn't offer, a client hears what it asked for wrong.
fn client_query(
    schema: &ExposedSchema,
    table: &crate::schema::Table,
    request: ListRequest,
) -> laravel::Result<TableQuery> {
    let mut invalid = InvalidInput::new();
    let mut query = TableQuery::default();
    if let Some(read) = request.read {
        if table.tabs.iter().any(|tab| tab.name == read) {
            query.tab = Some(read);
        } else {
            invalid.add(
                "read",
                format!("`{read}` is neither a tab nor a lens of these records' list."),
            );
        }
    }
    if let Some(group) = request.group {
        let level = crate::table::sort::parse_levels(&group).into_iter().next();
        match level.filter(|level| schema.groups.iter().any(|offered| offered.name == level.name)) {
            Some(level) => query.group = Some(level),
            None => {
                invalid.add("group", format!("These records can't be grouped by `{group}`."));
            }
        }
    }
    if let Some(search) = request.search.filter(|search| !search.trim().is_empty()) {
        if schema.is_searchable {
            query.search = Some(search);
        } else {
            invalid.add("search", "These records can't be searched.");
        }
    }
    let offered = schema.filters.get("properties").and_then(Value::as_object);
    for (name, value) in request.filters {
        if !offered.is_some_and(|offered| offered.contains_key(&name)) {
            invalid.add(
                format!("filters.{name}"),
                format!("`{name}` isn't a filter of these records."),
            );
            continue;
        }
        if let Some(value) = FilterValue::from_json(&value) {
            query.filters.insert(name, value);
        }
    }
    if let Some(sort) = request.sort {
        let levels = crate::table::sort::parse_levels(&sort);
        for level in &levels {
            if !schema.sorts.contains(&level.name.as_str()) {
                invalid.add("sort", format!("These records can't be sorted by `{}`.", level.name));
            }
        }
        query.sort = levels;
    }
    query.per_page = Some(page_size(schema, request.per_page));
    if invalid.is_empty() {
        Ok(query)
    } else {
        Err(invalid.into())
    }
}

fn page_size(schema: &ExposedSchema, requested: Option<u64>) -> u64 {
    let wanted = requested.unwrap_or(schema.default_page_size).clamp(1, MAX_PER_PAGE);
    schema
        .page_sizes
        .iter()
        .copied()
        .filter(|&size| size <= wanted)
        .max()
        .or_else(|| schema.page_sizes.iter().copied().min())
        .unwrap_or(wanted)
}

// What the resource declares leaves out the columns that its table shows to some users alone.
fn with_every_column<U>(resource: &dyn Resource<U>) -> crate::schema::Resource {
    let mut declared = resource.schema().declared();
    let columns = &mut declared.table.columns;
    for column in resource.schema().table_schema_for(&TableAnswer::default()).columns {
        if !columns.iter().any(|declared| declared.name == column.name) {
            columns.push(column);
        }
    }
    declared
}

fn column_labels(table: &crate::schema::Table) -> Map<String, Value> {
    table
        .columns
        .iter()
        .filter_map(|column| {
            let labels = column.props.get("labels")?.as_array()?;
            Some((column.name.clone(), Value::Object(value_labels(labels))))
        })
        .collect()
}

fn entry_labels(infolist: &crate::schema::Infolist) -> laravel::Result<Map<String, Value>> {
    fn collect(value: &Value, labels: &mut Map<String, Value>) {
        match value {
            Value::Object(component) => match component.get("name").and_then(Value::as_str) {
                Some(name) => {
                    if let Some(entries) = component.get("labels").and_then(Value::as_array) {
                        labels.insert(name.to_owned(), Value::Object(value_labels(entries)));
                    }
                }
                None => component.values().for_each(|value| collect(value, labels)),
            },
            Value::Array(items) => items.iter().for_each(|item| collect(item, labels)),
            _ => {}
        }
    }
    let mut labels = Map::new();
    collect(&serde_json::to_value(infolist)?, &mut labels);
    Ok(labels)
}

fn field_labels(fields: &[ExposedField]) -> Map<String, Value> {
    fields
        .iter()
        .filter_map(|field| {
            let choices = field.schema.get("oneOf")?.as_array()?;
            let labels: Map<String, Value> = choices
                .iter()
                .filter_map(|choice| Some((text(choice.get("const")?)?, choice.get("title")?.clone())))
                .collect();
            (!labels.is_empty()).then(|| (field.name.to_owned(), Value::Object(labels)))
        })
        .collect()
}

fn value_labels(entries: &[Value]) -> Map<String, Value> {
    entries
        .iter()
        .filter_map(|entry| Some((text(entry.get("value")?)?, entry.get("label")?.clone())))
        .collect()
}

fn shaped(attributes: Map<String, Value>, kept_out: &KeptOut<'_>, labels: &Map<String, Value>) -> Map<String, Value> {
    attributes
        .into_iter()
        .filter(|(name, _)| !name.starts_with('$') && !kept_out.holds(name))
        .map(|(name, value)| {
            let label = labels
                .get(&name)
                .zip(text(&value))
                .and_then(|(labels, value)| labels.get(&value).cloned());
            let value = match label {
                Some(label) => serde_json::json!({ "value": value, "label": label }),
                None => value,
            };
            (name, value)
        })
        .collect()
}

/// The JSON Schemas of a list's row and of the record alone, as a client of `exposure` reads them where
/// the resource sets no representation. What each user may see differs, so no attribute is required.
pub(crate) struct DescribedRecords {
    pub(crate) row: Schema,
    pub(crate) record: Schema,
}

impl DescribedRecords {
    pub(crate) fn of<U>(resource: &dyn Resource<U>, exposure: &Exposure) -> Self {
        let declared = with_every_column(resource);
        let kept_out = KeptOut::of(resource, exposure.excluded_fields());
        let relations = resource.schema().entry_relations();
        let is_related = |name: &str| relations.iter().any(|(relation, _)| shows_relation(name, relation));
        // A client kept from a field reads the record's own value, which no hook of the form's made.
        let is_formatted = |name: &str| kept_out.is_empty() && resource.schema().formats_state(name);
        let described = |names: Vec<String>, of_form: bool| {
            let properties = names
                .into_iter()
                .filter(|name| !kept_out.holds(name))
                .filter_map(|name| {
                    // A client kept from a field reads nothing that the resource computes.
                    let schema = match resource.schema().attribute_schema(&name) {
                        Some(_) if of_form && is_formatted(&name) => json_schema::any(),
                        Some(schema) => schema,
                        None if kept_out.is_empty() || is_related(&name) => json_schema::any(),
                        None => return None,
                    };
                    Some((name, schema.to_value()))
                })
                .collect();
            json_schema::object(properties, Vec::new(), false)
        };
        // A lens's rows hold the attributes of its own columns.
        let mut row = index_attributes(&declared);
        for lens in resource.navigation().lenses() {
            if let Some(shown) = resource.lens(lens.name()) {
                row.extend(index_attributes(&with_every_column(&*shown)));
            }
        }
        Self {
            row: described(row, false),
            record: described(view_attributes(&declared), declared.infolist.is_none()),
        }
    }
}

// What an interface keeps from its clients: the fields that its resource names, and the relations whose foreign key is
// one of them, since the related record tells whom the key names.
struct KeptOut<'a> {
    fields: &'a [&'static str],
    relations: Vec<&'static str>,
}

impl<'a> KeptOut<'a> {
    fn of<U>(resource: &dyn Resource<U>, fields: &'a [&'static str]) -> Self {
        let relations = if fields.is_empty() {
            Vec::new()
        } else {
            let keys = resource.schema().foreign_keys().into_iter();
            keys.filter(|(_, foreign_key)| fields.contains(foreign_key))
                .map(|(relation, _)| relation)
                .collect()
        };
        Self { fields, relations }
    }

    fn is_empty(&self) -> bool {
        self.fields.is_empty()
    }

    fn holds(&self, name: &str) -> bool {
        let column = name.split_once('.').map_or(name, |(column, _)| column);
        self.fields.contains(&name)
            || self.fields.contains(&column)
            || self.relations.iter().any(|relation| shows_relation(name, relation))
    }
}

// Whether `name` is `relation`'s, under which a model serializes its loaded records, or what a table, an infolist or
// the model names after it: `user__name`, `comments_count` or `comments_sum_votes`.
fn shows_relation(name: &str, relation: &str) -> bool {
    let aggregates = ["_sum_", "_avg_", "_min_", "_max_"];
    name.strip_prefix(relation).is_some_and(|value| {
        matches!(value, "" | "_count" | "_exists")
            || value.starts_with('.')
            || value.starts_with("__")
            || aggregates.iter().any(|aggregate| value.starts_with(aggregate))
    })
}

// Only a page's link takes a download's file.
fn refuse_download(result: ActionResult) -> laravel::Result<ActionResult> {
    if result.is_pending_download() {
        Err(laravel::abort_with(
            406,
            "This action answers with a file, which only the panel's pages download: run it there.",
        ))
    } else {
        Ok(result)
    }
}

fn text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(_) | Value::Bool(_) => Some(value.to_string()),
        _ => None,
    }
}

fn now() -> i64 {
    laravel::now().timestamp().as_second()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn schema() -> ExposedSchema {
        ExposedSchema {
            fields: Vec::new(),
            filters: json!({ "type": "object", "properties": { "stage": { "type": "string" } } }),
            sorts: vec!["title", "published_at"],
            groups: Vec::new(),
            is_searchable: true,
            search_columns: vec!["title"],
            create: json!({}),
            create_requires: Vec::new(),
            update: json!({}),
            actions: Vec::new(),
            page_sizes: vec![10, 25, 50, 100],
            default_page_size: 10,
            pagination: PaginationMode::Default,
            count_limit: None,
        }
    }

    fn without_fee() -> KeptOut<'static> {
        KeptOut {
            fields: &["fee"],
            relations: Vec::new(),
        }
    }

    #[test]
    fn a_client_s_query_names_what_the_list_offers_or_hears_what_it_doesn_t() {
        let request = ListRequest {
            search: Some("rust".into()),
            filters: Map::from_iter([("stage".to_owned(), json!("draft"))]),
            sort: Some("-published_at,title".into()),
            per_page: Some(25),
            ..ListRequest::default()
        };
        let query = client_query(&schema(), &crate::schema::Table::default(), request).unwrap();
        assert_eq!(query.search.as_deref(), Some("rust"));
        assert_eq!(query.filters["stage"], FilterValue::One("draft".into()));
        assert_eq!(query.sort.len(), 2);
        assert_eq!(query.per_page, Some(25));

        let request = ListRequest {
            filters: Map::from_iter([("fee".to_owned(), json!(100))]),
            sort: Some("fee".into()),
            ..ListRequest::default()
        };
        let error = client_query(&schema(), &crate::schema::Table::default(), request).unwrap_err();
        let invalid = error.downcast_ref::<InvalidInput>().unwrap();
        assert_eq!(
            invalid.errors()["filters.fee"],
            ["`fee` isn't a filter of these records."]
        );
        assert_eq!(invalid.errors()["sort"], ["These records can't be sorted by `fee`."]);
    }

    #[test]
    fn a_page_holds_fifty_records_at_most_in_a_size_that_the_list_offers() {
        assert_eq!(page_size(&schema(), None), 10);
        assert_eq!(page_size(&schema(), Some(30)), 25);
        assert_eq!(page_size(&schema(), Some(100)), 50);
        assert_eq!(page_size(&schema(), Some(1)), 10);
    }

    #[test]
    fn an_attribute_kept_out_leaves_with_its_relation_s_columns_and_a_value_gains_its_label() {
        let labels = Map::from_iter([("stage".to_owned(), json!({ "in_review": "In review" }))]);
        let row = Map::from_iter([
            ("title".to_owned(), json!("Rust")),
            ("fee".to_owned(), json!(300)),
            ("fee.currency".to_owned(), json!("EUR")),
            ("stage".to_owned(), json!("in_review")),
            ("$title".to_owned(), json!("Rust")),
        ]);
        assert_eq!(
            Value::Object(shaped(row, &without_fee(), &labels)),
            json!({ "title": "Rust", "stage": { "value": "in_review", "label": "In review" } })
        );
    }

    #[test]
    fn what_shows_a_relation_leaves_with_its_foreign_key() {
        let names = [
            "title",
            "user_id",
            "user",
            "user__name",
            "user_exists",
            "user_agent",
            "comments_count",
        ];
        let row = Map::from_iter(names.map(|name| (name.to_owned(), json!(1))));
        let kept_out = KeptOut {
            fields: &["user_id"],
            relations: vec!["user"],
        };
        let read = shaped(row, &kept_out, &Map::new());
        assert_eq!(
            Value::Object(read),
            json!({ "title": 1, "user_agent": 1, "comments_count": 1 })
        );
    }

    #[test]
    fn a_view_page_s_entries_and_a_form_s_options_label_their_values() {
        let infolist: crate::schema::Infolist = serde_json::from_value(json!({
            "columns": { "default": 1 },
            "components": [{
                "component": "Section",
                "children": [
                    { "component": "TextEntry", "name": "stage", "labels": [{ "value": "in_review", "label": "In review" }] },
                    {
                        "component": "RepeatableEntry",
                        "name": "speakers",
                        "schema": [{ "component": "TextEntry", "name": "role", "labels": [{ "value": "host", "label": "Host" }] }],
                    },
                ],
            }],
        }))
        .unwrap();
        assert_eq!(
            Value::Object(entry_labels(&infolist).unwrap()),
            json!({ "stage": { "in_review": "In review" } })
        );
        let role = ExposedField {
            name: "role",
            label: "Role".into(),
            schema: json!({ "oneOf": [{ "const": "admin", "title": "Admin" }, { "const": "viewer", "title": "Viewer" }] }),
        };
        let bio = ExposedField {
            name: "bio",
            label: "Bio".into(),
            schema: json!({ "type": "string" }),
        };
        assert_eq!(
            Value::Object(field_labels(&[role, bio])),
            json!({ "role": { "admin": "Admin", "viewer": "Viewer" } })
        );
    }

    #[test]
    fn a_write_s_schema_leaves_out_what_the_interface_keeps_out() {
        let mut requires = Vec::new();
        let schema = write_schema(
            json!({
                "type": "object",
                "properties": { "title": {}, "fee": {} },
                "required": ["title", "fee"],
            }),
            &["fee"],
            &mut requires,
        );
        assert_eq!(
            schema,
            json!({ "type": "object", "properties": { "title": {} }, "required": ["title"] })
        );
        assert_eq!(requires, ["fee"]);
    }
}
