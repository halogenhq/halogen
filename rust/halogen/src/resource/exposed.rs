//! A resource's records as a client outside the panel's pages reads and writes them, through the
//! panel's own paths (D47): the entry points that the MCP server's tools and the HTTP API both
//! call, so that neither has a second implementation of the policies, the projection, the
//! validation, the transactions, the hooks or the write events. Each takes the interface, whose
//! [`Exposure`] narrows what the resource opens, and the user, whose policies and scope narrow it
//! further (D49).

use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use laravel::queue::BatchId;
use laravel::task;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::{Exposure, Narrowing, RecordPage, SavedRecord, TableQuery, Update};
use crate::action::{
    ActionName, ActionResult, Actions, BulkActions, BulkOutcome, DeleteAction, MAX_QUEUED_RECORDS, QueuedRun,
    Selection, version_text,
};
use crate::form::input::save_alone;
use crate::form::{Form, Operation};
use crate::http::PanelUser;
use crate::http::handlers::resources;
use crate::http::precognition;
use crate::panel::AnyPanel;
use crate::schema::RECORD_TITLE;
use crate::table::{FilterValue, PaginationMode, TAB, Table};
use crate::{ModelResource, Resource};

/// The most records that one page of a client's list holds, whatever the table's page sizes.
pub const MAX_PER_PAGE: u64 = 50;

/// How long a list's cursor carries on the list it continues.
const CURSOR_LIFETIME_SECONDS: i64 = 3_600;

/// How long a search across the resources may take, and how many resources search at once, as the
/// panel's global search allows them.
const SEARCH_BUDGET: Duration = Duration::from_secs(2);
const SEARCH_CONCURRENCY: usize = 4;

/// The longest search that a resource matches, as the panel's global search cuts it.
const MAX_SEARCH_LENGTH: usize = 1_000;

/// An interface of the panel for clients outside its pages, each with what a resource opens to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Interface {
    /// AI clients, through the panel's MCP server, as the resource's `fn mcp` opens it.
    Mcp,
    /// Scripts, through the panel's HTTP API, as the resource's `fn api` opens it.
    Api,
}

impl Interface {
    /// What `resource` opens to the interface.
    pub(crate) fn exposure<U>(self, resource: &dyn Resource<U>) -> &Exposure {
        match self {
            Self::Mcp => resource.schema().mcp_access(),
            Self::Api => resource.schema().api_access(),
        }
    }

    /// Whether an enumerated value reaches the interface's clients with its label, as a model reads
    /// it best, rather than as the value alone, which a script compares.
    const fn labels_values(self) -> bool {
        matches!(self, Self::Mcp)
    }
}

/// A resource as a client outside the panel's pages reads and writes it, for one user through one
/// interface, which [`ResourceSchema::exposed_schema`](crate::ResourceSchema::exposed_schema) builds
/// from the typed form, table and actions. Every JSON Schema is 2020-12, inline.
#[derive(Debug, Clone, PartialEq)]
pub struct ExposedSchema {
    /// The form's fields that the user may see, but those that the interface keeps out.
    pub fields: Vec<ExposedField>,
    /// The JSON Schema of the list's filters, by name.
    pub filters: Value,
    /// What the list may be sorted by.
    pub sorts: Vec<&'static str>,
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
pub struct ExposedActions<'a, R: ModelResource> {
    /// The rows' actions and the pages' headers'.
    pub records: &'a [&'a Actions<R>],
    /// The table's toolbar, with its bulk actions.
    pub toolbar: &'a BulkActions<R>,
}

/// A record that [`ResourceGlobalSearch::search_records`](crate::ResourceGlobalSearch::search_records)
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

/// The [`ExposedSchema`] of a resource of `R`, for `user` through an interface that opens
/// `exposure`, which the code that `#[halogen::resource]` generates calls with its form, table and
/// action lists.
///
/// # Errors
///
/// Fails when a field's or a column's visibility, or an action's input, can't be checked.
pub async fn exposed_schema<R: ModelResource>(
    form: &Form<R::Model>,
    table: &Table<R::Model>,
    actions: ExposedActions<'_, R>,
    user: &R::User,
    exposure: &Exposure,
) -> laravel::Result<ExposedSchema> {
    let excluded = exposure.excluded_fields();
    let access = form.access(user).await?;
    let table = table.for_user(Some(user)).await?.withholding(excluded);
    let fields = form
        .fields()
        .filter(|field| {
            !access.is_hidden(field.name()) && !excluded.contains(&field.name()) && !field.is_current_password()
        })
        .map(|field| ExposedField {
            name: field.name(),
            label: field.label(),
            schema: field.json_schema_for(Operation::Edit, &access).to_value(),
        })
        .collect();
    let mut create_requires = form.required_uploads(Operation::Create, &access);
    let create = write_schema(
        form.json_schema(Operation::Create, &access).to_value(),
        excluded,
        &mut create_requires,
    );
    let update = write_schema(
        form.json_schema(Operation::Edit, &access).to_value(),
        excluded,
        &mut Vec::new(),
    );
    let update = without_required(update);
    let search_columns = table.searchable_columns();
    Ok(ExposedSchema {
        fields,
        filters: table.filters_json_schema().to_value(),
        sorts: table.sort_names(),
        is_searchable: table.search_method().is_some() || !search_columns.is_empty(),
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

/// A write's JSON Schema without the fields that `excluded` names, which `requires` gains when the
/// write requires them.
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

/// An update's JSON Schema, which takes any of the fields alone, as a section's save does.
fn without_required(mut schema: Value) -> Value {
    if let Some(object) = schema.as_object_mut() {
        object.remove("required");
    }
    schema
}

/// The actions and bulk actions that `exposure` opens, as the resource runs them for `user`.
async fn exposed_actions<R: ModelResource>(
    actions: &ExposedActions<'_, R>,
    user: &R::User,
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

/// One resource of the panel, as `user` reaches it through `interface`.
pub(crate) struct Exposed<'a, U> {
    panel: &'a AnyPanel<U>,
    user: &'a U,
    resource: &'a dyn Resource<U>,
    interface: Interface,
}

/// What a client asks of a list: its named read, a tab of the list, its search, filters, sort,
/// group and page size, and whether it reads the columns' summaries, or the cursor of a list that it
/// reads on.
#[derive(Debug, Clone, Default)]
pub(crate) struct ListRequest {
    pub(crate) read: Option<String>,
    pub(crate) search: Option<String>,
    pub(crate) filters: Map<String, Value>,
    /// The levels of the sort, as `-published_at,title`.
    pub(crate) sort: Option<String>,
    /// The group that keeps the records together, as `stage`, or `-stage` from the highest value down.
    pub(crate) group: Option<String>,
    pub(crate) summaries: bool,
    pub(crate) per_page: Option<u64>,
    pub(crate) cursor: Option<String>,
}

/// A page of a list as the framework's paginator answers it, with the groups and the summaries of
/// its records beside it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ExposedRecords {
    /// The paginator, whose `data` holds the records, each as the table projects it without the
    /// fields that the interface keeps out, or as the interface's representation answers for it.
    pub(crate) page: Value,
    pub(crate) groups: Option<Vec<crate::schema::props::RecordGroup>>,
    pub(crate) summaries: Option<crate::schema::props::TableSummaries>,
}

/// A page of a client's list.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ExposedPage {
    /// The records, each with its key, its title and its attributes as the table projects them.
    pub(crate) rows: Vec<Value>,
    /// How many records match, by the table's count (D42): none for a table that pages without one.
    pub(crate) count: Option<u64>,
    /// Whether the table counts up to a limit, `count`, and more records match than it.
    pub(crate) is_count_capped: bool,
    /// The cursor of the next page, if there is one.
    pub(crate) next: Option<String>,
    /// The page's groups, in order, when the query groups the records, with their summaries.
    pub(crate) groups: Option<Value>,
    /// The columns' summaries, of the page and of every record that the query matches, when the
    /// client asks for them.
    pub(crate) summaries: Option<Value>,
}

/// A record as a client reads it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ExposedRecord {
    pub(crate) key: String,
    pub(crate) title: Option<String>,
    /// The record as the View page projects it.
    pub(crate) attributes: Map<String, Value>,
    /// The version token that an update sends back (D24), or none for a resource that checks none.
    pub(crate) version: Option<Value>,
    /// The related records that the client may read in turn.
    pub(crate) related: Vec<RelatedRecord>,
}

/// A related record that an [`ExposedRecord`] links to by one of its fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RelatedRecord {
    pub(crate) field: &'static str,
    pub(crate) resource: String,
    pub(crate) key: String,
}

/// What an update did.
#[derive(Debug, Clone, PartialEq)]
#[expect(
    clippy::large_enum_variant,
    reason = "an update's result lives only until the tool that asked for it answers"
)]
pub(crate) enum Updated {
    Saved(SavedRecord),
    /// It wrote nothing, since another save changed the record after the version that it sent: the
    /// record's current values of the fields that the user may see, and its current version.
    Stale {
        values: Map<String, Value>,
        version: Value,
    },
}

/// What a client's run of an action runs on.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum RunOn {
    /// One record, with its version as the client read it, for an action that requires it.
    Record { key: String, version: Option<String> },
    /// The resource as a whole, on no record.
    Resource,
    /// The records of a selection, with the versions that the client read of them, by route key.
    Records {
        selection: ClientSelection,
        versions: BTreeMap<String, String>,
    },
}

/// The records that a client selects for a bulk action.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ClientSelection {
    /// The records with these route keys.
    Keys(Vec<String>),
    /// Every record that the list's tab `read`, the search and the filters match, as the list's
    /// "select all" does, but those with the route keys in `except`.
    All {
        read: Option<String>,
        search: Option<String>,
        filters: Map<String, Value>,
        except: Vec<String>,
    },
}

/// What a client's run of an action did.
#[derive(Debug)]
pub(crate) enum Ran {
    /// A record action or an action of the resource ran, with its result.
    Result(ActionResult),
    /// A bulk action ran, with its outcome on each record of the selection.
    Outcome(BulkOutcome),
    /// A queued action's run was queued: the batch that runs it, its label, and how many records
    /// it runs on.
    Queued {
        batch: BatchId,
        label: String,
        records: usize,
    },
}

/// The records that a search across the resources finds in one resource.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FoundRecords {
    pub(crate) resource: String,
    pub(crate) records: Vec<FoundRecord>,
}

/// What a list's cursor holds, encrypted with the application's key: the list's query on its next
/// page, for the user and the resource that it was made for, until it expires.
#[derive(Serialize, Deserialize)]
struct Cursor {
    panel: String,
    user: Value,
    resource: String,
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

    /// The resource's schema for the user.
    ///
    /// # Errors
    ///
    /// A `404` for a resource that no client reads, as a relation manager.
    pub(crate) async fn schema(&self) -> laravel::Result<ExposedSchema> {
        self.resource.schema().exposed_schema(self.user, self.exposure()).await
    }

    /// A page of the records that the request's search, filters and sort find, in the resource's
    /// scope and under its policy's `view_any`, each projected as the table's row (D11) without the
    /// fields that the interface keeps out, counted as the table counts (D42).
    ///
    /// # Errors
    ///
    /// A `422` for a filter, a sort or a page size that the list doesn't offer the user, or a search
    /// of a list that doesn't search, a `410` for a cursor that isn't this list's or has expired, and
    /// a `403` when the policy doesn't let the user list the records.
    pub(crate) async fn list(&self, request: ListRequest) -> laravel::Result<ExposedPage> {
        let schema = self.schema().await?;
        let summaries = request.summaries;
        let query = match request.cursor.as_deref() {
            Some(cursor) => {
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
                self.read_cursor(cursor)?
            }
            None => client_query(&schema, &self.resource.schema().declared().table, request)?,
        };
        let excluded = self.exposure().excluded_fields();
        let narrowing = Narrowing::of_client(self.interface, excluded.to_vec(), MAX_PER_PAGE);
        let narrowing = match summaries {
            true => narrowing.summarizing(),
            false => narrowing,
        };
        let index = self
            .resource
            .reads()
            .index(Some(self.user), query.clone(), narrowing)
            .await?;
        let declared = self.resource.schema().declared();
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
                let title = row.remove(RECORD_TITLE).or_else(|| {
                    let attribute = declared.record_title_attribute.as_ref()?;
                    row.get(attribute).cloned()
                });
                let title = title.as_ref().and_then(text);
                let attributes = shaped(row, excluded, &labels);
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
        let summaries = match summaries {
            true => index.summaries.map(serde_json::to_value).transpose()?,
            false => None,
        };
        Ok(ExposedPage {
            rows,
            count,
            is_count_capped,
            next,
            groups,
            summaries,
        })
    }

    /// The page `page`, or the paginator's own `cursor` in `request`, of the records that `request`
    /// asks for, as the framework's paginator answers it: in the resource's scope and under its
    /// policy's `view_any`, at most [`MAX_PER_PAGE`] records, each projected as the table's row (D11)
    /// without the fields that the interface keeps out, or as the interface's representation answers
    /// for it, with its groups and, when asked, the summaries of the columns that the user may see.
    ///
    /// # Errors
    ///
    /// A `422` for a part of `request` that the list doesn't offer the user (see [`client_query`]),
    /// and a `403` when the policy doesn't let the user list the records.
    pub(crate) async fn page(&self, request: ListRequest, page: Option<u64>) -> laravel::Result<ExposedRecords> {
        let schema = self.schema().await?;
        let (summaries, cursor) = (request.summaries, request.cursor.clone());
        let declared = self.resource.schema().declared();
        let mut query = client_query(&schema, &declared.table, request)?;
        (query.page, query.cursor) = (page, cursor);
        let excluded = self.exposure().excluded_fields();
        let narrowing = Narrowing::of_client(self.interface, excluded.to_vec(), MAX_PER_PAGE);
        let narrowing = match summaries {
            true => narrowing.summarizing(),
            false => narrowing,
        };
        let index = self.resource.reads().index(Some(self.user), query, narrowing).await?;
        let withheld = match self.exposure().representation {
            Some(_) => self.withheld().await?,
            None => BTreeSet::new(),
        };
        let mut records = index.records;
        if let Some(Value::Array(rows)) = records.get_mut("data") {
            let mut shown = Vec::with_capacity(rows.len());
            for row in rows.drain(..) {
                let row = row.as_object().cloned().unwrap_or_default();
                let key = row.get(&declared.record_route_key_name).and_then(text);
                match (self.exposure().representation.is_some(), key) {
                    (true, Some(key)) => {
                        // A record that the user may list but not view is left out of the page.
                        if let Some(represented) = self.represented(&key).await? {
                            let represented = without(represented, &withheld);
                            shown.push(Value::Object(shaped(represented, excluded, &Map::new())));
                        }
                    }
                    _ => shown.push(Value::Object(shaped(row, excluded, &Map::new()))),
                }
            }
            *rows = shown;
        }
        Ok(ExposedRecords {
            page: records,
            groups: index.groups,
            summaries: index.summaries.filter(|_| summaries),
        })
    }

    /// The representation of the record whose route key is `key`, which the interface declares, or
    /// none when the user may not view the record.
    async fn represented(&self, key: &str) -> laravel::Result<Option<Value>> {
        let owner = match self
            .resource
            .authorization()
            .owner(self.user, key, RecordPage::View)
            .await
        {
            Ok(owner) => owner,
            Err(error) if [403, 404].contains(&error.status().as_u16()) => return Ok(None),
            Err(error) => return Err(error),
        };
        self.exposure().represent(owner.record()).transpose()
    }

    /// What the interface's representation leaves out for the user: the attributes of the form's
    /// fields, the table's columns and the infolist's entries that `visible_for` hides from them on
    /// every page, since the host's type serializes the record whole.
    ///
    /// # Errors
    ///
    /// Fails when a field's, a column's or an entry's visibility can't be checked.
    async fn withheld(&self) -> laravel::Result<BTreeSet<String>> {
        let schema = self.resource.schema();
        let declared = schema.declared();
        let (form, _) = schema.form_for(self.user).await?;
        let shown = schema.index_schema(Some(self.user), &[]).await?;
        let mut withheld = names(&serde_json::to_value((
            &declared.form,
            &declared.table.columns,
            &declared.infolist,
        ))?);
        let visible = names(&serde_json::to_value((&form, &shown.table.columns, &shown.infolist))?);
        withheld.retain(|name| !visible.contains(name));
        Ok(withheld)
    }

    /// The query of the page after `records`, the paginator of `query`'s page, if one follows.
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
            query,
            expires: now() + CURSOR_LIFETIME_SECONDS,
        })
    }

    /// The query that `cursor` continues: one of this list's, for this user, that hasn't expired.
    fn read_cursor(&self, cursor: &str) -> laravel::Result<TableQuery> {
        let user = serde_json::to_value(self.user.auth_id())?;
        laravel::crypt::decrypt::<Cursor>(cursor)
            .ok()
            .filter(|cursor| {
                cursor.panel == self.panel.path
                    && cursor.user == user
                    && cursor.resource == self.resource.identity().slug()
                    && cursor.expires >= now()
            })
            .map(|cursor| cursor.query)
            .ok_or_else(|| {
                laravel::abort_with(
                    410,
                    "The cursor has expired or belongs to another list: list the records again.",
                )
            })
    }

    /// The record whose route key is `key`, as its View page projects it (P33), in the resource's
    /// scope and under its policy's `view`, with its version token and the related records that the
    /// user may read through the interface.
    ///
    /// # Errors
    ///
    /// A `404` for a key outside the user's scope and a `403` when the policy denies it.
    pub(crate) async fn read(&self, key: &str) -> laravel::Result<ExposedRecord> {
        let owner = self
            .resource
            .authorization()
            .owner(self.user, key, RecordPage::View)
            .await?;
        let version = self.resource.reads().record_version(owner.record())?;
        let entries = self.panel.entry_resources(self.resource);
        let record = self
            .resource
            .reads()
            .view_record(Some(self.user), key, &entries)
            .await?;
        let declared = self.resource.schema().declared();
        let labels = match (self.interface.labels_values(), &record.infolist) {
            (false, _) => Map::new(),
            (true, Some(infolist)) => entry_labels(infolist)?,
            (true, None) => field_labels(&self.schema().await?.fields),
        };
        let projected = match self.exposure().represent(owner.record()).transpose()? {
            Some(represented) => Value::Object(without(represented, &self.withheld().await?)),
            None => record.record,
        };
        let mut attributes = match projected {
            Value::Object(attributes) => attributes,
            _ => Map::new(),
        };
        attributes.remove(RECORD_TITLE);
        // The edit page's record, which the View page shows without an infolist, carries the version,
        // which the client reads beside the attributes.
        if version.is_some() {
            attributes.remove("version");
        }
        let title = self.resource.identity().record_title(owner.record()).ok();
        let key = attributes
            .get(&declared.record_route_key_name)
            .and_then(text)
            .unwrap_or_else(|| key.to_owned());
        let attributes = shaped(attributes, self.exposure().excluded_fields(), &labels);
        let related = self.related(owner.record()).await?;
        Ok(ExposedRecord {
            key,
            title,
            attributes,
            version,
            related,
        })
    }

    /// The records that `record` relates through its form's relationship selects, which the user
    /// may read through the interface: of a resource that opens its reads to it and whose policy
    /// lets the user list them, within that resource's scope.
    async fn related(&self, record: &(dyn std::any::Any + Send + Sync)) -> laravel::Result<Vec<RelatedRecord>> {
        let excluded = self.exposure().excluded_fields();
        let resources = self.panel.related_resources(self.resource);
        let columns: Vec<&str> = resources.iter().map(|(column, _)| *column).collect();
        let values = self.resource.reads().record_attributes(record, &columns)?;
        let mut related = Vec::new();
        for (column, resource) in resources {
            let Some(value) = values.get(column).and_then(text) else {
                continue;
            };
            let reachable = !excluded.contains(&column)
                && resource.identity().parent_model().is_none()
                && self.interface.exposure(resource).reads
                && resource.authorization().can_view_any(Some(self.user)).await?;
            if !reachable {
                continue;
            }
            if let Some(key) = resource.identity().route_key_of(self.user, &value).await? {
                related.push(RelatedRecord {
                    field: column,
                    resource: resource.identity().slug().to_owned(),
                    key,
                });
            }
        }
        Ok(related)
    }

    /// Creates a record from `values` through the resource's own create (T55.4): its policy's
    /// `create`, its form's validation, hooks and transaction, and its write events with the
    /// request's origin.
    ///
    /// # Errors
    ///
    /// A `422` for a value of a field that a create doesn't take or invalid input, and for a
    /// resource whose create requires what a client can't fill, a `403` when the policy denies it,
    /// and a `404` for a resource that doesn't write.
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
            .store(self.user, values, &related, self.panel.writes.database_transactions)
            .await
    }

    /// Updates the fields of `values` alone on the record whose route key is `key`, through the
    /// resource's own update, when its version is still `version` (D24).
    ///
    /// # Errors
    ///
    /// As [`create`](Self::create), and a `404` for a key outside the user's scope.
    pub(crate) async fn update(
        &self,
        key: &str,
        version: Value,
        values: Map<String, Value>,
    ) -> laravel::Result<Updated> {
        let schema = self.schema().await?;
        let mut values = self.input(values, &schema.update)?;
        save_alone(values.keys().cloned().collect());
        values.insert("version".to_owned(), version);
        let related = self.panel.related_resources(self.resource);
        let updated = self
            .writes()?
            .update(
                self.user,
                key,
                values,
                &related,
                self.panel.writes.database_transactions,
            )
            .await?;
        match updated {
            Update::Saved(saved) => {
                crate::collaboration::sync::settle_attachments(self.panel, self.resource, &saved).await;
                Ok(Updated::Saved(saved))
            }
            Update::Conflict(mut conflict) => {
                let (_, access) = self.resource.schema().form_for(self.user).await?;
                access.hide_in(&mut conflict.theirs);
                let excluded = self.exposure().excluded_fields();
                conflict.theirs.retain(|name, _| !is_excluded(name, excluded));
                Ok(Updated::Stale {
                    values: conflict.theirs,
                    version: conflict.version,
                })
            }
        }
    }

    /// Deletes the record whose route key is `key` as the panel's `DeleteAction` does: in the
    /// resource's scope, locked, under its policy's `delete`, into the trash when the resource
    /// soft-deletes, with its hooks, events and log. With `version`, the locked record must still be
    /// at it, as the client read it.
    ///
    /// # Errors
    ///
    /// A `404` for a key outside the user's scope, a `403` when the policy denies it or the table is
    /// read-only for the user and no record page offers the delete, and a `409` for a record that a
    /// save changed since `version`.
    pub(crate) async fn delete(&self, key: &str, version: Option<&str>) -> laravel::Result<()> {
        resources::refuse_read_only(self.resource, self.user, DeleteAction::NAME, resources::Run::Record).await?;
        let related = self.panel.related_resources(self.resource);
        self.resource
            .actions()
            .run_action(
                self.user,
                key,
                DeleteAction::NAME,
                Map::new(),
                version,
                &related,
                self.panel.writes.database_transactions,
            )
            .await?;
        Ok(())
    }

    /// Checks a [`delete`](Self::delete) of the record whose route key is `key` as the delete checks
    /// it, and deletes nothing.
    ///
    /// # Errors
    ///
    /// As [`delete`](Self::delete) fails.
    pub(crate) async fn check_delete(&self, key: &str) -> laravel::Result<()> {
        precognition::check(self.delete(key, None)).await
    }

    /// The action named `name` that the interface opens and that runs on what `run` names: a record
    /// action on one key, a bulk action on a selection, and an action of the resource on none. A
    /// name that both a record action and a bulk action carry, as `delete`, is the bulk action's
    /// for a selection.
    ///
    /// # Errors
    ///
    /// A `404` for an action that the interface doesn't open, or doesn't open on what `run` names.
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

    /// The route keys of the records that `run` runs `action` on, as the run resolves them: the
    /// record's key, none for an action of the resource, or a selection's, without repeats, or of
    /// every record that its search and filters match in the user's scope but those it excepts, up
    /// to the table's `max_selectable_records`, or [`MAX_QUEUED_RECORDS`] for a queued action.
    ///
    /// # Errors
    ///
    /// A `422` for a selection of more records than that, for one of every record of an action that
    /// requires their versions, which a client reads one record at a time, and for a search or a
    /// filter that the list doesn't offer.
    pub(crate) async fn keys(&self, action: &ExposedAction, run: &RunOn) -> laravel::Result<Vec<String>> {
        let selection = match run {
            RunOn::Record { key, .. } => return Ok(vec![key.clone()]),
            RunOn::Resource => return Ok(Vec::new()),
            RunOn::Records { selection, .. } => selection,
        };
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
                let request = ListRequest {
                    read: read.clone(),
                    search: search.clone(),
                    filters: filters.clone(),
                    ..ListRequest::default()
                };
                let query = client_query(&self.schema().await?, &self.resource.schema().declared().table, request)?;
                (Selection::All { except: except.clone() }, query)
            }
        };
        let max = match action.is_queued {
            true => MAX_QUEUED_RECORDS,
            false => self.resource.schema().declared().table.max_selectable_records,
        };
        selection
            .resolve_up_to(self.resource, self.user, query, max)
            .await?
            .ok_or_else(|| {
                InvalidInput::new()
                    .with("selection", format!("The selection holds more than {max} records."))
                    .into()
            })
    }

    /// The titles of the records whose route keys are `keys`, up to `limit` of them, each found in
    /// the user's scope and under the policy's `view`, as a confirmation names them.
    ///
    /// # Errors
    ///
    /// A `404` for a key outside the user's scope, and a `403` when the policy denies one.
    pub(crate) async fn titles(&self, keys: &[String], limit: usize) -> laravel::Result<Vec<String>> {
        let mut titles = Vec::new();
        for key in keys.iter().take(limit) {
            let owner = self
                .resource
                .authorization()
                .owner(self.user, key, RecordPage::View)
                .await?;
            titles.push(self.resource.identity().record_title(owner.record())?);
        }
        Ok(titles)
    }

    /// Checks a run of `action` on `keys` with `input` as the run checks it, its policy, its
    /// records' versions and its input's rules, and runs nothing, so that a client never asks the
    /// user to confirm a run that would fail.
    ///
    /// # Errors
    ///
    /// As [`run_action`](Self::run_action) fails.
    pub(crate) async fn check_action(
        &self,
        action: &ExposedAction,
        run: &RunOn,
        keys: &[String],
        input: Map<String, Value>,
    ) -> laravel::Result<()> {
        self.refuse_read_only(action).await?;
        let related = self.panel.related_resources(self.resource);
        let actions = self.resource.actions();
        let transactions = self.panel.writes.database_transactions;
        precognition::check(async {
            match run {
                RunOn::Record { key, version } => actions
                    .run_action(
                        self.user,
                        key,
                        &action.name,
                        input,
                        version.as_deref(),
                        &related,
                        transactions,
                    )
                    .await
                    .map(drop),
                RunOn::Resource => actions
                    .run_record_less_action(self.user, &action.name, input, &related)
                    .await
                    .map(drop),
                RunOn::Records { versions, .. } => {
                    self.stale_versions(keys, versions).await?;
                    actions
                        .run_bulk_action(
                            self.user,
                            &action.name,
                            &[],
                            BTreeMap::new(),
                            input,
                            &related,
                            transactions,
                        )
                        .await
                        .map(drop)
                }
            }
        })
        .await
    }

    /// Runs `action` on `keys`, which [`keys`](Self::keys) resolved for `run`, with `input`, through
    /// the resource's own runs (see [`ResourceActions`](crate::ResourceActions)): its policy and
    /// `authorize` per record, its rate limit, its input's rules, its transaction, its events and its
    /// log. A queued action's run is checked and queued, and runs on the queue.
    ///
    /// # Errors
    ///
    /// A `404` for a key outside the user's scope, a `403` for a run that the policy or the action
    /// denies, or of a table that is read-only for the user, a `409` for a record whose version is
    /// stale, a `422` for invalid input, a `423` for an action that asks for the user's password, a
    /// `406` for an action that answers with a file or opens a page, and a `429` over the action's
    /// rate limit.
    pub(crate) async fn run_action(
        &self,
        action: &ExposedAction,
        run: RunOn,
        keys: Vec<String>,
        input: Map<String, Value>,
    ) -> laravel::Result<Ran> {
        self.refuse_read_only(action).await?;
        let slug = self.resource.identity().slug().to_owned();
        let related = self.panel.related_resources(self.resource);
        let actions = self.resource.actions();
        let transactions = self.panel.writes.database_transactions;
        match run {
            RunOn::Record { key, version } => {
                let mut result = actions
                    .run_action(
                        self.user,
                        &key,
                        &action.name,
                        input,
                        version.as_deref(),
                        &related,
                        transactions,
                    )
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
                let result = actions
                    .run_record_less_action(self.user, &action.name, input, &related)
                    .await?;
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
                        .run_bulk_action(
                            self.user,
                            &action.name,
                            &[],
                            BTreeMap::new(),
                            input.clone(),
                            &related,
                            transactions,
                        )
                        .await?;
                    let records = keys.len();
                    let run = QueuedRun::bulk(self.user, (&slug, &action.name, &action.label), keys, versions, input);
                    let batch = actions.queue_run(self.user, run).await?;
                    return Ok(Ran::Queued {
                        batch,
                        label: action.label.clone(),
                        records,
                    });
                }
                let outcome = actions
                    .run_bulk_action(self.user, &action.name, &keys, versions, input, &related, transactions)
                    .await?;
                Ok(Ran::Outcome(outcome))
            }
        }
    }

    /// Refuses with a `403` a run of `action` when the table is read-only for the user and no page
    /// besides it offers the action, as the panel's own runs do, and with a `423` one that asks for
    /// the user's password, which a client can't give.
    async fn refuse_read_only(&self, action: &ExposedAction) -> laravel::Result<()> {
        if action.requires_password_confirmation {
            return Err(laravel::abort_with(
                423,
                "This action asks for the user's password, which only the panel's pages take: run it there.",
            ));
        }
        let run = match action.target {
            ActionTarget::Record => resources::Run::Record,
            ActionTarget::Resource => resources::Run::NoRecord,
            ActionTarget::Records => resources::Run::Selection,
        };
        resources::refuse_read_only(self.resource, self.user, &action.name, run).await
    }

    /// Refuses with a `409` a bulk run of records whose `versions`, as a client read them, a save
    /// changed since: a client's run of the selection checks them all before it runs, where the
    /// panel's skips each such record.
    async fn stale_versions(&self, keys: &[String], versions: &BTreeMap<String, String>) -> laravel::Result<()> {
        for key in keys {
            let Some(sent) = versions.get(key) else {
                continue;
            };
            let owner = self
                .resource
                .authorization()
                .owner(self.user, key, RecordPage::View)
                .await?;
            let current = self.resource.reads().record_version(owner.record())?;
            if current.as_ref().is_some_and(|current| version_text(current) != *sent) {
                return Err(laravel::abort_with(
                    409,
                    format!("The record `{key}` changed since its version was read."),
                ));
            }
        }
        Ok(())
    }

    fn writes(&self) -> laravel::Result<&'a dyn crate::ResourceWrites<U>> {
        self.resource.writes().ok_or_else(|| laravel::abort(404))
    }

    /// `values` as the form's input, once each names a field of `schema`, a write's JSON Schema, or
    /// mapped from the interface's own input when the resource declares one.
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
        match invalid.is_empty() {
            true => Ok(values),
            false => Err(invalid.into()),
        }
    }
}

/// The records that `search` finds across `resources` for `user`, each through `interface`, by
/// resource in their order: P12's global search of each that opts into it, without the columns
/// that the interface keeps out. The search is trimmed and cut to 1,000 characters, the resources
/// search four at a time within two seconds, and one that runs over is left out and logged.
///
/// # Errors
///
/// Fails when a resource's search fails.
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

/// The table's query that `request` asks for, once each part is one that `schema`'s list offers,
/// as `table` declares it: a tab by its name, a filter by its name, a sort by a sortable column, a
/// group by its name, a search of a list that searches, and a page size up to [`MAX_PER_PAGE`].
/// Unlike the panel's list, which drops what it doesn't offer, a client hears what it asked for
/// wrong.
fn client_query(
    schema: &ExposedSchema,
    table: &crate::schema::Table,
    request: ListRequest,
) -> laravel::Result<TableQuery> {
    let mut invalid = InvalidInput::new();
    let mut query = TableQuery::default();
    if let Some(read) = request.read {
        match table.tabs.iter().any(|tab| tab.name == read) {
            true => {
                query.filters.insert(TAB.to_owned(), FilterValue::One(read));
            }
            false => {
                invalid.add("read", format!("`{read}` isn't a tab of these records' list."));
            }
        }
    }
    if let Some(group) = request.group {
        let level = crate::table::sort::parse_levels(&group).into_iter().next();
        match level.filter(|level| table.groups.iter().any(|offered| offered.name == level.name)) {
            Some(level) => query.group = Some(level),
            None => {
                invalid.add("group", format!("These records can't be grouped by `{group}`."));
            }
        }
    }
    if let Some(search) = request.search.filter(|search| !search.trim().is_empty()) {
        match schema.is_searchable {
            true => query.search = Some(search),
            false => {
                invalid.add("search", "These records can't be searched.");
            }
        }
    }
    let offered = schema.filters.get("properties").and_then(Value::as_object);
    for (name, value) in request.filters {
        if name == TAB || !offered.is_some_and(|offered| offered.contains_key(&name)) {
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
    match invalid.is_empty() {
        true => Ok(query),
        false => Err(invalid.into()),
    }
}

/// The page size for a client that asks for `requested`: the largest that the list offers up to
/// both it and [`MAX_PER_PAGE`], or else the smallest that it offers.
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

/// The labels of the values of the table's columns that name them, by column and then by value.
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

/// The labels of the values of the View page's entries that name them, by entry and then by value,
/// as [`column_labels`] reads a table's: an entry's own, never those of the entries that a
/// repeatable entry nests.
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

/// The labels of the values of the fields whose JSON Schemas list their options, by field and then
/// by value, for a View page that shows the form.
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

/// Each `{ value, label }` of a column's or an entry's `labels`, as a label by its value's text.
fn value_labels(entries: &[Value]) -> Map<String, Value> {
    entries
        .iter()
        .filter_map(|entry| Some((text(entry.get("value")?)?, entry.get("label")?.clone())))
        .collect()
}

/// A row's or a record's attributes as a client reads them: without those that the interface keeps
/// out, and an enumerated value with its label.
fn shaped(attributes: Map<String, Value>, excluded: &[&str], labels: &Map<String, Value>) -> Map<String, Value> {
    attributes
        .into_iter()
        .filter(|(name, _)| !name.starts_with('$') && !is_excluded(name, excluded))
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

/// The names of the fields, columns and entries in a schema's JSON: each named component's own, never
/// those of the components that a list or a repeatable entry nests.
fn names(schema: &Value) -> BTreeSet<String> {
    fn collect(value: &Value, names: &mut BTreeSet<String>) {
        match value {
            Value::Object(component) => match component.get("name").and_then(Value::as_str) {
                Some(name) => {
                    names.insert(name.to_owned());
                }
                None => component.values().for_each(|value| collect(value, names)),
            },
            Value::Array(items) => items.iter().for_each(|item| collect(item, names)),
            _ => {}
        }
    }
    let mut names = BTreeSet::new();
    collect(schema, &mut names);
    names
}

/// A representation's attributes without those that `withheld` names, or none for one that isn't an
/// object.
fn without(represented: Value, withheld: &BTreeSet<String>) -> Map<String, Value> {
    match represented {
        Value::Object(mut attributes) => {
            attributes.retain(|name, _| !withheld.contains(name));
            attributes
        }
        _ => Map::new(),
    }
}

/// Whether an attribute, a column or a relation's column as `author.name`, is one that `excluded`
/// keeps out.
fn is_excluded(name: &str, excluded: &[&str]) -> bool {
    let column = name.split_once('.').map_or(name, |(column, _)| column);
    excluded.contains(&name) || excluded.contains(&column)
}

/// `result`, refused with a `406` when it is a download's, whose file only a page's link takes.
fn refuse_download(result: ActionResult) -> laravel::Result<ActionResult> {
    match result.is_pending_download() {
        true => Err(laravel::abort_with(
            406,
            "This action answers with a file, which only the panel's pages download: run it there.",
        )),
        false => Ok(result),
    }
}

/// A key or a value as text: a string as it is, and a number or a boolean as it prints.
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
            Value::Object(shaped(row, &["fee"], &labels)),
            json!({ "title": "Rust", "stage": { "value": "in_review", "label": "In review" } })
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
    fn a_representation_leaves_out_what_the_user_may_not_see_and_the_interface_keeps_out() {
        let declared = json!([
            { "components": [{ "component": "Section", "children": [
                { "component": "TextInput", "name": "title" },
                { "component": "TextInput", "name": "fee" },
                { "component": "Repeater", "name": "speakers", "children": [{ "component": "TextInput", "name": "bio" }] },
            ] }] },
            [{ "name": "title" }, { "name": "reviewer_notes" }],
        ]);
        let shown = json!([
            { "components": [{ "component": "TextInput", "name": "title" }, { "component": "TextInput", "name": "fee" }] },
            [{ "name": "title" }],
        ]);
        let mut withheld = names(&declared);
        assert_eq!(
            withheld,
            BTreeSet::from(["title", "fee", "speakers", "reviewer_notes"].map(String::from))
        );
        let visible = names(&shown);
        withheld.retain(|name| !visible.contains(name));
        let represented = json!({ "title": "Rust", "fee": 300, "reviewer_notes": "Too long", "bio": "Kept" });
        assert_eq!(
            Value::Object(shaped(without(represented, &withheld), &["fee"], &Map::new())),
            json!({ "title": "Rust", "bio": "Kept" })
        );
        assert!(without(json!("a title"), &withheld).is_empty());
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
