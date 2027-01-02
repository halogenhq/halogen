//! A resource's records as one user reaches them, for the code of the application and its plugins, the
//! HTTP API and the tools for AI: what the panel's pages let the user read, write and run, through the
//! same policies, query scope, form, hooks and events.
//!
//! [`AnyPanel::records`](crate::AnyPanel::records) opens them:
//!
//! ```ignore
//! let panel = halogen::panel::<User>().await?;
//! let orders = panel.records(&user, "orders").await?;
//! let order = orders.read("12").await?;
//! let values = Map::from_iter([("status".to_owned(), json!("shipped"))]);
//! orders.update("12", order.version, values).await?;
//! ```
//!
//! A refusal is a [`ResourceError`], which `?` turns into the response that a page gives.

mod card;
mod error;
mod files;
mod query;
pub(crate) mod schema;
pub(crate) mod search;
pub(crate) mod shape;

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use laravel::http::StatusCode;
use laravel::queue::BatchId;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub(crate) use self::card::{CARD_ROWS, told_record};
pub use self::error::{ResourceError, StaleRecord};
pub(crate) use self::files::{HeldFile, file_places};
pub use self::query::ListQuery;
use self::query::{is_blank, refuse_value, table_query};
pub use self::schema::{ActionTarget, ExposedAction, ExposedField, ExposedSchema};
pub(crate) use self::schema::{DescribedRecords, ExposedActions, exposed_schema};
use self::shape::{
    column_labels, entry_labels, field_labels, labelled, shaped, text, with_every_column, withheld_title,
};
use crate::action::run::RunInput;
use crate::action::{
    ActionName, ActionResult, BulkCheck, BulkOutcome, DeleteAction, MAX_QUEUED_RECORDS, QueuedRun, Selection,
};
use crate::broadcast::gathered;
use crate::entries::infolist::InfolistSpec;
use crate::entries::{reading_every_path, reading_paths};
use crate::events::FieldChange;
use crate::form::item_passwords::ItemPasswords;
use crate::http::precognition::{self, Precognition};
use crate::offered;
use crate::panel::AnyPanel;
use crate::resource::decisions::ReadRecord;
use crate::resource::engine::aggregates::{Aggregated, Aggregation};
use crate::resource::pages::{refuse_read_only, table_schema};
use crate::resource::unseen::{Unseen, shows_relation};
use crate::resource::{
    Conflict, Exposure, Narrowing, PageReader, Preview, ProgramReader, RecordAbility, RunsOn, SavedRecord,
    SchemaAnswer, Seen, TableQuery, UnreadQuery, Update, Write, WriteKind, shown_lenses,
};
use crate::schema::props::{ColumnSummaries, RecordGroup, TableSummaries};
use crate::schema::{CardRole, EditSuggestion, EditSuggestions, PEEKS, ProposalInput, RECORD_TITLE, RECORD_VERSION};
use crate::table::spec::TableSpec;
use crate::version::{ExpectedVersion, version_text};
use crate::{PanelUser, Resource, ResourcePage};

/// The most records that one page of [`UserRecords::list`] holds, whatever the table's page sizes.
pub const MAX_PER_PAGE: u64 = 50;

const CURSOR_LIFETIME_SECONDS: i64 = 3_600;

// The records that a refused run names by title, before it counts the rest.
const STALE_TITLES: usize = 3;

// The characters of a record's description line, before an ellipsis.
const DESCRIPTION_CHARACTERS: usize = 160;

/// Who reads and writes through a [`UserRecords`], which decides what the resource opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Interface {
    /// The application's own code, to which the whole resource is open.
    Program,
    Ai,
    Api,
}

impl Interface {
    pub(crate) fn exposure<U>(self, resource: &dyn Resource<U>) -> &Exposure {
        match self {
            Self::Program => resource.schema().program_access(),
            Self::Ai => resource.schema().ai_access(),
            Self::Api => resource.schema().api_access(),
        }
    }

    // A model reads a label best, where a script compares the value alone.
    const fn labels_values(self) -> bool {
        matches!(self, Self::Ai)
    }
}

enum Held<'a, U> {
    Borrowed(&'a dyn Resource<U>),
    Shared(Arc<dyn Resource<U>>),
}

/// The records of one resource as one user reaches them, which
/// [`AnyPanel::records`](crate::AnyPanel::records) opens.
///
/// Each call asks the resource's policy as the panel's pages do, keeps to its query scope and to the
/// request's tenant, and shows and writes the fields that the user sees. A write runs the resource's
/// hooks, dispatches its events and checks the form's rules.
///
/// `check_delete` and `check_run` answer what the call without `check_` would, and write nothing.
pub struct UserRecords<'a, U> {
    panel: &'a AnyPanel<U>,
    user: &'a U,
    resource: Held<'a, U>,
    interface: Interface,
    /// Where the HTTP API serves the resource's records, under which each file of one has its address.
    address: Option<&'a str>,
}

impl<U: PanelUser> fmt::Debug for UserRecords<'_, U> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("UserRecords")
            .field("resource", &self.resource().identity().slug())
            .field("interface", &self.interface)
            .finish_non_exhaustive()
    }
}

/// A page of [`UserRecords::list`].
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct RecordList {
    /// The page's records, in the list's order.
    pub records: Vec<ListedRecord>,
    /// How many records match, however the list pages them. None for a store that doesn't count its records.
    pub count: Option<u64>,
    /// Whether more records match than `count`: the most that the list counts up to, or 10,000 where its pages
    /// count none.
    pub is_count_capped: bool,
    /// The [`cursor`](ListQuery::cursor) of the next page, which lasts an hour, or none on the last.
    pub next: Option<String>,
    /// The groups of the page's records, when the query asks for a group.
    pub groups: Option<Vec<RecordGroup>>,
    /// The summaries of the page and of every record that matches, when the query asks for them.
    pub summaries: Option<TableSummaries>,
}

/// A record of a [`RecordList`], with the values of the list's columns.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct ListedRecord {
    /// The record's route key.
    pub key: String,
    /// The record's title.
    pub title: Option<String>,
    /// The values of the columns that the user sees, by name.
    pub attributes: Map<String, Value>,
    /// The record's version, where an action that requires versions may run on it: the version that
    /// its run sends back, as the list's own selection does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<Value>,
}

/// A record as its View page shows it to the user.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct RecordValues {
    /// The record's route key.
    pub key: String,
    /// The record's title.
    pub title: Option<String>,
    /// The values of the infolist's entries, or else of the form's fields, by name.
    pub attributes: Map<String, Value>,
    /// The record's version, which a write carries so that it never overwrites another's. None for a
    /// resource without a version check.
    pub version: Option<Value>,
    /// The records that its foreign keys name, of those that the user reaches.
    pub related: Vec<RelatedRecord>,
}

/// A record that a foreign key of a [`RecordValues`] names.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct RelatedRecord {
    /// The foreign key's column.
    pub field: &'static str,
    /// The slug of the related record's resource.
    pub resource: String,
    /// The related record's route key.
    pub key: String,
}

/// A record that a create or an update wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct WrittenRecord {
    /// The record's route key, which the write may have changed.
    pub key: String,
    /// The record's title.
    pub title: Option<String>,
}

/// What [`UserRecords::run`] runs an action on.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum RunTarget {
    /// One record.
    Record {
        /// The record's route key.
        key: String,
        /// The version at which the run expects the record, or none to run whatever it is.
        version: Option<Value>,
    },
    /// The resource as a whole, on no record.
    Resource,
    /// The records of a selection, as a bulk action.
    Records {
        /// The records.
        selection: RecordSelection,
        /// The version at which the run expects each record, by route key.
        versions: BTreeMap<String, Value>,
    },
}

/// The records of a bulk action's run.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum RecordSelection {
    /// Those of these route keys.
    Keys(Vec<String>),
    /// Every record that the list matches, as a [`ListQuery`] narrows it.
    All {
        /// A tab of the list, by name.
        tab: Option<String>,
        /// A lens of the resource, by name, in place of a tab.
        lens: Option<String>,
        /// Words that each record matches.
        search: Option<String>,
        /// The filters' values, by name.
        filters: Map<String, Value>,
        /// The route keys of the records to leave out.
        except: Vec<String>,
    },
}

/// What a run did.
#[derive(Debug)]
#[non_exhaustive]
pub enum RunResult {
    /// The action ran on one record or on none.
    Ran(ActionResult),
    /// The bulk action ran, with its outcome on each record.
    Outcome(BulkOutcome),
    /// The action runs on the queue.
    #[non_exhaustive]
    Queued {
        /// The batch of its jobs.
        batch: BatchId,
        /// The action's label.
        label: String,
        /// How many records it runs on.
        records: usize,
    },
}

// A page as the HTTP API answers it, a paginator with its links.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PaginatedRecords {
    pub(crate) page: Value,
    pub(crate) groups: Option<Vec<RecordGroup>>,
    pub(crate) summaries: Option<TableSummaries>,
}

// What a list offers, with the query that a client asks of it.
struct Asked {
    schema: ExposedSchema,
    query: TableQuery,
}

pub(crate) struct DescribedRecord {
    pub(crate) title: String,
    pub(crate) description: Option<String>,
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

impl<'a, U: PanelUser> UserRecords<'a, U> {
    pub(crate) fn open(panel: &'a AnyPanel<U>, user: &'a U, resource: Arc<dyn Resource<U>>) -> Self {
        Self {
            panel,
            user,
            resource: Held::Shared(resource),
            interface: Interface::Program,
            address: None,
        }
    }

    pub(crate) fn through(
        panel: &'a AnyPanel<U>,
        user: &'a U,
        resource: &'a dyn Resource<U>,
        interface: Interface,
    ) -> Self {
        Self {
            panel,
            user,
            resource: Held::Borrowed(resource),
            interface,
            address: None,
        }
    }

    /// The same records, whose files read as addresses under `address`, theirs in the HTTP API.
    pub(crate) fn at(self, address: &'a str) -> Self {
        Self {
            address: Some(address),
            ..self
        }
    }

    fn resource(&self) -> &dyn Resource<U> {
        match &self.resource {
            Held::Borrowed(resource) => *resource,
            Held::Shared(resource) => &**resource,
        }
    }

    fn exposure(&self) -> &Exposure {
        self.interface.exposure(self.resource())
    }

    /// What the list, a create, an update and the actions take, for the user: their fields, filters and
    /// sorts, with the JSON Schema of each value.
    ///
    /// # Errors
    ///
    /// [`NotFound`](ResourceError::NotFound) for the records of a relation manager.
    pub async fn schema(&self) -> Result<ExposedSchema, ResourceError> {
        Ok(self.described().await?)
    }

    async fn described(&self) -> laravel::Result<ExposedSchema> {
        let mut described = self
            .resource()
            .schema()
            .exposed_schema(self.user, self.exposure())
            .await?;
        for action in &mut described.actions {
            if let Some(key) = crate::action::builtin_label_key(&action.name, &action.label) {
                action.label = self.panel.trans(key, &[]);
            }
        }
        Ok(described)
    }

    // The lens that `request` reads, if any, what its list or else the resource's offers, and the query. What that list
    // doesn't offer is invalid.
    async fn asked(&self, mut request: ListQuery) -> laravel::Result<(Option<Arc<dyn Resource<U>>>, Asked)> {
        let lenses = shown_lenses(self.resource(), self.user).await?;
        let lenses: Vec<&str> = lenses.into_iter().map(|lens| lens.name()).collect();
        let lens = self.lens(&mut request, &lenses);
        let list = self.over(lens.as_ref());
        let schema = list.described().await?;
        let resource = list.resource();
        let tabs = table_schema(resource, Some(self.user)).await?.tabs;
        let (query, mut invalid) = table_query(&schema, &tabs, &lenses, request);
        if !query.filters.is_empty() {
            for name in resource.reads().unread_filters(self.user, &query).await? {
                refuse_value(&mut invalid, &schema, &name);
            }
        }
        if !invalid.is_empty() {
            return Err(invalid.into());
        }
        Ok((lens, Asked { schema, query }))
    }

    // The lens that `request` names, taken out of it. One that isn't among the user's `lenses`, or that comes with a
    // tab, stays for `table_query` to refuse.
    fn lens(&self, request: &mut ListQuery, lenses: &[&str]) -> Option<Arc<dyn Resource<U>>> {
        let named = request.lens.as_deref().filter(|_| request.tab.is_none());
        let lens = named
            .filter(|name| lenses.contains(name))
            .and_then(|name| self.resource().lens(name))?;
        request.lens = None;
        Some(lens)
    }

    fn over<'b>(&'b self, lens: Option<&'b Arc<dyn Resource<U>>>) -> UserRecords<'b, U> {
        let resource = lens.map_or(self.resource(), |lens| &**lens);
        UserRecords {
            address: self.address,
            ..UserRecords::through(self.panel, self.user, resource, self.interface)
        }
    }

    /// A page of the records that `query` asks for, as the resource's list shows them.
    ///
    /// # Errors
    ///
    /// [`Invalid`](ResourceError::Invalid) for what the list doesn't offer, and
    /// [`Forbidden`](ResourceError::Forbidden) for a user who may not list the records.
    pub async fn list(&self, query: ListQuery) -> Result<RecordList, ResourceError> {
        Ok(self.listed(query).await?)
    }

    async fn listed(&self, mut request: ListQuery) -> laravel::Result<RecordList> {
        let Some(cursor) = request.cursor.take() else {
            let summaries = request.summaries;
            let (lens, asked) = self.asked(request).await?;
            return self.over(lens.as_ref()).read_page(asked, summaries).await;
        };
        let asks = request.search.is_some()
            || request.tab.is_some()
            || request.lens.is_some()
            || !request.filters.is_empty()
            || request.sort.is_some()
            || request.group.is_some()
            || request.per_page.is_some();
        if asks {
            return Err(InvalidInput::new()
                .with("cursor", "A cursor reads on the list it came from: send it alone.")
                .into());
        }
        let cursor = self.read_cursor(&cursor)?;
        let lens = cursor.lens.as_deref().and_then(|name| self.resource().lens(name));
        let list = self.over(lens.as_ref());
        let asked = Asked {
            schema: list.described().await?,
            query: cursor.query,
        };
        list.read_page(asked, request.summaries).await
    }

    async fn read_page(&self, asked: Asked, summaries: bool) -> laravel::Result<RecordList> {
        let Asked { schema, query } = asked;
        let kept_out = self.kept_out();
        let withheld = self.exposure().excluded_fields().to_vec();
        let narrowing = Narrowing::of_client(self.interface, withheld, MAX_PER_PAGE).counting();
        let narrowing = if summaries { narrowing.summarizing() } else { narrowing };
        let index = self
            .resource()
            .reads()
            .index(Some(self.user), query.clone(), narrowing)
            .await?;
        let (count, is_count_capped) = index.matching(schema.count_limit);
        let summaries = if summaries {
            self.summaries(query.clone(), index.page_summaries).await?
        } else {
            None
        };
        let declared = with_every_column(self.resource());
        let labels = if self.interface.labels_values() {
            column_labels(&declared.table)
        } else {
            Map::new()
        };
        let names_itself = self.resource().identity().has_own_title();
        let records = index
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
                let attribute = declared
                    .record_title_attribute
                    .as_deref()
                    .filter(|attribute| !kept_out.holds(attribute));
                let computed = row
                    .remove(RECORD_TITLE)
                    .filter(|_| kept_out.is_empty() || (!names_itself && attribute.is_some()));
                let title = computed.or_else(|| row.get(attribute?).cloned());
                ListedRecord {
                    version: index.record_versions.get(&key).cloned(),
                    key,
                    title: title.as_ref().and_then(text),
                    attributes: shaped(row, &kept_out, &labels),
                }
            })
            .collect();
        let records = self.represented_rows(records).await?;
        let next = self
            .next_query(&index.records, query)
            .map(|query| self.cursor(query))
            .transpose()?;
        Ok(RecordList {
            records,
            count,
            is_count_capped,
            next,
            groups: index.groups,
            summaries,
        })
    }

    // What the list that `request` reads offers the user, or its lens. A query that the list
    // doesn't offer is invalid, as in `list`.
    pub(crate) async fn checked(
        &self,
        request: ListQuery,
    ) -> Result<(Option<Arc<dyn Resource<U>>>, ExposedSchema), ResourceError> {
        let (lens, asked) = self.asked(request).await?;
        Ok((lens, asked.schema))
    }

    // What `aggregation` computes over the records that `request` matches, by the names of the columns that the list
    // shows the user, without those that the interface keeps out. A name or a query that the list doesn't offer is
    // invalid, as in `list`.
    pub(crate) async fn aggregate(
        &self,
        request: ListQuery,
        aggregation: Aggregation,
    ) -> Result<Aggregated, ResourceError> {
        let (lens, asked) = self.asked(request).await?;
        let list = self.over(lens.as_ref());
        let withheld = self.exposure().excluded_fields().to_vec();
        Ok(list
            .resource()
            .reads()
            .aggregate(self.user, asked.query, aggregation, withheld)
            .await?)
    }

    pub(crate) async fn paginated(
        &self,
        request: ListQuery,
        page: Option<u64>,
    ) -> Result<PaginatedRecords, ResourceError> {
        let (summaries, cursor) = (request.summaries, request.cursor.clone());
        let (lens, Asked { mut query, .. }) = self.asked(request).await?;
        let list = self.over(lens.as_ref());
        let declared = list.resource().schema().declared();
        (query.page, query.cursor) = (page, cursor);
        let kept_out = self.kept_out();
        let narrowing = Narrowing::of_client(self.interface, self.exposure().excluded_fields().to_vec(), MAX_PER_PAGE);
        let narrowing = if summaries { narrowing.summarizing() } else { narrowing };
        let index = list
            .resource()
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
            let mut listed: Vec<Map<String, Value>> = rows
                .drain(..)
                .map(|row| match row {
                    Value::Object(row) => row,
                    _ => Map::new(),
                })
                .collect();
            if self.exposure().representation.is_none() {
                list.link_images(&declared.record_route_key_name, &mut listed).await?;
            }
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
        Ok(PaginatedRecords {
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
            .resource()
            .reads()
            .summaries(Some(self.user), query, withheld)
            .await?;
        Ok((all.is_some() || page.is_some()).then_some(TableSummaries { page, all }))
    }

    // The rows of a list whose records read as a representation, each as it reads, without those that the user may list
    // but not view.
    async fn represented_rows(&self, records: Vec<ListedRecord>) -> laravel::Result<Vec<ListedRecord>> {
        if self.exposure().representation.is_none() {
            return Ok(records);
        }
        let keys: Vec<String> = records.iter().map(|record| record.key.clone()).collect();
        let mut represented = self.represented(&keys, &self.withheld().await?).await?;
        let kept_out = self.kept_out();
        Ok(records
            .into_iter()
            .filter_map(|record| {
                let attributes = represented.remove(&record.key)?;
                Some(ListedRecord {
                    attributes: shaped(attributes, &kept_out, &Map::new()),
                    ..record
                })
            })
            .collect())
    }

    // The page's records are read in one query, by their keys, rather than one each.
    async fn represented(
        &self,
        keys: &[String],
        withheld: &Unseen,
    ) -> laravel::Result<BTreeMap<String, Map<String, Value>>> {
        let records = self.resource().authorization().viewable(self.user, keys).await?;
        // A `visible_with` may read what the View page loads with its record, which the host's type never sees here.
        let infolist = self.resource().schema().infolist();
        let viewed = if infolist.is_some_and(InfolistSpec::has_record_checks) {
            let entries = self.panel.entry_resources(self.resource());
            let reads = self.resource().reads();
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
        withheld: &Unseen,
    ) -> laravel::Result<Option<Map<String, Value>>> {
        let Some(represented) = self.exposure().represent(record).transpose()? else {
            return Ok(None);
        };
        let Value::Object(mut represented) = represented else {
            return Ok(Some(Map::new()));
        };
        let schema = self.resource().schema();
        let names: Vec<String> = represented.keys().cloned().collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let attributes = self.resource().reads().record_attributes(record, &names)?;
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

    async fn withheld(&self) -> laravel::Result<Unseen> {
        Unseen::of(self.panel, self.resource(), self.user).await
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
            resource: self.resource().identity().slug().to_owned(),
            lens: self.resource().navigation().lens().map(|lens| lens.name().to_owned()),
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
                    && cursor.resource == self.resource().identity().slug()
                    && cursor
                        .lens
                        .as_deref()
                        .is_none_or(|lens| self.resource().lens(lens).is_some())
                    && cursor.expires >= now()
            })
            .ok_or_else(|| {
                laravel::abort_with(
                    410,
                    "The cursor has expired or belongs to another list: list the records again.",
                )
            })
    }

    /// The record of `key`, as its View page shows it.
    ///
    /// # Errors
    ///
    /// [`NotFound`](ResourceError::NotFound) for a record outside the user's scope, and
    /// [`Forbidden`](ResourceError::Forbidden) for one that they may not view.
    pub async fn read(&self, key: &str) -> Result<RecordValues, ResourceError> {
        Ok(self.viewed(key).await?)
    }

    async fn viewed(&self, key: &str) -> laravel::Result<RecordValues> {
        if self.exposure().representation.is_some() {
            return self.read_represented(key).await;
        }
        let entries = self.panel.entry_resources(self.resource());
        let read = self.resource().reads().view_record(Some(self.user), key, &entries);
        let seen = match self.address {
            Some(_) => reading_every_path(read).await?,
            None => reading_paths(read).await?,
        };
        let labels = match (self.interface.labels_values(), seen.infolist()) {
            (false, _) => Map::new(),
            (true, Some(infolist)) => {
                let schema = self.resource().schema();
                let answer = SchemaAnswer {
                    infolist: infolist.clone(),
                    ..schema.schema_answer(Some(self.user)).await?
                };
                match &schema.schema_for(&answer).infolist {
                    Some(infolist) => entry_labels(infolist)?,
                    None => Map::new(),
                }
            }
            (true, None) => field_labels(&self.described().await?.fields),
        };
        let files = Arc::clone(seen.files());
        let read = self.for_program(seen).await?;
        let held = read.read().clone();
        let mut answer = self.answer(key, read, &labels).await?;
        self.link_files(held.record(), &files, &mut answer).await?;
        Ok(answer)
    }

    // The View page left out what its infolist, or else its form on the record, hides from the user.
    async fn for_program(&self, mut seen: Seen<PageReader>) -> laravel::Result<Seen<ProgramReader>> {
        let drawn = match seen.take_values() {
            Value::Object(attributes) => attributes,
            _ => Map::new(),
        };
        let attributes = self.uncomputed(seen.record(), drawn).await?;
        Ok(Seen::program(
            seen.into_read(),
            Value::Object(attributes),
            &self.kept_out(),
        ))
    }

    // The host's type reads the record with what the View page loads for it. The page itself isn't drawn, since it fails
    // where a `visible_with` reads a relation whose records the user may not view.
    async fn read_represented(&self, key: &str) -> laravel::Result<RecordValues> {
        let (reads, authorization) = (self.resource().reads(), self.resource().authorization());
        let entries = self.panel.entry_resources(self.resource());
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
        let access = self.resource().schema().record_form_access(self.user, &record).await?;
        access.unseen().leave_out_of(&mut attributes);
        let read = Seen::program(ReadRecord::new(record), Value::Object(attributes), &self.kept_out());
        self.answer(key, read, &Map::new()).await
    }

    async fn answer(
        &self,
        key: &str,
        read: Seen<ProgramReader>,
        labels: &Map<String, Value>,
    ) -> laravel::Result<RecordValues> {
        let record = read.record();
        let version = self.resource().reads().page_version(record).await?;
        let title = self.title_of(record).ok();
        let related = self.related(record).await?;
        let mut attributes = read.into_values();
        attributes.remove(RECORD_TITLE);
        attributes.remove(PEEKS);
        // The client reads the version beside the attributes.
        attributes.remove(RECORD_VERSION);
        let key = attributes
            .get(self.resource().identity().record_route_key_name())
            .and_then(text)
            .unwrap_or_else(|| key.to_owned());
        let attributes = labelled(attributes, labels);
        Ok(RecordValues {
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
        let schema = self.resource().schema();
        let names = values.keys().map(String::as_str);
        let names: Vec<&str> = names.filter(|name| schema.attribute_schema(name).is_some()).collect();
        let own = self.resource().reads().record_attributes(record, &names)?;
        let mut kept = own.clone();
        if let Some(passwords) = ItemPasswords::of(schema.form_fields())? {
            passwords.hide(&mut kept, &own);
        }
        match schema.infolist() {
            Some(infolist) => infolist.leave_out_rejected(record, &own, &mut kept)?,
            // The fill hook may mask what it changes.
            None => {
                for name in self.resource().reads().changed_by_fill(record, &values).await? {
                    kept.remove(&name);
                }
            }
        }
        let mut withheld = self.withheld().await?;
        withheld.add_paths(&schema.computed_entries());
        let mut own = withheld.left_out_of(Value::Object(kept));
        let relations = self.resource().schema().entry_relations();
        for (name, value) in values {
            if relations.iter().any(|(relation, _)| shows_relation(&name, relation)) {
                own.insert(name, value);
            }
        }
        Ok(own)
    }

    fn kept_out(&self) -> Unseen {
        Unseen::excluding(self.resource(), self.exposure().excluded_fields())
    }

    fn title_of(&self, record: &crate::ErasedRecord<'_>) -> laravel::Result<String> {
        match self.exposure().excluded_fields() {
            [] => self.resource().identity().record_title(record),
            excluded => withheld_title(self.resource(), record, excluded),
        }
    }

    async fn related(&self, record: &crate::ErasedRecord<'_>) -> laravel::Result<Vec<RelatedRecord>> {
        let kept_out = self.kept_out();
        let resources = self.panel.related_resources(self.resource());
        if resources.is_empty() {
            return Ok(Vec::new());
        }
        let withheld = self.withheld().await?;
        let fields = self.resource().schema().form_fields();
        let morphs: Vec<_> = fields
            .into_iter()
            .filter_map(|field| Some((field, field.morph()?.kind)))
            .collect();
        let columns: Vec<&str> = resources
            .iter()
            .map(|(column, _)| *column)
            .chain(morphs.iter().map(|(_, kind)| *kind))
            .collect();
        let values = self.resource().reads().record_attributes(record, &columns)?;
        let mut related = Vec::new();
        for (column, resource) in resources {
            // A polymorphic relation's key is of the record that its type names.
            if let Some((field, _)) = morphs.iter().find(|(field, _)| field.name() == column)
                && field
                    .record_options_in(&values)
                    .and_then(crate::resource::RecordOptions::model)
                    .is_none_or(|model| model != resource.identity().model())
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

    /// Creates a record from `values`, by the name of each field of the form.
    ///
    /// # Errors
    ///
    /// [`Invalid`](ResourceError::Invalid) for a value that the form's rules refuse, for a field that the
    /// user can't write, and for a form that requires a file, which only the panel's pages take.
    pub async fn create(&self, values: Map<String, Value>) -> Result<WrittenRecord, ResourceError> {
        let values = self.create_values(values).await?;
        let related = self.panel.related_resources(self.resource());
        let write = Write::unversioned(WriteKind::Program, values);
        let saved = self.writes()?.store(self.user, write, &related).await?;
        self.written(saved).await
    }

    // The save's own title may come from a field that the exposure keeps out. None for a record that the save moved out of
    // what the user may read.
    async fn written(&self, saved: SavedRecord) -> Result<WrittenRecord, ResourceError> {
        let title = match self.exposure().excluded_fields() {
            [] => saved.title,
            _ => match self.titles(std::slice::from_ref(&saved.key), 1).await {
                Ok(titles) => titles.into_iter().next(),
                Err(ResourceError::NotFound | ResourceError::Forbidden(_)) => None,
                Err(error) => return Err(error),
            },
        };
        Ok(WrittenRecord { key: saved.key, title })
    }

    /// The version of the record of `key` that a write sends back. None for a resource without a version check, and for a
    /// record that left what the user may read.
    pub(crate) async fn version(&self, key: &str) -> Result<Option<Value>, ResourceError> {
        let authorization = self.resource().authorization();
        match authorization.owner(self.user, ResourcePage::View(key)).await {
            Ok(record) => Ok(self.resource().reads().page_version(&record).await?),
            Err(error) if matches!(error.status().as_u16(), 403 | 404) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    /// What [`create`](Self::create) answers of `values`, without creating the record: the policy, the
    /// form's rules and the records that its relationships choose.
    ///
    /// # Errors
    ///
    /// As [`create`](Self::create).
    pub async fn check_create(&self, values: Map<String, Value>) -> Result<(), ResourceError> {
        let values = self.create_values(values).await?;
        let related = self.panel.related_resources(self.resource());
        let write = Write::checking(WriteKind::Program, values);
        stopped(self.writes()?.store(self.user, write, &related).await.map(drop))
    }

    // The values of a create, by the name of each field of the form, which a form that requires a file refuses.
    async fn create_values(&self, values: Map<String, Value>) -> Result<Map<String, Value>, ResourceError> {
        let schema = self.described().await?;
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
        Ok(self.input(values, &schema.create)?)
    }

    /// Saves the fields of `values` on the record of `key`, and leaves the others as they are. Without a
    /// `version`, it saves whatever another save wrote since.
    ///
    /// # Errors
    ///
    /// [`Stale`](ResourceError::Stale) when the record isn't at `version`,
    /// [`Refused`](ResourceError::Refused) when its form is locked, and otherwise as
    /// [`create`](Self::create).
    pub async fn update(
        &self,
        key: &str,
        version: Option<Value>,
        values: Map<String, Value>,
    ) -> Result<WrittenRecord, ResourceError> {
        self.save(key, ExpectedVersion::of_program(version), values).await
    }

    // An `update` over the version that a request or a program names.
    pub(crate) async fn save(
        &self,
        key: &str,
        version: ExpectedVersion,
        values: Map<String, Value>,
    ) -> Result<WrittenRecord, ResourceError> {
        let schema = self.described().await?;
        let mut values = self.input(values, &schema.update)?;
        self.take_links(key, &mut values).await?;
        let write = Write::new(WriteKind::Program, values, version);
        let related = self.panel.related_resources(self.resource());
        let updated = self.writes()?.update(self.user, key, write, &related).await?;
        match updated {
            Update::Saved(saved) => {
                crate::collaboration::sync::settle_attachments(self.panel, self.resource(), &saved).await;
                self.written(saved).await
            }
            Update::Conflict(conflict) => Err(self.stale(conflict).await?),
        }
    }

    /// What [`update`](Self::update) answers of `values` on the record of `key`, without saving them: the
    /// policy, the form's lock, its rules and the records that its relationships choose. A save since
    /// `version` is no conflict until the update runs.
    ///
    /// # Errors
    ///
    /// As [`update`](Self::update).
    pub async fn check_update(
        &self,
        key: &str,
        version: Option<Value>,
        values: Map<String, Value>,
    ) -> Result<(), ResourceError> {
        let schema = self.described().await?;
        let values = self.input(values, &schema.update)?;
        let write = Write {
            version: ExpectedVersion::of_program(version),
            ..Write::checking(WriteKind::Program, values)
        };
        let related = self.panel.related_resources(self.resource());
        match self.writes()?.update(self.user, key, write, &related).await {
            Ok(Update::Conflict(conflict)) => Err(self.stale(conflict).await?),
            checked => stopped(checked.map(drop)),
        }
    }

    // A save that overtook the version of an update, with what the record holds now of what the user may read.
    async fn stale(&self, mut conflict: Conflict) -> Result<ResourceError, ResourceError> {
        let access = self.resource().schema().field_access(self.user).await?;
        access.unseen().leave_out_of(&mut conflict.theirs);
        let kept_out = self.kept_out();
        conflict.theirs.retain(|name, _| !kept_out.holds(name));
        let label = self.resource().identity().model_label();
        let message = self.panel.trans("actions.changed_since_opened", &[("label", &label)]);
        let stale = StaleRecord::new(message, Some(conflict.version));
        Ok(ResourceError::Stale(Box::new(stale.holding(conflict.theirs))))
    }

    /// What [`create`](Self::create) would write from `values`, as its event would carry it, without
    /// writing it: the rules, the policy and the resource's `mutate_before_create` run, and its other
    /// hooks don't.
    ///
    /// # Errors
    ///
    /// As [`create`](Self::create).
    pub(crate) async fn preview_create(&self, values: Map<String, Value>) -> Result<Vec<FieldChange>, ResourceError> {
        let schema = self.described().await?;
        let values = self.input(values, &schema.create)?;
        let related = self.panel.related_resources(self.resource());
        let write = Write::unversioned(WriteKind::Program, values);
        match self.writes()?.preview(self.user, None, write, &related).await? {
            Preview::Changes(changes) => Ok(changes),
            Preview::Conflict(_) => Err(laravel::Error::msg("a create's preview met a version").into()),
        }
    }

    /// What [`update`](Self::update) would write, as [`preview_create`](Self::preview_create) tells a
    /// create's.
    ///
    /// # Errors
    ///
    /// As [`update`](Self::update).
    pub(crate) async fn preview_update(
        &self,
        key: &str,
        version: ExpectedVersion,
        values: Map<String, Value>,
    ) -> Result<Vec<FieldChange>, ResourceError> {
        let schema = self.described().await?;
        let values = self.input(values, &schema.update)?;
        let related = self.panel.related_resources(self.resource());
        let write = Write::new(WriteKind::Program, values, version);
        match self.writes()?.preview(self.user, Some(key), write, &related).await? {
            Preview::Changes(changes) => Ok(changes),
            Preview::Conflict(conflict) => Err(self.stale(conflict).await?),
        }
    }

    /// Those of `values` that the form takes without a field of the record's, under their labels.
    pub(crate) async fn extra_inputs(&self, values: &Map<String, Value>) -> Result<Vec<ProposalInput>, ResourceError> {
        let extra = self.resource().schema().extra_inputs();
        if !values.keys().any(|name| extra.contains(&name.as_str())) {
            return Ok(Vec::new());
        }
        let fields = self.described().await?.fields;
        Ok(extra
            .into_iter()
            .filter_map(|name| {
                let label = fields
                    .iter()
                    .find(|field| field.name == name)
                    .map(|field| field.label.clone());
                Some(ProposalInput {
                    field: name.to_owned(),
                    label: label.unwrap_or_else(|| name.to_owned()),
                    value: values.get(name)?.clone(),
                    component: None,
                })
            })
            .collect())
    }

    /// The values of the user's form of the record of `key`, or of a create without one, that the model
    /// may read: those of the fields that the write takes from the user through AI, but secrets.
    ///
    /// # Errors
    ///
    /// When the resource's schema fails to build.
    pub(crate) async fn shared_values(
        &self,
        key: Option<&str>,
        values: Map<String, Value>,
    ) -> Result<Map<String, Value>, ResourceError> {
        let schema = self.described().await?;
        let takes = if key.is_some() { &schema.update } else { &schema.create };
        let empty = Map::new();
        let properties = takes.get("properties").and_then(Value::as_object).unwrap_or(&empty);
        Ok(values
            .into_iter()
            .filter(|(name, _)| properties.get(name).is_some_and(|property| !is_write_only(property)))
            .map(|(name, mut value)| {
                leave_out_secrets(&mut value, &properties[&name]);
                (name, value)
            })
            .collect())
    }

    /// Checks values that the assistant suggests for the user's form of the record of `key`, or of a
    /// create without one, as that form's input beside the rest of its `values`, which the browser sent.
    /// Each names a field that the write takes from the user, or an item's field by its path, as
    /// `chapters.2.title`. Nothing is saved: the user accepts a suggestion into the form, and saves it.
    ///
    /// # Errors
    ///
    /// [`Invalid`](ResourceError::Invalid) for a field that the user can't fill, hidden, locked or kept
    /// from AI, for an item that the form doesn't hold, and for a value that the field's rules refuse. A
    /// key that the user may not edit fails as [`update`](Self::update) does.
    pub(crate) async fn check_suggestions(
        &self,
        key: Option<&str>,
        values: Map<String, Value>,
        suggested: Vec<(String, Value)>,
    ) -> Result<EditSuggestions, ResourceError> {
        let schema = self.described().await?;
        let takes = if key.is_some() { &schema.update } else { &schema.create };
        let empty = Map::new();
        let properties = takes.get("properties").and_then(Value::as_object).unwrap_or(&empty);
        let mut input: Map<String, Value> = values
            .into_iter()
            .filter(|(name, _)| properties.contains_key(name))
            .collect();
        let mut invalid = InvalidInput::new();
        let mut suggestions = Vec::new();
        for (path, value) in suggested {
            let name = path.split('.').next().unwrap_or_default();
            if !properties.contains_key(name) {
                invalid.add(path.clone(), format!("`{name}` isn't a field that the user may fill."));
                continue;
            }
            let label = schema
                .fields
                .iter()
                .find(|field| field.name == name)
                .map_or_else(|| name.to_owned(), |field| field.label.clone());
            if !place(&mut input, &path, value.clone()) {
                invalid.add(path.clone(), format!("`{path}` isn't an item of the user's form."));
                continue;
            }
            suggestions.push(EditSuggestion {
                field: path,
                label,
                value,
            });
        }
        if !invalid.is_empty() {
            return Err(invalid.into());
        }
        let only = suggestions.iter().map(|suggestion| suggestion.field.clone()).collect();
        let write = Write {
            check: Some(Precognition::of_fields(only)),
            ..Write::unversioned(WriteKind::Program, input)
        };
        let related = self.panel.related_resources(self.resource());
        let checked = match key {
            Some(key) => self.writes()?.update(self.user, key, write, &related).await.map(drop),
            None => self.writes()?.store(self.user, write, &related).await.map(drop),
        };
        stopped(checked)?;
        Ok(EditSuggestions {
            resource: self.resource().identity().slug().to_owned(),
            key: key.map(|key| Value::String(key.to_owned())),
            suggestions,
        })
    }

    /// Deletes the record of `key`, as the resource's `DeleteAction` does. Without a `version`, it deletes
    /// the record whatever another save wrote.
    ///
    /// # Errors
    ///
    /// [`Stale`](ResourceError::Stale) when the record isn't at `version`, and
    /// [`Forbidden`](ResourceError::Forbidden) when the policy's `delete` refuses the user.
    pub async fn delete(&self, key: &str, version: Option<&Value>) -> Result<(), ResourceError> {
        Ok(self.deleted(key, version, RunInput::default()).await?)
    }

    /// What [`delete`](Self::delete) answers, without deleting the record.
    ///
    /// # Errors
    ///
    /// As [`delete`](Self::delete).
    pub async fn check_delete(&self, key: &str, version: Option<&Value>) -> Result<(), ResourceError> {
        Ok(precognition::check(self.deleted(key, version, RunInput::checking(Map::new()))).await?)
    }

    // `input` checks the delete alone when it is a check.
    async fn deleted(&self, key: &str, version: Option<&Value>, input: RunInput) -> laravel::Result<()> {
        let version = ExpectedVersion::of_program(version.cloned());
        refuse_read_only(self.resource(), self.user, DeleteAction::NAME, RunsOn::Record(key)).await?;
        let related = self.panel.related_resources(self.resource());
        self.resource()
            .actions()
            .run_action(self.user, key, DeleteAction::NAME, input, &version, &related)
            .await?;
        Ok(())
    }

    /// Runs the action named `name` on `target` with `input`, the values of its modal.
    ///
    /// # Errors
    ///
    /// [`NotFound`](ResourceError::NotFound) when no action of that name runs on `target`,
    /// [`Forbidden`](ResourceError::Forbidden) when the user may not run it,
    /// [`Stale`](ResourceError::Stale) when a record isn't at its version, and
    /// [`Failed`](ResourceError::Failed) for an action that asks for a password, opens a URL, downloads
    /// a file, requires one or reveals values, which only the panel's pages run.
    pub async fn run(
        &self,
        name: &str,
        target: RunTarget,
        input: Map<String, Value>,
    ) -> Result<RunResult, ResourceError> {
        let action = self.action(name, &target).await?;
        let keys = self.keys(&action, &target).await?;
        self.run_action(&action, target, keys, input, true).await
    }

    /// What [`run`](Self::run) answers of the call itself, without running the action, and the action as
    /// the user is offered it.
    ///
    /// # Errors
    ///
    /// As [`run`](Self::run).
    pub async fn check_run(
        &self,
        name: &str,
        target: &RunTarget,
        input: Map<String, Value>,
    ) -> Result<ExposedAction, ResourceError> {
        let action = self.action(name, target).await?;
        let keys = self.keys(&action, target).await?;
        self.check_action(&action, target, &keys, input).await?;
        Ok(action)
    }

    pub(crate) async fn action(&self, name: &str, run: &RunTarget) -> Result<ExposedAction, ResourceError> {
        let target = match run {
            RunTarget::Record { .. } => ActionTarget::Record,
            RunTarget::Resource => ActionTarget::Resource,
            RunTarget::Records { .. } => ActionTarget::Records,
        };
        self.described()
            .await?
            .actions
            .into_iter()
            .find(|action| action.name == name && action.target == target)
            .ok_or(ResourceError::NotFound)
    }

    pub(crate) async fn keys(&self, action: &ExposedAction, run: &RunTarget) -> Result<Vec<String>, ResourceError> {
        let selection = match run {
            RunTarget::Record { key, .. } => return Ok(vec![key.clone()]),
            RunTarget::Resource => return Ok(Vec::new()),
            RunTarget::Records { selection, .. } => selection,
        };
        let mut lens = None;
        let (selection, query) = match selection {
            RecordSelection::Keys(keys) => (Selection::Keys(keys.clone()), TableQuery::default()),
            RecordSelection::All { .. } if action.requires_version => {
                return Err(InvalidInput::new()
                    .with(
                        "selection",
                        "This action runs on the records whose versions it sends: select them by their keys.",
                    )
                    .into());
            }
            RecordSelection::All {
                tab,
                lens: named,
                search,
                filters,
                except,
            } => {
                // A page reads a blank filter as none, which would widen the selection.
                let blank = filters.iter().filter(|(_, value)| is_blank(value));
                let names: Vec<String> = blank.map(|(name, _)| format!("filters.{name}")).collect();
                if !names.is_empty() {
                    return Err(unread_selection(&UnreadQuery { names }).into());
                }
                let request = ListQuery {
                    tab: tab.clone(),
                    lens: named.clone(),
                    search: search.clone(),
                    filters: filters.clone(),
                    ..ListQuery::default()
                };
                let (read, asked) = self.asked(request).await?;
                lens = read;
                (Selection::All { except: except.clone() }, asked.query)
            }
        };
        let list = self.over(lens.as_ref());
        let list = list.resource();
        let max = if action.is_queued {
            MAX_QUEUED_RECORDS
        } else {
            list.schema().declared().table.max_selectable_records
        };
        let keys = match selection.resolve(list, self.user, query, max).await {
            Err(error) => match error.downcast_ref::<UnreadQuery>() {
                Some(unread) => return Err(unread_selection(unread).into()),
                None => return Err(error.into()),
            },
            Ok(keys) => keys,
        };
        keys.ok_or_else(|| {
            InvalidInput::new()
                .with("selection", format!("The selection holds more than {max} records."))
                .into()
        })
    }

    // The title of each record of `keys`, JSON values of the model's key, that the user may view, `None` for one that they
    // may not, or that isn't there. One query reads them.
    pub(crate) async fn viewable_titles(&self, keys: &[Value]) -> Result<Vec<Option<String>>, ResourceError> {
        let records = self.resource().reads().viewable_records(self.user, keys).await?;
        Ok(records
            .iter()
            .map(|record| record.as_ref().map(|record| self.title_of(record)).transpose())
            .collect::<laravel::Result<_>>()?)
    }

    pub(crate) async fn titles(&self, keys: &[String], limit: usize) -> Result<Vec<String>, ResourceError> {
        let mut titles = Vec::new();
        for key in keys.iter().take(limit) {
            let owner = self
                .resource()
                .authorization()
                .owner(self.user, ResourcePage::View(key))
                .await?;
            titles.push(self.title_of(&owner)?);
        }
        Ok(titles)
    }

    // The title of each record of `keys`, with the first line of what the list's card shows under it: a column of the
    // record's own, which the user sees wherever it shows and the interface doesn't keep out.
    pub(crate) async fn described_titles(&self, keys: &[String]) -> Result<Vec<DescribedRecord>, ResourceError> {
        let column = self.card_description().await?;
        let mut described = Vec::new();
        for key in keys {
            let owner = self
                .resource()
                .authorization()
                .owner(self.user, ResourcePage::View(key))
                .await?;
            let description = match column.as_deref() {
                Some(column) => self
                    .resource()
                    .reads()
                    .record_attributes(&owner, &[column])?
                    .get(column)
                    .and_then(Value::as_str)
                    .and_then(first_line),
                None => None,
            };
            described.push(DescribedRecord {
                title: self.title_of(&owner)?,
                description,
            });
        }
        Ok(described)
    }

    async fn card_description(&self) -> laravel::Result<Option<String>> {
        let schema = self.resource().schema();
        let shown = schema.schema_for(&schema.schema_answer(Some(self.user)).await?);
        let Some(name) = shown
            .table
            .columns
            .into_iter()
            .find(|column| column.card == Some(CardRole::Description))
            .map(|column| column.name)
        else {
            return Ok(None);
        };
        if name.contains('.') || self.kept_out().holds(&name) || self.withheld().await?.holds(&name) {
            return Ok(None);
        }
        Ok(Some(name))
    }

    // What the bulk action would take of the records whose route keys are `keys`, without running it.
    pub(crate) async fn check_bulk(&self, action: &ExposedAction, keys: &[String]) -> Result<BulkCheck, ResourceError> {
        Ok(self
            .resource()
            .actions()
            .check_bulk_action(self.user, &action.name, keys)
            .await?)
    }

    // A client never asks the user to confirm a run that would fail.
    pub(crate) async fn check_action(
        &self,
        action: &ExposedAction,
        run: &RunTarget,
        keys: &[String],
        input: Map<String, Value>,
    ) -> Result<(), ResourceError> {
        self.refuse_run(action, run).await?;
        let related = self.panel.related_resources(self.resource());
        let actions = self.resource().actions();
        let input = RunInput::checking(input);
        precognition::check(async {
            match run {
                RunTarget::Record { key, version } => {
                    let version = ExpectedVersion::of_program(version.clone());
                    actions
                        .run_action(self.user, key, &action.name, input, &version, &related)
                        .await
                        .map(drop)
                }
                RunTarget::Resource => actions
                    .run_record_less_action(self.user, &action.name, input)
                    .await
                    .map(drop),
                RunTarget::Records { versions, .. } => {
                    self.stale_versions(keys, versions).await?;
                    actions
                        .run_bulk_action(self.user, &action.name, &[], BTreeMap::new(), input)
                        .await
                        .map(drop)
                }
            }
        })
        .await?;
        Ok(())
    }

    // The outcome names records only where the caller `reads` them.
    pub(crate) async fn run_action(
        &self,
        action: &ExposedAction,
        run: RunTarget,
        keys: Vec<String>,
        input: Map<String, Value>,
        reads: bool,
    ) -> Result<RunResult, ResourceError> {
        self.refuse_run(action, &run).await?;
        let slug = self.resource().identity().slug().to_owned();
        let related = self.panel.related_resources(self.resource());
        let actions = self.resource().actions();
        match run {
            RunTarget::Record { key, version } => {
                let version = ExpectedVersion::of_program(version);
                let mut result = actions
                    .run_action(self.user, &key, &action.name, RunInput::new(input), &version, &related)
                    .await?;
                if let Some(pending) = result.take_pending_queue() {
                    let label = pending.label;
                    let run = QueuedRun::record(self.user, (&slug, &action.name, &label), key, version, pending.input)
                        .options(pending.options);
                    let batch = actions.queue_run(self.user, run).await?;
                    return Ok(RunResult::Queued {
                        batch,
                        label,
                        records: 1,
                    });
                }
                Ok(RunResult::Ran(result))
            }
            RunTarget::Resource => {
                let mut result = actions
                    .run_record_less_action(self.user, &action.name, RunInput::new(input))
                    .await?;
                if let Some(pending) = result.take_pending_queue() {
                    let label = pending.label;
                    let run = QueuedRun::record_less(self.user, (&slug, &action.name, &label), pending.input)
                        .options(pending.options);
                    let batch = actions.queue_run(self.user, run).await?;
                    return Ok(RunResult::Queued {
                        batch,
                        label,
                        records: 0,
                    });
                }
                Ok(RunResult::Ran(result))
            }
            RunTarget::Records { versions, .. } => {
                // A client's run checks every version before any record runs, where the panel's
                // skips each record that changed; one that changes between this check and its lock
                // is still skipped as stale.
                self.stale_versions(&keys, &versions).await?;
                let versions = versions_of_program(&keys, &versions);
                let withholds_titles = !reads || !self.exposure().excluded_fields().is_empty();
                if action.is_queued {
                    // A run on no record checks the input and counts the run against the rate limit;
                    // the queue's jobs then run it on the selected records.
                    actions
                        .run_bulk_action(
                            self.user,
                            &action.name,
                            &[],
                            BTreeMap::new(),
                            RunInput::new(input.clone()),
                        )
                        .await?;
                    let records = keys.len();
                    let mut run =
                        QueuedRun::bulk(self.user, (&slug, &action.name, &action.label), keys, versions, input)
                            .naming_viewed();
                    if withholds_titles {
                        run = run.withholding_titles();
                    }
                    let batch = actions.queue_run(self.user, run).await?;
                    return Ok(RunResult::Queued {
                        batch,
                        label: action.label.clone(),
                        records,
                    });
                }
                let input = RunInput::new(input).naming_viewed(true);
                let run = actions.run_bulk_action(self.user, &action.name, &keys, versions, input);
                let mut outcome = gathered(run).await?;
                if withholds_titles {
                    outcome.without_titles();
                }
                Ok(RunResult::Outcome(outcome))
            }
        }
    }

    // A client can't give the password that the action asks for.
    async fn refuse_run(&self, action: &ExposedAction, run: &RunTarget) -> laravel::Result<()> {
        if action.requires_password_confirmation {
            return Err(laravel::abort_with(
                423,
                "This action asks for the user's password, which only the panel's pages take: run it there.",
            ));
        }
        if action.is_download {
            return Err(laravel::abort_with(
                406,
                "This action answers with a file, which only the panel's pages download: run it there.",
            ));
        }
        action.refuse_to_reveal()?;
        if action.requires_file {
            return Err(laravel::abort_with(
                406,
                "This action takes a file, which only the panel's pages upload: run it there.",
            ));
        }
        let on = match run {
            RunTarget::Record { key, .. } => RunsOn::Record(key),
            RunTarget::Resource => RunsOn::NoRecord,
            RunTarget::Records { .. } => RunsOn::Selection,
        };
        refuse_read_only(self.resource(), self.user, &action.name, on).await
    }

    // A client's run of the selection checks every version before it runs, where the panel's skips each such record. The
    // refusal names each record that changed, by its title, so the user knows that none of the others ran either.
    async fn stale_versions(&self, keys: &[String], versions: &BTreeMap<String, Value>) -> laravel::Result<()> {
        let mut stale = Vec::new();
        let mut version = None;
        for key in keys {
            let Some(sent) = versions.get(key) else {
                continue;
            };
            let owner = self
                .resource()
                .authorization()
                .owner(self.user, ResourcePage::View(key))
                .await?;
            let current = self.resource().reads().page_version(&owner).await?;
            if current
                .as_ref()
                .is_some_and(|current| version_text(current) != version_text(sent))
            {
                stale.push(format!("“{}”", self.title_of(&owner)?));
                version = current;
            }
        }
        let count = stale.len();
        if count == 0 {
            return Ok(());
        }
        let records = match stale.split_off(count.min(STALE_TITLES)) {
            more if more.is_empty() => stale.join(", "),
            more => self.panel.trans(
                "bulk_actions.records_and_more",
                &[("records", &stale.join(", ")), ("more", &more.len())],
            ),
        };
        let message = crate::i18n::replace(
            &self.panel.trans_choice("ai.errors.stale", count),
            &[("records", &records)],
        );
        Err(StaleRecord::new(message, version.filter(|_| count == 1)).into_error())
    }

    fn writes(&self) -> laravel::Result<&dyn crate::resource::ResourceWrites<U>> {
        self.resource().writes().ok_or_else(|| laravel::abort(404))
    }

    fn input(&self, values: Map<String, Value>, schema: &Value) -> laravel::Result<Map<String, Value>> {
        // A host's own input may take any member, which its schema then leaves open.
        let is_open =
            self.exposure().input_schema().is_some() && schema.get("additionalProperties") != Some(&false.into());
        let properties = schema.get("properties").and_then(Value::as_object);
        let mut invalid = InvalidInput::new();
        for name in values.keys().filter(|_| !is_open) {
            if !properties.is_some_and(|properties| properties.contains_key(name)) {
                let fields = offered::names("fields", properties.into_iter().flat_map(Map::keys));
                invalid.add(
                    name.clone(),
                    format!("`{name}` isn't a field that this write takes.{fields}"),
                );
            }
        }
        if !invalid.is_empty() {
            return Err(invalid.into());
        }
        self.exposure().form_values(values.clone()).unwrap_or(Ok(values))
    }
}

// A selection of every match refuses what a page of the list would ignore, which would widen it.
fn unread_selection(unread: &UnreadQuery) -> InvalidInput {
    let mut invalid = InvalidInput::new();
    for name in &unread.names {
        invalid.add(
            name.clone(),
            "The list can't read this, and the selection would hold more records without it.",
        );
    }
    invalid
}

// A check stops its write with a `204` once the input is valid, so anything else is what the write would answer.
fn stopped(checked: laravel::Result<()>) -> Result<(), ResourceError> {
    match checked {
        Err(error) if error.status() == StatusCode::NO_CONTENT => Ok(()),
        Err(error) => Err(error.into()),
        Ok(()) => Err(laravel::Error::msg("a check wrote: the write path must stop a write that checks").into()),
    }
}

// The versions that a program's run is for: whichever it has, for a record that the program names none of.
fn versions_of_program(keys: &[String], versions: &BTreeMap<String, Value>) -> BTreeMap<String, ExpectedVersion> {
    keys.iter()
        .map(|key| (key.clone(), ExpectedVersion::of_program(versions.get(key).cloned())))
        .collect()
}

fn now() -> i64 {
    laravel::now().timestamp().as_second()
}

// Puts `value` at `path` in `values`: a field's name, or an item's field under its list and index, as
// `chapters.2.title`. The item must be there already.
fn place(values: &mut Map<String, Value>, path: &str, value: Value) -> bool {
    let mut names = path.split('.');
    let Some(name) = names.next() else {
        return false;
    };
    let rest: Vec<&str> = names.collect();
    let Some((last, items)) = rest.split_last() else {
        values.insert(name.to_owned(), value);
        return true;
    };
    let mut at = match values.get_mut(name) {
        Some(at) => at,
        None => return false,
    };
    for step in items {
        let next = match at {
            Value::Array(items) => step.parse::<usize>().ok().and_then(|index| items.get_mut(index)),
            Value::Object(fields) => fields.get_mut(*step),
            _ => None,
        };
        let Some(next) = next else {
            return false;
        };
        at = next;
    }
    match at {
        Value::Object(fields) => {
            fields.insert((*last).to_owned(), value);
            true
        }
        _ => false,
    }
}

// The first line of `text` that holds more than spaces, cut to `DESCRIPTION_CHARACTERS`.
fn first_line(text: &str) -> Option<String> {
    let line = text.lines().map(str::trim).find(|line| !line.is_empty())?;
    let mut characters = line.chars();
    let cut: String = characters.by_ref().take(DESCRIPTION_CHARACTERS).collect();
    Some(if characters.next().is_some() {
        format!("{cut}…")
    } else {
        cut
    })
}

fn is_write_only(schema: &Value) -> bool {
    schema.get("writeOnly") == Some(&Value::Bool(true))
}

// Takes the secrets of a list's items, a block's data and a related record out of `value`, which `schema` describes.
fn leave_out_secrets(value: &mut Value, schema: &Value) {
    for branches in ["anyOf", "oneOf"].iter().filter_map(|key| schema.get(key)?.as_array()) {
        for branch in branches {
            if is_of(value, branch) {
                leave_out_secrets(value, branch);
            }
        }
    }
    match value {
        Value::Array(items) => {
            if let Some(schema) = schema.get("items") {
                items.iter_mut().for_each(|item| leave_out_secrets(item, schema));
            }
        }
        Value::Object(members) => {
            let Some(properties) = schema.get("properties").and_then(Value::as_object) else {
                return;
            };
            members.retain(|name, _| !properties.get(name).is_some_and(is_write_only));
            for (name, member) in members {
                if let Some(schema) = properties.get(name) {
                    leave_out_secrets(member, schema);
                }
            }
        }
        _ => {}
    }
}

// Whether `branch` may describe `value`: a block's names its type.
fn is_of(value: &Value, branch: &Value) -> bool {
    let properties = branch.get("properties").and_then(Value::as_object);
    properties.is_none_or(|properties| {
        properties
            .iter()
            .filter_map(|(name, property)| Some((name, property.get("const")?)))
            .all(|(name, constant)| value.get(name) == Some(constant))
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_description_is_the_first_line_that_holds_words_cut_to_its_length() {
        assert_eq!(
            first_line("\n  Great read.  \nThe second line."),
            Some("Great read.".to_owned())
        );
        assert_eq!(first_line(" \n\t"), None);
        let long = "é".repeat(DESCRIPTION_CHARACTERS + 1);
        assert_eq!(
            first_line(&long),
            Some(format!("{}…", "é".repeat(DESCRIPTION_CHARACTERS)))
        );
        assert_eq!(
            first_line(&long[..long.len() - 2]),
            Some("é".repeat(DESCRIPTION_CHARACTERS))
        );
    }

    #[test]
    fn a_shared_form_leaves_out_the_secrets_of_its_items_and_blocks() {
        let secret = json!({ "type": "string", "writeOnly": true });
        let item = json!({
            "type": "object",
            "properties": { "name": { "type": "string" }, "token": secret },
        });
        let block = |name: &str, data: Value| json!({ "type": "object", "properties": { "type": { "const": name }, "data": data } });
        let list = json!({ "anyOf": [{ "type": "array", "items": item }, { "type": "null" }] });
        let mut value = json!([{ "id": 1, "name": "Staging", "token": "s3cret" }]);
        leave_out_secrets(&mut value, &list);
        assert_eq!(value, json!([{ "id": 1, "name": "Staging" }]));

        let open = json!({ "type": "object", "properties": { "token": { "type": "string" } } });
        let blocks = json!({ "type": "array", "items": { "oneOf": [block("hook", item), block("quote", open)] } });
        let mut value = json!([
            { "type": "hook", "data": { "name": "Deploy", "token": "s3cret" } },
            { "type": "quote", "data": { "token": "of thanks" } },
        ]);
        leave_out_secrets(&mut value, &blocks);
        assert_eq!(
            value,
            json!([{ "type": "hook", "data": { "name": "Deploy" } }, { "type": "quote", "data": { "token": "of thanks" } }])
        );
    }

    #[test]
    fn a_suggestion_takes_a_field_or_an_item_that_is_there() {
        let Value::Object(mut values) =
            json!({ "title": "Draft", "chapters": [{ "title": "One" }, { "title": "Two" }] })
        else {
            unreachable!()
        };
        assert!(place(&mut values, "title", json!("Rust in production")));
        assert!(place(&mut values, "chapters.1.title", json!("Second")));
        assert_eq!(
            Value::Object(values.clone()),
            json!({ "title": "Rust in production", "chapters": [{ "title": "One" }, { "title": "Second" }] })
        );
        for path in ["chapters.2.title", "chapters.x.title", "tags.0.name", "title.0"] {
            assert!(
                !place(&mut values, path, json!("x")),
                "{path} takes a suggestion, with no item there"
            );
        }
    }
}
