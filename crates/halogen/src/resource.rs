use std::any::{Any, TypeId, type_name};
use std::collections::BTreeMap;
use std::fmt;
use std::future::Future;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Range;
use std::pin::Pin;
use std::sync::Arc;

use laravel::auth::{Ability, Access};
use laravel::str::Str;
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::Notification;
use crate::action::{ActionResult, BulkOutcome};
use crate::activity_log::ActivityReach;
use crate::cluster::ClusterInfo;
use crate::console::doctor::Inspection;
use crate::export::{Export, ExportRequest, QueuedExport};
use crate::form::{Field, FieldAccess, FileRules, FormData};
use crate::import::{ImportedRow, Importer, QueuedImport};
use crate::navigation::Badge;
use crate::page::SubNavigationPage;
use crate::relation_manager::{ModelQuery, Owner, RelationManager, scoped_query};
use crate::schema::props::{RecordGroup, SortLevel};
use crate::schema::{self, Icon};
use crate::table::{FilterValue, MAX_FILTER_VALUES, TAB, read_filter_key};
use crate::tenancy::TenantOwnership;
use crate::widgets::WidgetConfiguration;

/// The boxed future that [`Resource`]'s methods return, of a `laravel::Result<T>`.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = laravel::Result<T>> + Send + 'a>>;

/// A model managed by a panel, which `#[halogen::resource]` implements, or the records of a
/// [`RecordStore`](crate::store::RecordStore), for which `#[halogen::resource(store = ..)]` declares a
/// [`StoreResource`](crate::store::StoreResource) that implements it.
///
/// Every method that reads or writes records checks the policy: `view_any` for `index` and
/// `matching_keys`, `view_any` and the optional `export` for `export`, `create` for `store`, `view` (or `update` when the policy has no `view`) for
/// `view_record`, `update` for `edit_record` and `update`, and the action's own `authorize` for
/// `run_action`, `run_record_less_action` and each record of `run_bulk_action`, such as `delete` for
/// the built-in `DeleteAction` and `DeleteBulkAction`. The relationship methods read the related models' records
/// through those models' resources, which the panel authorizes.
///
/// Every method that reads records reads only those of the resource's query scope, its optional
/// `query` function: a key outside it is a `404`, as a key that no record has. A write's
/// relationship select may only choose a record of the related model's resource's scope (see
/// [`update`](Resource::update)).
///
/// The writes take whether the panel wraps them in a database transaction, as
/// [`Panel::database_transactions`](crate::Panel::database_transactions) sets it. A resource may
/// override it.
///
/// The pages receive a projection of each record rather than the whole model: a row struct that
/// `#[halogen::resource]` generates, of the attributes that [`index_attributes`] and
/// [`edit_attributes`] name.
///
/// A relation manager bound to its owner record is a resource of the related records too (see
/// [`BoundRelation`](crate::relation_manager::BoundRelation)): its reads keep to the owner's related
/// records, and its policy checks are the related resource's.
pub trait Resource<U>: Send + Sync {
    /// The resource's URL segment, as in `/admin/blog-posts`.
    fn slug(&self) -> &str;
    /// The label of the resource's sidebar item.
    fn navigation_label(&self) -> &str;
    /// The icon of the resource's sidebar item, if any.
    fn navigation_icon(&self) -> Option<Icon>;
    /// The label of the sidebar group the resource's item is in, if any.
    fn navigation_group(&self) -> Option<String>;
    /// The item's place in its group, lowest first.
    fn navigation_sort(&self) -> Option<i32>;
    /// Whether the sidebar has an item for the resource, which `navigation = false` leaves out.
    fn should_register_navigation(&self) -> bool;
    /// The badge of the resource's item for `user`, when the resource has a `navigation_badge`.
    fn navigation_badge<'a>(&'a self, user: &'a U) -> Option<BoxFuture<'a, Option<Badge>>>;
    /// The resource's schema as declared, the same for every user.
    fn schema(&self) -> schema::Resource;

    /// The form of the pages as `user` may see it, and what they may do with its fields: without
    /// the fields that `visible_to` hides from them, and with those that `editable_by` keeps them
    /// from changing read-only (see [`Form::access`](crate::form::Form::access)).
    fn form_for<'a>(&'a self, user: &'a U) -> BoxFuture<'a, (schema::Form, FieldAccess)>;

    /// The create page's form as [`form_for`](Self::form_for) gives it, starting with the values of
    /// `fill`, by field, which the page's URL sets as `?fill[post_id]=12`. A value is kept when it is
    /// one of its column's, for a field that a create writes and that `user` may see and change, and
    /// the create validates it as any other input.
    fn create_form_for<'a>(
        &'a self,
        user: &'a U,
        fill: Map<String, Value>,
    ) -> BoxFuture<'a, (schema::Form, FieldAccess)> {
        let _ = fill;
        self.form_for(user)
    }

    /// The fields of the form, which the uploads of its file fields and the previews of their files
    /// read.
    fn form_fields(&self) -> Vec<&Field>;

    /// The form's actions, on its fields and in its rows of [`Actions`](crate::form::Actions),
    /// which its pages show and run (see [`FormAction`](crate::action::FormAction)).
    fn form_actions(&self) -> Vec<&crate::macro_support::FormActionEntry>;

    /// The table's record and bulk actions as `user` sees them, which the schema of every page
    /// carries: their modals without the fields that `visible_to` hides from the user, and with
    /// those that `editable_by` keeps them from changing read-only (see
    /// [`Actions::to_schema_for`](crate::action::Actions::to_schema_for)).
    fn table_actions_for<'a>(&'a self, user: &'a U) -> BoxFuture<'a, TableActions>;

    /// The actions in the header of the list or the create page, `page`, as `user` sees them, with
    /// what each is for them. The list's states also hold those of its table's toolbar actions that
    /// run on no record. None by default, as a relation manager has none.
    fn page_header_for<'a>(&'a self, user: &'a U, page: RecordLessPage) -> BoxFuture<'a, PageHeader> {
        let _ = (user, page);
        Box::pin(async { Ok(PageHeader::default()) })
    }

    /// The actions in the header of each of the resource's pages as declared, the same for every
    /// user, whose key bindings the boot checks. None by default, as a relation manager has none.
    fn page_headers(&self) -> PageHeaders {
        PageHeaders::default()
    }

    /// The model's `TypeId`, by which the panel finds the resource of a relationship's related model.
    fn model(&self) -> TypeId;

    /// What keeps the resource from booting, such as a form field it can't save or a cursor-paginated
    /// table sorted by a nullable column, each naming the resource: the panel reports them at boot.
    fn problems(&self) -> &[String];

    /// Whose the resource's records are in a panel with tenants, as `tenant` and
    /// `tenant_ownership_relationship`, or `without_tenant_scope`, declare it: the panel's boot checks
    /// it against the panel's tenants. Undeclared by default, as a relation manager's records keep to
    /// their own resource's.
    fn tenant_ownership(&self) -> TenantOwnership {
        TenantOwnership::Undeclared
    }

    /// What `halogen:doctor` checks of the resource: its model's table as the database has it, with
    /// how the resource pages, projects and authorizes. None for a relation manager's records, which
    /// their own resource covers.
    fn doctor<'a>(&'a self) -> Option<BoxFuture<'a, Inspection>>;

    /// The relationships of the form's selects, of its has-many repeaters and of the table's filters,
    /// with their related models' `TypeId`s: a select's by its foreign key column, and a repeater's
    /// and a filter's by its relation.
    fn relationships(&self) -> Vec<(&'static str, TypeId)>;

    /// The relations of the infolist's relationship entries, by name, with their related models'
    /// `TypeId`s, through whose resources the View page loads them.
    fn entry_relations(&self) -> Vec<(&'static str, TypeId)> {
        Vec::new()
    }

    /// The options of the relationship select on `field`: at most
    /// [`OPTIONS_LIMIT`](crate::form::OPTIONS_LIMIT) of the records of `related`, the related
    /// model's resource, that the select's [`RecordOptions`] find for `search`, without the record
    /// whose route key is `record` when the select ignores the record being edited. None when
    /// `field` isn't a relationship select.
    fn relationship_options<'a>(
        &'a self,
        user: &'a U,
        field: &'a str,
        related: &'a dyn Resource<U>,
        search: Option<&'a str>,
        record: Option<&'a str>,
    ) -> BoxFuture<'a, Vec<schema::SelectOption>>;

    /// The options of the records of `related` whose keys are `values`, the values of the relationship
    /// field `field`, among those that the field offers, which one `in (..)` query reads: for each
    /// value, in order, its record's option, or none when there is no such record. Each is none when
    /// `field` isn't a relationship field.
    fn relationship_options_for<'a>(
        &'a self,
        user: &'a U,
        field: &'a str,
        related: &'a dyn Resource<U>,
        values: &'a [Value],
    ) -> BoxFuture<'a, Vec<Option<schema::SelectOption>>>;

    /// The options of the select on `field` whose options depend on other fields, for `parent`,
    /// the value of the one field or a list of the fields' values in order (see
    /// [`Select::options_from`](crate::form::Select::options_from)). None when `field` isn't such a
    /// select.
    fn dependent_options<'a>(
        &'a self,
        field: &'a str,
        parent: Value,
    ) -> BoxFuture<'a, Option<Vec<schema::SelectOption>>>;

    /// This resource's records as the options of another resource's relationship: those of the
    /// user's query scope that `options` finds, ordered by their title (see [`RecordOptions`]).
    fn record_options<'a>(
        &'a self,
        user: &'a U,
        options: &'a RecordOptions,
    ) -> BoxFuture<'a, Vec<schema::SelectOption>>;

    /// The options of the records whose keys are `keys` among those that `options` finds, without its
    /// search and its limit, which one `in (..)` query reads: for each key, in order, its record's
    /// option, or none when there is no such record or the key isn't one of the model's.
    fn record_options_for<'a>(
        &'a self,
        user: &'a U,
        options: &'a RecordOptions,
        keys: &'a [Value],
    ) -> BoxFuture<'a, Vec<Option<schema::SelectOption>>>;

    /// Whether each record whose key is in `keys`, the model's keys as text, is among those that
    /// `options` finds, without its search and its limit, which one `in (..)` query counts. A key
    /// that isn't one of the model's is none.
    fn can_choose<'a>(&'a self, user: &'a U, options: &'a RecordOptions, keys: &'a [String]) -> BoxFuture<'a, bool>;

    /// The route key of the record of `user`'s query scope whose key is `key`, the model's key as
    /// text, as a relationship select holds it. None when no record of the scope has it, or the key
    /// isn't one of the model's.
    fn route_key_of<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, Option<String>>;

    /// The record whose key is `key`, a JSON value of the model's key, in a tree whose records nest
    /// under the one whose key their column `parent` holds: its route key and its parent's key, read
    /// with the row locked until the write's transaction ends, so that no other save moves it while a
    /// write checks the tree. Every record of the model counts, whatever the query scope. None when
    /// no record has the key.
    fn tree_node<'a>(&'a self, parent: &'a str, key: &'a Value) -> BoxFuture<'a, Option<(String, Value)>>;

    /// Whether the policy's `view_any` lets `user` list the records, or a guest when `user` is `None`,
    /// as a panel with [`guest_access`](crate::Panel::guest_access) asks.
    fn can_view_any<'a>(&'a self, user: Option<&'a U>) -> BoxFuture<'a, bool>;
    /// Whether the policy's `create` lets `user` create a record.
    fn can_create<'a>(&'a self, user: &'a U) -> BoxFuture<'a, bool>;
    /// Whether the resource has a create page, whose URL is a `404` without one. Every resource has
    /// one but a simple resource, which creates in its list's modal, and a store-backed resource
    /// whose store doesn't create (see [`StorePages`](crate::store::StorePages)).
    fn has_create_page(&self) -> bool {
        !self.is_simple()
    }
    /// The schema of the list page, for `user` or a guest. A relationship filter whose relation is in
    /// `related`, with the related model's resource, offers the records of that resource that the user
    /// may see; any other offers none. A guest's schema offers no action.
    fn index_schema<'a>(
        &'a self,
        user: Option<&'a U>,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, schema::Resource>;
    /// The page of the records that the query's search, filters and tab match, in its sort, within
    /// what `narrowing` keeps of them, which only a table widget narrows, for `user` or a guest, to
    /// whom no record offers an action.
    fn index<'a>(&'a self, user: Option<&'a U>, query: TableQuery, narrowing: Narrowing)
    -> BoxFuture<'a, IndexRecords>;

    /// How many records the query's search, filters and tab match, which one count query reads without
    /// listing any, as a tab's badge shows them, however the table pages, for `user` or a guest.
    fn count<'a>(&'a self, user: Option<&'a U>, query: TableQuery) -> BoxFuture<'a, u64>;

    /// The route keys of the records that the query's search, filters and tab match, but those that
    /// `except` names, at most `limit` of them, in key order. The sort and page are ignored, and so
    /// is a key of `except` that isn't one of the model's. A [`Selection`](crate::action::Selection)
    /// of every matching record resolves through it.
    fn matching_keys<'a>(
        &'a self,
        user: &'a U,
        query: TableQuery,
        except: Vec<String>,
        limit: u64,
    ) -> BoxFuture<'a, Vec<String>>;

    /// Whether the policy lets `user` export or import the resource's records, which
    /// [`ResourceAbility`] tells. False for a resource without the export or the import, as a
    /// relation manager has neither.
    fn can<'a>(&'a self, user: &'a U, ability: ResourceAbility) -> BoxFuture<'a, bool> {
        let _ = (user, ability);
        Box::pin(async { Ok(false) })
    }

    /// Whether the policy lets `user` share their saved views of the list with the team: its
    /// optional `share_views` method, after `view_any`. False without the method.
    fn can_share_views<'a>(&'a self, user: &'a U) -> BoxFuture<'a, bool> {
        let _ = user;
        Box::pin(async { Ok(false) })
    }

    /// The export of the records that the request's query selects, in its sort, or of those of the
    /// selection among them, as the file of the columns and the kind that it chooses of those that
    /// `user` may see. A `403` when the policy doesn't let `user` export them, and a `422` for a
    /// column or a kind of file that the export doesn't offer. None when the resource has no
    /// `export`, as a relation manager has none.
    fn export<'a>(&'a self, user: &'a U, request: ExportRequest) -> BoxFuture<'a, Option<Export>> {
        let _ = (user, request);
        Box::pin(async { Ok(None) })
    }

    /// Queues `export`: a job that plans it on ranges of the list's order, away from the request,
    /// since it reads the key of every record, then dispatches it as a queue batch: one job for each
    /// range of at most [`RANGE_ROWS`](crate::export::RANGE_ROWS) records, then a callback that
    /// writes the file and notifies `user`, and deletes the jobs' parts. The plan and each job check
    /// the panel's access rule and the export's ability again, and a plan that fails notifies `user`
    /// and deletes its ranges. A `404` for a resource without `export`.
    fn queue_export<'a>(&'a self, user: &'a U, export: QueuedExport) -> BoxFuture<'a, ()> {
        let _ = (user, export);
        Box::pin(async { Err(laravel::abort(404)) })
    }

    /// The disk that the export's `file_disk` named, if any, which holds its queued files.
    fn export_file_disk(&self) -> Option<&str> {
        None
    }

    /// Whether the export may run over a queue batch whatever the list's size, as a `queued` export
    /// and one that offers an XLSX file do, so that the panel needs database notifications to boot.
    fn has_queued_export(&self) -> bool {
        false
    }

    /// Queues `run`, a queued action's run that the request checked, as a batch of the resource's
    /// own jobs (see [`QueuedActions`](crate::action::QueuedActions)), and follows it among `user`'s
    /// runs. A `404` by default, as for a relation manager, whose actions run during the request.
    fn queue_run<'a>(&'a self, user: &'a U, run: crate::action::QueuedRun) -> BoxFuture<'a, ()> {
        let _ = (user, run);
        Box::pin(async { Err(laravel::abort(404)) })
    }

    /// Whether the panel's global search looks in the resource's records, as
    /// `globally_searchable_attributes` opts it in (see [`global_search`](crate::global_search)).
    fn is_globally_searchable(&self) -> bool {
        false
    }

    /// The resource's place among the globally searched resources, as `global_search_sort` sets it,
    /// before the panel's order.
    fn global_search_sort(&self) -> Option<i32> {
        None
    }

    /// The records that `search` finds for `user` in the resource's global search, under its plural
    /// model label: none when the resource isn't searchable, the policy doesn't let `user`
    /// `view_any` its records, in which case no query runs, or the search holds no term. The query
    /// reads the records of the resource's `query` scope that match each term in one of the
    /// searchable columns that `user` may see, then the resource's `modify_global_search_query`,
    /// up to its results limit, and keeps each record that the policy lets `user` `view` or
    /// `update`, linked to its View page, or else its Edit page, unless the resource's
    /// `global_search_result_url` gives another.
    fn global_search<'a>(
        &'a self,
        user: &'a U,
        search: &'a str,
    ) -> BoxFuture<'a, Option<schema::GlobalSearchResultGroup>> {
        let _ = (user, search);
        Box::pin(async { Ok(None) })
    }

    /// The CSV import that the resource's `fn import` configures. None without one, as a relation
    /// manager has none.
    fn importer(&self) -> Option<&Importer> {
        None
    }

    /// The key of the first record of `user`'s query scope whose column `column` holds `value`, which
    /// an import's relationship column writes. None when no record matches, when `value` isn't one the
    /// column holds, and when the model has no column `column`.
    fn find_key<'a>(&'a self, user: &'a U, column: &'a str, value: Value) -> BoxFuture<'a, Option<Value>> {
        let _ = (user, column, value);
        Box::pin(async { Ok(None) })
    }

    /// Writes one row of an import, `input`: updates the record of `user`'s query scope that the
    /// import's `resolve_record` column finds, by the value that its field writes, as
    /// [`update`](Self::update) does, with the columns that the file has alone, or else creates one
    /// with the import's `fill_on_create` values as [`store`](Self::store) does, with the same policy
    /// checks, validation, hooks and write events. The import's columns are written even when the form
    /// shows their fields disabled or read-only, as a URL "set on import"; a field that the user may
    /// not see or change, or that a condition hides, still writes nothing. Answers whether it wrote a
    /// record: an `update_only` import writes nothing when no record matches. A row of a queued
    /// import, `imported`, is recorded in [`IMPORTED_ROWS_TABLE`](crate::import::IMPORTED_ROWS_TABLE)
    /// in the transaction of its write. A `404` for a resource without `import`.
    fn import_row<'a>(
        &'a self,
        user: &'a U,
        input: Map<String, Value>,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
        database_transactions: bool,
        imported: Option<ImportedRow<'a>>,
    ) -> BoxFuture<'a, bool> {
        let _ = (user, input, related, database_transactions, imported);
        Box::pin(async { Err(laravel::abort(404)) })
    }

    /// Which of the rows `lines` of the import `import` were written, as
    /// [`IMPORTED_ROWS_TABLE`](crate::import::IMPORTED_ROWS_TABLE) records them. A `404` for a
    /// resource without `import`.
    fn imported_lines<'a>(&'a self, import: &'a str, lines: Range<u64>) -> BoxFuture<'a, Vec<u64>> {
        let _ = (import, lines);
        Box::pin(async { Err(laravel::abort(404)) })
    }

    /// Deletes the record of the rows that the import `import` wrote, once it has finished. A `404`
    /// for a resource without `import`.
    fn forget_imported_rows<'a>(&'a self, import: &'a str) -> BoxFuture<'a, ()> {
        let _ = import;
        Box::pin(async { Err(laravel::abort(404)) })
    }

    /// Deletes the record of the rows of every import whose id, which grows with time, is below
    /// `before`: those of the runs that failed and were never retried, once their files are past the
    /// panel's retention. Nothing for a resource without `import`.
    fn prune_imported_rows<'a>(&'a self, before: &'a str) -> BoxFuture<'a, ()> {
        let _ = before;
        Box::pin(async { Ok(()) })
    }

    /// Starts `import` as `user` on the resource's [`DurableImport`](crate::import::DurableImport)
    /// workflow, which writes its rows in queue batches and notifies `user`. Refuses the file while
    /// another import of `user`'s into the resource is running. A `404` for a resource without
    /// `import`.
    fn queue_import<'a>(&'a self, user: &'a U, import: QueuedImport) -> BoxFuture<'a, ()> {
        let _ = (user, import);
        Box::pin(async { Err(laravel::abort(404)) })
    }

    /// The record of the View page, which shows the infolist, or else the form read-only. `related`
    /// holds the resources of the [`entry_relations`](Self::entry_relations)' related models, by
    /// relation: an entry shows only the related records of that resource's `query` scope, and none
    /// to a user whom its policy doesn't allow to `view_any`. A relation without a resource there
    /// loads all of its records. A guest's record offers no action.
    fn view_record<'a>(
        &'a self,
        user: Option<&'a U>,
        key: &'a str,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, FormRecord>;
    /// The states of the entries of the infolist's lazy section whose key is `section`, of the record
    /// whose key is `key`, which the View page loads once the section shows. The record is found and
    /// authorized, and its relations loaded through `related`, as for [`view_record`](Self::view_record).
    fn lazy_entries<'a>(
        &'a self,
        user: Option<&'a U>,
        key: &'a str,
        section: &'a str,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, schema::EntryStates>;
    /// The states of the entries of the table's [`expand`](crate::table::Table::expand) on the record
    /// whose key is `key`, which the list loads as the record's row expands: `None` when the table
    /// doesn't expand. The record is found within the resource's query, under the policy's
    /// `view_any`, as the list's are.
    fn expansion<'a>(&'a self, user: Option<&'a U>, key: &'a str) -> BoxFuture<'a, Option<schema::EntryStates>>;
    /// Whether the table is read-only for `user` (see
    /// [`Table::read_only_when`](crate::table::Table::read_only_when)).
    fn is_table_read_only<'a>(&'a self, user: &'a U) -> BoxFuture<'a, bool>;
    /// The record of the edit page.
    fn edit_record<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, FormRecord>;
    /// Creates a record from `input`. `related` holds the resources of the relationships' related
    /// models, by foreign key column, as for [`update`](Self::update).
    fn store<'a>(
        &'a self,
        user: &'a U,
        input: Map<String, Value>,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
        database_transactions: bool,
    ) -> BoxFuture<'a, SavedRecord>;
    /// Updates the record from `input`. When the input carries the `version` that the edit page's
    /// record had, and the record's version has changed since, another save overtook it: nothing is
    /// written, and the result is the [`Update::Conflict`] to merge (D24).
    ///
    /// A relationship select whose column is in `related`, with the related model's resource, may
    /// only choose a record of that resource's query scope for the user, whether or not the user
    /// may list its records: any other value is a field error, and nothing is written. An update
    /// may keep the value the record holds. Any other relationship select only needs its record to
    /// exist. The policy of the resource in `related` of a has-many repeater's related model
    /// authorizes each record that the repeater creates, updates or deletes (see
    /// [`Repeater::has_many`](crate::form::Repeater::has_many)).
    fn update<'a>(
        &'a self,
        user: &'a U,
        key: &'a str,
        input: Map<String, Value>,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
        database_transactions: bool,
    ) -> BoxFuture<'a, Update>;
    /// Runs `write` in one database transaction on the model's connection, whose own transactions
    /// inside it, such as an [`update`](Self::update)'s, become savepoints: an error that `write`
    /// returns rolls it all back, and one that a write inside it returns rolls back that write alone.
    fn transaction<'a>(&'a self, write: BoxFuture<'a, ()>) -> BoxFuture<'a, ()>;
    /// Runs the record action named `action`, one of the rows' or of the edit or View page's
    /// header, on the record whose route key is `key`, with the modal's `input`, and dispatches
    /// [`ActionRan`](crate::events::ActionRan). An unknown action is a `404`, as is a key outside the
    /// query scope, an action that the record doesn't offer the user is a `403` (see
    /// [`RecordAction::authorize`](crate::action::RecordAction::authorize)), a run over the action's
    /// rate limit is a `429`, and invalid input a `422`, as is a modal's relationship select that
    /// chooses a record outside the scope of its resource in `related`, as for
    /// [`update`](Self::update).
    ///
    /// The action runs in a transaction when `database_transactions` is set, on the record read
    /// again, locked until the transaction ends, and authorized again, so that a run that came
    /// first, such as a change of owner, can't leave it to a user who may no longer run it. For an
    /// action that [requires the version](crate::action::ActionDefinition::requires_version),
    /// `version` is the record's version as the page or the row showed it: a record whose version
    /// differs is a `409` before the action runs, and a run without one isn't checked.
    #[expect(
        clippy::too_many_arguments,
        reason = "the run's record, action, input and version, its relations' resources and its transaction"
    )]
    fn run_action<'a>(
        &'a self,
        user: &'a U,
        key: &'a str,
        action: &'a str,
        input: Map<String, Value>,
        version: Option<&'a str>,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
        database_transactions: bool,
    ) -> BoxFuture<'a, ActionResult>;

    /// Runs the action named `action` that runs on no record, one of a page's header or of the
    /// table's toolbar, with the modal's `input`. An unknown action is a `404`, one that the page
    /// doesn't offer the user a `403` (see [`RecordLessAction::authorize`](crate::action::RecordLessAction::authorize)),
    /// a run over the action's rate limit a `429`, and invalid input a `422`, as for
    /// [`run_action`](Self::run_action). No record is locked, so the action opens a transaction of
    /// its own when its writes need one, as a schema page's action does. A `404` by default, as for a
    /// relation manager.
    fn run_record_less_action<'a>(
        &'a self,
        user: &'a U,
        action: &'a str,
        input: Map<String, Value>,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, ActionResult> {
        let _ = (user, action, input, related);
        Box::pin(async { Err(laravel::abort(404)) })
    }

    /// What the modal of the record action named `action` shows of the record whose route key is
    /// `key`, which the pages load as their `actionModal` prop when it opens (see
    /// [`Actions::modal`](crate::action::Actions::modal)): a footer action's reads `input`, its
    /// parent's input. The record and the action are found and authorized as for
    /// [`run_action`](Self::run_action). None by default, which is a `404`.
    fn action_modal<'a>(
        &'a self,
        user: &'a U,
        key: &'a str,
        action: &'a str,
        input: Option<Map<String, Value>>,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, schema::ActionModal> {
        let _ = (user, key, action, input, related);
        Box::pin(async { Err(laravel::abort(404)) })
    }

    /// The rules of the file field at `path` of the modal of the action named `action`, for which
    /// `user` uploads a file: a record action's on the record whose route key is `key`, or without
    /// `key`, one that runs on no record, of a page's header or of the table's toolbar. The record and
    /// the action are found and authorized as for [`run_action`](Self::run_action) and
    /// [`run_record_less_action`](Self::run_record_less_action), and a path that names no file field of
    /// the modal is a `404`. A `404` by default, as for a relation manager, whose actions take no
    /// uploads.
    fn action_upload<'a>(
        &'a self,
        user: &'a U,
        key: Option<&'a str>,
        action: &'a str,
        path: &'a str,
    ) -> BoxFuture<'a, FileRules> {
        let _ = (user, key, action, path);
        Box::pin(async { Err(laravel::abort(404)) })
    }

    /// Runs the bulk action named `action` on the records whose route keys are `keys`, with the
    /// modal's `input`, loading them [`BULK_CHUNK`](crate::macro_support::BULK_CHUNK) at a time. Each record
    /// gets its own transaction, in which it is read again, locked, and checked again against the
    /// action, as [`run_action`](Self::run_action) does, and its own
    /// [`BulkActionRan`](crate::events::BulkActionRan), so that a record whose run fails leaves the
    /// others written. An unknown action is a `404`, a run over the action's rate limit a `429`, and
    /// invalid input a `422`, as for `run_action`. The outcome holds each of `keys` once: invalid keys,
    /// keys outside the query scope and records that the action doesn't allow are rejected, and
    /// records whose run fails failed, rather than failing the run. For an action that requires
    /// versions, `versions` holds the rows' versions as the list showed them, by route key, and a
    /// record whose version differs is rejected as changed since the user selected it.
    #[expect(
        clippy::too_many_arguments,
        reason = "the run's action, selection, versions and input, its relations' resources and its transaction"
    )]
    fn run_bulk_action<'a>(
        &'a self,
        user: &'a U,
        action: &'a str,
        keys: &'a [String],
        versions: BTreeMap<String, String>,
        input: Map<String, Value>,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
        database_transactions: bool,
    ) -> BoxFuture<'a, BulkOutcome>;

    /// The relation managers of the edit and View pages, in the order of their tabs.
    fn relation_managers(&self) -> &[RelationManager<U>];

    /// The widgets above the list and the records' edit and View pages, which read the list's table
    /// query or the record's key from their context. None by default.
    fn header_widgets(&self) -> &[WidgetConfiguration<U>] {
        &[]
    }

    /// The widgets below the list and the records' edit and View pages, as
    /// [`header_widgets`](Self::header_widgets) are above them. None by default.
    fn footer_widgets(&self) -> &[WidgetConfiguration<U>] {
        &[]
    }

    /// The record whose route key is `key`, as the owner of the relation managers of `page`: one of
    /// the user's query scope, which the policy lets them `update` on the edit page and `view` on the
    /// View page, as the page itself requires. A key outside the scope is a `404`, and a denial a
    /// `403`.
    fn owner<'a>(&'a self, user: &'a U, key: &'a str, page: RecordPage) -> BoxFuture<'a, Owner>;

    /// `query`, a query of the resource's model, narrowed to the query scope of `user` or a guest, as
    /// a relation manager of the model reads its records.
    fn scope(&self, user: Option<&U>, query: ModelQuery) -> ModelQuery;

    /// What the policy says of `ability` on `record`, a record of the resource's model, as a relation
    /// manager of the model checks its records. A record of another model is a `500`.
    fn access<'a>(
        &'a self,
        user: &'a U,
        record: &'a (dyn Any + Send + Sync),
        ability: RecordAbility,
    ) -> BoxFuture<'a, Access>;

    /// What the policy's optional `revoke_ai_access` says of `user` seeing and revoking the AI access
    /// of `record`, a user of the panel, as an admin does from that user's View page: their personal
    /// access tokens and connected AI clients. Denied without the method, and for a record of
    /// another model than the resource's, which is a `500`.
    fn revoke_ai_access<'a>(&'a self, user: &'a U, record: &'a (dyn Any + Send + Sync)) -> BoxFuture<'a, Access> {
        let _ = (user, record);
        Box::pin(async { Ok(Access::from(false)) })
    }

    /// The pages of the sub-navigation of the resource's records, in order. None by default.
    fn sub_navigation(&self) -> &[SubNavigationPage<U>] {
        &[]
    }

    /// Whether the resource's pages and writes need the tenant's subscription, as
    /// `#[halogen::resource(.., requires_tenant_subscription = true)]` says, or `= false` as an
    /// exception under the panel's
    /// [`requires_tenant_subscription`](crate::Panel::requires_tenant_subscription). None follows the
    /// panel.
    fn requires_tenant_subscription(&self) -> Option<bool> {
        None
    }

    /// Whether the panel's activity log records the resource's writes, as it does unless
    /// `#[halogen::resource(.., without_activity_log)]` leaves the resource out.
    fn has_activity_log(&self) -> bool {
        true
    }

    /// The primary key, as the activity log keeps it, of the record whose route key is `key`, when
    /// the policy's `view_activity`, or else its `view`, lets `user` see the record's timeline. None
    /// when it doesn't, or when no record of the user's scope has the key.
    fn activity_subject<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, Option<String>> {
        let _ = (user, key);
        Box::pin(async { Ok(None) })
    }

    /// What `user` may reach of the records whose primary keys, as the activity log keeps them, are
    /// `keys`, in their order: the View page of each that the policy's `view` lets them see.
    fn activity_reach<'a>(&'a self, user: &'a U, keys: &'a [String]) -> BoxFuture<'a, Vec<ActivityReach>> {
        let _ = user;
        Box::pin(async move { Ok(vec![ActivityReach::Hidden; keys.len()]) })
    }

    /// Whether each record has a discussion on its View and edit pages, as
    /// `#[halogen::resource(.., discussions)]` gives it.
    fn has_discussions(&self) -> bool {
        false
    }

    /// The discussion of the record that `key` names, when the record is in `user`'s scope and the
    /// policy's `view` lets them read it, with what else the policy lets them do there. None when
    /// they may not read it, or the resource has no discussions.
    fn discussion<'a>(
        &'a self,
        user: &'a U,
        key: crate::discussions::DiscussionKey<'a>,
    ) -> BoxFuture<'a, Option<crate::discussions::RecordDiscussion>> {
        let _ = (user, key);
        Box::pin(async { Ok(None) })
    }

    /// The keys among `keys`, primary keys as the discussions keep them, of the records that still
    /// exist, which `halogen:prune` keeps the messages of.
    fn existing_keys<'a>(&'a self, keys: &'a [String]) -> BoxFuture<'a, Vec<String>> {
        Box::pin(async move { Ok(keys.to_vec()) })
    }

    /// The title of `record`, a record of the resource's model: what the resource's `record_title`
    /// gives it, which the record carries under [`RECORD_TITLE`](crate::schema::RECORD_TITLE), or else
    /// the value of its `record_title_attribute`, or its route key. A record of another model is a
    /// `500`.
    fn record_title(&self, record: &(dyn Any + Send + Sync)) -> laravel::Result<String> {
        let _ = record;
        Err(laravel::abort(500))
    }

    /// The run of the record action named `undo` on the record whose route key is `key`, under the
    /// toast of a run that it undoes (see [`ActionResult::undo`]): none when the record, as the run
    /// left it, doesn't offer it to `user`.
    ///
    /// # Errors
    ///
    /// Fails when the resource has no such record action, or one that a toast can't run, which a
    /// relation manager's rows can't offer.
    fn undo_offer<'a>(
        &'a self,
        user: &'a U,
        key: &'a str,
        undo: &'a str,
    ) -> BoxFuture<'a, Option<crate::NotificationAction>> {
        let _ = (user, key);
        Box::pin(async move {
            Err(laravel::Error::msg(format!(
                "a run offers to undo it with `{undo}`, which only a resource's own record actions can"
            )))
        })
    }

    /// Deletes `record`, a record of the resource's model, for `user`, as the resource deletes its
    /// records: through its `delete_using`, the model, or into the trash when it
    /// [soft-deletes](SoftDeletes) them, as a relation manager of the model deletes its rows. The caller runs the hooks and dispatches the events. A record of
    /// another model is a `500`.
    fn delete_model<'a>(&'a self, user: &'a U, record: &'a (dyn Any + Send + Sync)) -> BoxFuture<'a, ()> {
        let _ = (user, record);
        Box::pin(async { Err(laravel::abort(500)) })
    }

    /// The version token (D24) of `record`, a record of the resource's model, which a record page
    /// sends with its form and compares as it saves: none for a resource that checks no versions, or
    /// isn't a resource of its own, as a relation manager isn't. A record of another model is a `500`.
    fn record_version(&self, record: &(dyn Any + Send + Sync)) -> laravel::Result<Option<Value>> {
        let _ = record;
        Ok(None)
    }

    /// The record whose route key is `key`, read again inside the transaction of a write, locked until
    /// it ends, and authorized as [`owner`](Self::owner) authorizes the View page's: as another write
    /// left it, for a record page's save. A key outside the scope is a `404`, and a denial a `403`.
    fn locked_owner<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, Owner> {
        self.owner(user, key, RecordPage::View)
    }

    /// Whether the resource [soft-deletes](SoftDeletes) its records.
    fn soft_deletes(&self) -> bool {
        false
    }

    /// The route keys among `keys` of the records in the trash that the policy's `restore` lets
    /// `user` restore, within the user's query scope. None for a resource that doesn't soft-delete
    /// its records.
    fn restorable<'a>(&'a self, user: &'a U, keys: &'a [String]) -> BoxFuture<'a, Vec<String>> {
        let _ = (user, keys);
        Box::pin(async { Ok(Vec::new()) })
    }

    /// Restores the record in the trash whose route key is `key`, as
    /// [`RestoreAction`](crate::action::RestoreAction) does, with the record locked until the
    /// transaction that the caller runs it in ends (see [`transaction`](Self::transaction)): a record
    /// outside the user's query scope or the trash is a `404`, and one that the policy's `restore`
    /// refuses a `403`.
    fn restore<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, ()> {
        let _ = (user, key);
        Box::pin(async { Err(laravel::abort(404)) })
    }

    /// The model of a nested resource's parent records, or none for a resource that isn't nested.
    fn parent_model(&self) -> Option<TypeId> {
        None
    }

    /// The nested resource bound to `parent`, whose records it reads and writes alone: its slug is
    /// its path under the panel, below the parent record's. A resource that isn't nested is a `404`.
    fn nest(self: Arc<Self>, parent: ParentRecord) -> laravel::Result<Arc<dyn Resource<U>>> {
        let _ = parent;
        Err(laravel::abort(404))
    }

    /// The [`Cluster`](crate::Cluster) that the resource joins, as `cluster = WebsiteCluster` on
    /// `#[halogen::resource]` sets it, or none. A resource of a cluster has its
    /// [`slug`](Self::slug) under the cluster's, as `website/redirects`, and shows in the cluster's
    /// sub-navigation rather than the panel's navigation.
    fn cluster(&self) -> Option<ClusterInfo> {
        None
    }

    /// Whether the resource is simple, as `#[halogen::resource(simple)]` makes it: its list creates
    /// and edits its records in modals, and it has no create or edit pages, whose URLs are a `404`.
    fn is_simple(&self) -> bool {
        false
    }

    /// What the page `page` of the resource shows above its content for `user` in place of its
    /// defaults: its title, heading, subheading and last breadcrumb. None by default.
    fn page_heading<'a>(&'a self, user: &'a U, page: HeadingPage<'a>) -> BoxFuture<'a, schema::PageHeading> {
        let _ = (user, page);
        Box::pin(async { Ok(schema::PageHeading::default()) })
    }

    /// Whether [`page_heading`](Self::page_heading) reads the record on the edit and View pages,
    /// which those pages then find for it. None does by default.
    fn has_record_headings(&self) -> bool {
        false
    }
}

/// A page of a resource whose heading [`Resource::page_heading`] sets.
#[derive(Clone, Copy)]
pub enum HeadingPage<'a> {
    /// The list.
    Index,
    /// The create page.
    Create,
    /// The edit page of the record, a record of the resource's model.
    Edit(&'a (dyn Any + Send + Sync)),
    /// The View page of the record, a record of the resource's model.
    View(&'a (dyn Any + Send + Sync)),
}

impl fmt::Debug for HeadingPage<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Index => "Index",
            Self::Create => "Create",
            Self::Edit(_) => "Edit",
            Self::View(_) => "View",
        })
    }
}

/// A nested resource's parent record, which [`Resource::nest`] binds the resource to.
pub struct ParentRecord {
    /// The parent record, which its resource found in the user's query scope and authorized.
    pub record: Owner,
    /// The path of the parent record's pages under the panel, such as `meetups/12`.
    pub path: String,
    /// The breadcrumbs above the nested resource's pages: the parent's list and the parent record.
    pub breadcrumbs: Vec<schema::Breadcrumb>,
}

/// The prefix of the keys of the request's context under which a nested resource's parent record is
/// kept, by the nested resource's slug.
const NESTED_PARENT: &str = "halogen.nested_parent.";

/// Keeps in the request's context that the nested resource at `slug` is bound to the parent record
/// whose route key is `key`, so that the URLs of its records' pages name that record.
pub(crate) fn bind_parent(slug: &str, key: &str) {
    laravel::context::add_hidden(&format!("{NESTED_PARENT}{slug}"), key);
}

/// The route key of the parent record that binds the nested resource at `slug` in the current
/// request, which the URLs of its records' pages name.
///
/// # Errors
///
/// Fails outside a request under a parent record, where a URL names the parent record itself
/// through the nested resource's `url`.
pub fn nested_parent(slug: &str) -> laravel::Result<String> {
    laravel::context::Context::current()
        .and_then(|_| laravel::context::get_hidden(&format!("{NESTED_PARENT}{slug}")))
        .ok_or_else(|| {
            laravel::Error::msg(format!(
                "the pages of the nested resource `{slug}` are under a parent record: name it with the resource's \
                 `url(&parent_key, page)`"
            ))
        })
}

type ModifyFn =
    dyn Fn(Box<dyn Any + Send>, &(dyn Any + Send + Sync)) -> laravel::Result<Box<dyn Any + Send>> + Send + Sync;
type LabelFn = dyn Fn(&dyn Any) -> Option<String> + Send + Sync;

/// Which records of a related model a relationship offers as its options, and how it labels them,
/// which [`Resource::record_options`] reads from the related model's resource: the records of its
/// query scope, narrowed by the relationship's `modify_query`, whose search columns contain the
/// search, without the record being edited when the relationship ignores it, ordered by the title
/// column and labelled by it or by the relationship's `option_label`.
#[derive(Clone)]
pub struct RecordOptions {
    title: &'static str,
    search_columns: Vec<&'static str>,
    modify_query: Option<Arc<ModifyFn>>,
    option_label: Option<Arc<LabelFn>>,
    option_description: Option<Arc<LabelFn>>,
    option_image: Option<Arc<LabelFn>>,
    parent: Option<&'static str>,
    create_option_form: bool,
    edit_option_form: bool,
    ignore_record: bool,
    search: Option<String>,
    except: Option<String>,
    limit: u64,
    /// The related model, when the builder knows its type, as a dashboard's filters need to find its
    /// resource without `#[halogen::resource]`.
    model: Option<TypeId>,
}

impl RecordOptions {
    /// The first `limit` records, labelled by their `title` column, which the search looks in.
    pub fn new(title: &'static str, limit: u64) -> Self {
        Self {
            model: None,
            title,
            search_columns: Vec::new(),
            modify_query: None,
            option_label: None,
            option_description: None,
            option_image: None,
            parent: None,
            create_option_form: false,
            edit_option_form: false,
            ignore_record: false,
            search: None,
            except: None,
            limit,
        }
    }

    /// The column that orders the records and labels them, unless an `option_label` does.
    pub fn title(&self) -> &'static str {
        self.title
    }

    /// The search, which keeps the records whose search columns contain it.
    pub fn search(&self) -> Option<&str> {
        self.search.as_deref()
    }

    /// The columns that the search looks in: the title column unless `searchable_columns` sets them.
    pub fn search_columns(&self) -> &[&'static str] {
        match self.search_columns.is_empty() {
            true => std::slice::from_ref(&self.title),
            false => &self.search_columns,
        }
    }

    /// The route key of the record to leave out: the one being edited, when the relationship
    /// ignores it.
    pub fn except(&self) -> Option<&str> {
        self.except.as_deref().filter(|_| self.ignore_record)
    }

    /// In a tree, the related model's column that holds the key of the record each one sits under.
    pub fn parent(&self) -> Option<&'static str> {
        self.parent
    }

    /// The most records to read.
    pub fn limit(&self) -> u64 {
        self.limit
    }

    /// `query`, a query of the related model, as the relationship's `modify_query` narrows it for
    /// `user`. A query or a user of another type than `modify_query` takes is a `500`.
    pub fn modify_query<Q: Send + 'static, U: Send + Sync + 'static>(&self, query: Q, user: &U) -> laravel::Result<Q> {
        let Some(modify) = &self.modify_query else {
            return Ok(query);
        };
        let modified = modify(Box::new(query), user)?;
        modified.downcast().map(|query| *query).map_err(|_| laravel::abort(500))
    }

    /// The option of `record`, a related record, whose JSON is `json` and whose key column is `key`:
    /// its key, as text, its label, the description and the image that the relationship gives it,
    /// and, in a tree, the key of its parent.
    pub fn option<R: Any>(&self, record: &R, json: &Value, key: &str) -> schema::SelectOption {
        let mut option = crate::form::option_of(json, key, self.title);
        if let Some(label) = self.option_label.as_ref().and_then(|label| label(record)) {
            option.label = label;
        }
        option.description = self.option_description.as_ref().and_then(|describe| describe(record));
        option.image = self.option_image.as_ref().and_then(|image| image(record));
        option.parent = self.parent.and_then(|parent| crate::table::option_text(&json[parent]));
        option
    }

    pub(crate) fn set_search_columns(&mut self, columns: impl IntoIterator<Item = &'static str>) {
        self.search_columns.extend(columns);
    }

    /// Narrows the records with `modify`, which takes a query of the related model, `Q`, and the
    /// panel's user, `U`.
    pub(crate) fn set_modify_query<Q, U, F>(&mut self, modify: F)
    where
        Q: Send + 'static,
        U: Send + Sync + 'static,
        F: Fn(Q, &U) -> Q + Send + Sync + 'static,
    {
        self.modify_query = Some(Arc::new(move |query, user| {
            let (Ok(query), Some(user)) = (query.downcast::<Q>(), user.downcast_ref::<U>()) else {
                return Err(laravel::abort_with(
                    500,
                    format!(
                        "a relationship's `modify_query` takes a `{}` and a `{}`, a query of its related model and \
                         the panel's user",
                        type_name::<Q>(),
                        type_name::<U>()
                    ),
                ));
            };
            Ok(Box::new(modify(*query, user)))
        }));
    }

    /// Labels each record, a `R`, with `label`.
    pub(crate) fn set_option_label<R: 'static>(&mut self, label: impl Fn(&R) -> String + Send + Sync + 'static) {
        self.option_label = Some(Arc::new(move |record| record.downcast_ref::<R>().map(&label)));
    }

    /// Describes each record, a `R`, with `describe`, in a line under its label.
    pub(crate) fn set_option_description<R: 'static>(
        &mut self,
        describe: impl Fn(&R) -> Option<String> + Send + Sync + 'static,
    ) {
        self.option_description = Some(Arc::new(move |record| record.downcast_ref::<R>().and_then(&describe)));
    }

    /// Shows the image at the URL that `image` gives each record, a `R`, before its label.
    pub(crate) fn set_option_image<R: 'static>(
        &mut self,
        image: impl Fn(&R) -> Option<String> + Send + Sync + 'static,
    ) {
        self.option_image = Some(Arc::new(move |record| record.downcast_ref::<R>().and_then(&image)));
    }

    /// Nests each record under the one whose key its column `parent` holds.
    pub(crate) fn set_parent(&mut self, parent: &'static str) {
        self.parent = Some(parent);
    }

    /// Whether the relationship's select lets the user create a related record in a modal, through
    /// the related model's resource.
    pub fn has_create_option_form(&self) -> bool {
        self.create_option_form
    }

    /// Whether the relationship's select lets the user edit the chosen related record in a modal,
    /// through the related model's resource.
    pub fn has_edit_option_form(&self) -> bool {
        self.edit_option_form
    }

    pub(crate) fn set_create_option_form(&mut self) {
        self.create_option_form = true;
    }

    pub(crate) fn set_edit_option_form(&mut self) {
        self.edit_option_form = true;
    }

    pub(crate) fn set_limit(&mut self, limit: u64) {
        self.limit = limit;
    }

    pub(crate) fn set_ignore_record(&mut self) {
        self.ignore_record = true;
    }

    pub(crate) fn is_ignoring_record(&self) -> bool {
        self.ignore_record
    }

    pub(crate) fn set_title(&mut self, title: &'static str) {
        self.title = title;
    }

    pub(crate) fn set_search(&mut self, search: Option<&str>) {
        self.search = search.map(Into::into);
    }

    pub(crate) fn set_except(&mut self, record: Option<&str>) {
        self.except = record.map(Into::into);
    }

    /// The related model, `R`, whose resource serves the options.
    pub(crate) fn of_model<R: 'static>(mut self) -> Self {
        self.model = Some(TypeId::of::<R>());
        self
    }

    /// The `TypeId` of the related model, when the builder knew it.
    pub(crate) fn model(&self) -> Option<TypeId> {
        self.model
    }
}

impl fmt::Debug for RecordOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RecordOptions")
            .field("title", &self.title)
            .field("search_columns", &self.search_columns)
            .field("parent", &self.parent)
            .field("create_option_form", &self.create_option_form)
            .field("edit_option_form", &self.edit_option_form)
            .field("ignore_record", &self.ignore_record)
            .field("search", &self.search)
            .field("except", &self.except)
            .field("limit", &self.limit)
            .finish_non_exhaustive()
    }
}

/// The table's actions as one user sees them, which [`Resource::table_actions_for`] returns.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TableActions {
    /// The actions of each row.
    pub record_actions: Vec<schema::ActionItem>,
    /// The actions of the table's toolbar.
    pub toolbar_actions: Vec<schema::ActionItem>,
}

/// A page of a resource without a record, whose header shows only actions that run on none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RecordLessPage {
    /// The list, `/{resource}`.
    Index,
    /// The create page, `/{resource}/create`.
    Create,
}

/// The header of the list or the create page as one user sees it, which
/// [`Resource::page_header_for`] returns.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PageHeader {
    /// The actions in the header, with their modals as the user may see them.
    pub actions: Vec<schema::ActionItem>,
    /// What each action that the page shows is for the user, by name. The page doesn't show one
    /// without a state.
    pub states: BTreeMap<String, schema::RecordActionState>,
}

/// The actions in the header of each page of a resource as declared, which
/// [`Resource::page_headers`] returns.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PageHeaders {
    /// The list's, `index_header_actions`.
    pub index: Vec<schema::ActionItem>,
    /// The create page's, `create_header_actions`.
    pub create: Vec<schema::ActionItem>,
    /// The edit page's, `edit_header_actions`.
    pub edit: Vec<schema::ActionItem>,
    /// The View page's, `view_header_actions`.
    pub view: Vec<schema::ActionItem>,
}

/// The model and the user of a resource, which its actions are typed by.
/// `#[halogen::resource]` implements it.
pub trait ModelResource: Send + Sync + 'static {
    /// The model whose records the resource manages.
    type Model: Send + Sync + 'static;
    /// The panel's user, whom the policy checks.
    type User: Send + Sync + 'static;

    /// Whether `user` may `ability` `record` under the resource's policy, which the built-in actions
    /// ask.
    fn check(
        user: &Self::User,
        record: &Self::Model,
        ability: RecordAbility,
    ) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// Whether `user` may create a record under the resource's policy, which a copy of a record
    /// asks.
    fn check_create(user: &Self::User) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// Whether `user` may export the resource's records, [`ResourceAbility::Export`], which
    /// [`ExportBulkAction`](crate::export::ExportBulkAction) asks. Denied unless the resource says
    /// otherwise, as a relation manager's records can't be exported.
    fn check_export(user: &Self::User) -> impl Future<Output = laravel::Result<Access>> + Send {
        let _ = user;
        async { Ok(Access::deny_as_not_found()) }
    }

    /// The URL of the list.
    fn index_url() -> laravel::Result<String>;

    /// The URL of `page` of `record`.
    fn record_url(record: &Self::Model, page: RecordPage) -> laravel::Result<String>;

    /// Deletes `record` through the model, so that its hooks and events run, and dispatches
    /// [`RecordDeleted`](crate::events::RecordDeleted). A resource that [soft-deletes](SoftDeletes)
    /// its records sets the record's deletion time instead, which puts it in the trash.
    fn delete(user: &Self::User, record: &Self::Model) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Whether the resource [soft-deletes](SoftDeletes) its records, which makes its built-in delete
    /// actions undoable: they skip their confirmation and offer to restore what they deleted.
    const SOFT_DELETES: bool = false;

    /// Whether `record` is in the trash: deleted by a resource that soft-deletes its records. Never
    /// for one that doesn't.
    fn is_trashed(record: &Self::Model) -> bool {
        let _ = record;
        false
    }
}

/// A resource that soft-deletes its records, as `#[halogen::resource(soft_deletes = Post::deleted_at)]`
/// declares it: its delete sets the column to the time of the delete, its lists leave such records out
/// unless a [`TrashedFilter`](crate::table::TrashedFilter) asks for them, and
/// [`RestoreAction`](crate::action::RestoreAction) and
/// [`ForceDeleteAction`](crate::action::ForceDeleteAction) bring a record back or delete it for good,
/// under the policy's `restore` and `force_delete`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't soft-delete its records",
    label = "restoring a record and deleting it for good need a resource that soft-deletes its records",
    note = "name the column of the deletion time, a nullable timestamp, as in \
            `#[halogen::resource(model = Post, policy = PostPolicy, soft_deletes = Post::deleted_at)]`"
)]
pub trait SoftDeletes: ModelResource {
    /// Takes `record` out of the trash through the model's setter of its deletion time, so that its
    /// hooks and events run, and dispatches [`RecordUpdated`](crate::events::RecordUpdated).
    fn restore(user: &Self::User, record: &Self::Model) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Deletes `record` from the database through the model, so that its hooks and events run, and
    /// dispatches [`RecordDeleted`](crate::events::RecordDeleted).
    fn force_delete(user: &Self::User, record: &Self::Model) -> impl Future<Output = laravel::Result<()>> + Send;
}

/// What a policy lets a user do with a resource's records as a whole, which [`Resource::can`] asks.
/// Each maps to an optional method of the policy, `pub fn export(user: &User)` or
/// `pub fn import(user: &User)`, that returns what `view_any` returns; without it, the ability takes
/// its default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceAbility {
    /// Download the list's records, or the selected ones: the policy's `view_any`, then its
    /// `export`, if any.
    Export,
    /// Write records from a file: the policy's `import`, or else its `create`, or its `view_any`
    /// for an import that only updates records. Each row is authorized again as the save it makes.
    Import,
}

/// What a policy lets a user do to a record, which [`ModelResource::check`] asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordAbility {
    /// The policy's `view`, or its `update` when it has no `view`.
    View,
    /// The policy's `update`.
    Update,
    /// The policy's `delete`.
    Delete,
    /// The policy's `restore`, which a resource that soft-deletes its records requires.
    Restore,
    /// The policy's `force_delete`, which a resource that soft-deletes its records requires.
    ForceDelete,
}

/// The bound that `#[halogen::resource]` puts on a policy that lacks one of the methods a resource
/// authorizes with, so that the missing method is one error that names them all. No type
/// implements it.
#[diagnostic::on_unimplemented(
    message = "`{Self}` lacks a method that `#[halogen::resource]` authorizes with",
    label = "this policy needs `view_any`, `create`, `update` and `delete`",
    note = "a resource's policy has `pub fn view_any(user: &User)`, `pub fn create(user: &User)`, \
            `pub fn update(user: &User, record: &Post)` and `pub fn delete(user: &User, record: &Post)`, and with \
            `view = true`, `pub fn view(user: &User, record: &Post)`",
    note = "a resource with `soft_deletes` also has `pub fn restore(user: &User, record: &Post)` and \
            `pub fn force_delete(user: &User, record: &Post)`",
    note = "each returns `bool`, `Access`, or a `laravel::Result` of either, and may be `async`"
)]
pub trait ResourcePolicy: sealed::Sealed {}

mod sealed {
    pub trait Sealed {}
}

/// A page of one record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordPage {
    /// The edit page, `/{resource}/{record}/edit`.
    Edit,
    /// The view page, `/{resource}/{record}`.
    View,
}

/// What a user may do to a record, by the names the pages use: `view`, `update` and `delete`, when
/// the policy allows them.
pub type Abilities = Vec<&'static str>;

/// What a table widget keeps of its resource's list: the records that its query narrows the list's
/// to, within the resource's query scope, and at most how many it reads, on one page without a pager.
/// The list itself narrows nothing.
#[derive(Default)]
pub struct Narrowing {
    query: Option<Box<dyn Fn(ModelQuery) -> ModelQuery + Send + Sync>>,
    limit: Option<u64>,
}

impl Narrowing {
    pub(crate) fn new(query: Option<Box<dyn Fn(ModelQuery) -> ModelQuery + Send + Sync>>, limit: Option<u64>) -> Self {
        Self { query, limit }
    }

    /// `query`, a query of the resource's model, narrowed.
    ///
    /// # Panics
    ///
    /// When `query` is a query of another model than the one the narrowing was written for.
    pub fn narrow<Q: Send + 'static>(&self, query: Q) -> Q {
        match &self.query {
            Some(narrow) => narrow(ModelQuery::new(query)).downcast(),
            None => query,
        }
    }

    /// At most how many records the list reads, on one page without a pager.
    pub fn limit(&self) -> Option<u64> {
        self.limit
    }
}

impl fmt::Debug for Narrowing {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Narrowing")
            .field("query", &self.query.is_some())
            .field("limit", &self.limit)
            .finish()
    }
}

/// A page of the list, which [`Resource::index`] returns.
#[derive(Debug, Clone, PartialEq)]
pub struct IndexRecords {
    /// The paginator, as the framework serializes it, with each record projected.
    pub records: Value,
    /// What the user may do to each record of the page, by route key.
    pub can: BTreeMap<String, Abilities>,
    /// Where the rows that the table's `record_url` gives a URL lead, by route key: `None` for a row
    /// that isn't a link. Any other row links to its record's page.
    pub record_urls: BTreeMap<String, Option<String>>,
    /// What each record action is on each record of the page, by route key and then by action
    /// name. A record that hides an action has no state for it.
    pub record_actions: BTreeMap<String, BTreeMap<String, schema::RecordActionState>>,
    /// The names of the bulk actions that each record of the page allows, by route key. Only a
    /// record that allows one can be selected.
    pub bulk_actions: BTreeMap<String, Vec<String>>,
    /// The version of each record that a bulk action requiring versions may select, by route key,
    /// which the run of that action sends back.
    pub record_versions: BTreeMap<String, Value>,
    /// The groups of the page's records, in order, when the query groups them.
    pub groups: Option<Vec<RecordGroup>>,
    /// The chips of the custom filters that the query sets, by filter name, as their `indicators`
    /// give them.
    pub filter_indicators: BTreeMap<String, Vec<schema::FilterIndicator>>,
    /// The cursors of the page before and after this one, for a table that loads its pages as the
    /// list scrolls, whose records the list page sends as an infinite scroll prop.
    pub scroll: Option<laravel::inertia::ScrollMetadata>,
    /// Whether the search engine found more records than the list reads of it.
    pub search_capped: bool,
}

/// The record of the edit or View page, which [`Resource::edit_record`] and [`Resource::view_record`]
/// return.
#[derive(Debug, Clone, PartialEq)]
pub struct FormRecord {
    /// The record's primary key, as the write events carry it, which names its broadcast channel
    /// whatever its route key.
    pub key: Value,
    /// The record, projected, with the values of the entries that the page shows, by name.
    pub record: Value,
    /// The URLs of the entries that link, by name.
    pub entry_urls: BTreeMap<String, String>,
    /// The actions in the page's header, which `edit_header_actions` and `view_header_actions` list:
    /// by default `ViewAction` and `DeleteAction` on the edit page, and `EditAction` on the View page.
    pub header_actions: Vec<schema::ActionItem>,
    /// What each of them is on the record, by name. The record doesn't show one without a state.
    pub action_states: BTreeMap<String, schema::RecordActionState>,
    /// Whether the policy lets the user `view` the record, which the previews of its private files
    /// require.
    pub can_view: bool,
    /// The edit page's form with every field read-only, and what the user may do with its fields,
    /// when the resource's `form_locked` or the form's `disabled_when` locks the record's form.
    pub locked_form: Option<(schema::Form, FieldAccess)>,
    /// The View page's infolist as the user may see it on the record, without the entries that their
    /// `visible_to` or `visible` hide, and with the states of the entries' suffix actions.
    pub infolist: Option<schema::Infolist>,
}

/// The record that [`Resource::store`] or [`Resource::update`] saved, which the pages redirect to.
#[derive(Debug, Clone, PartialEq)]
pub struct SavedRecord {
    /// The record's route key, which an update may have changed.
    pub key: String,
    /// The record's key, as its model's key column holds it, which a relationship select chooses.
    pub model_key: Value,
    /// What the user may now do to the record.
    pub can: Abilities,
    /// The value of the record's title attribute, which the toast names.
    pub title: Option<String>,
    /// The URL of the page that the resource's `create_page_redirect` or `edit_page_redirect` hook
    /// chooses, if it has one.
    pub redirect: Option<String>,
    /// The toast that the resource's `created_notification` or `saved_notification` hook gives, if it
    /// has one: `Some(None)` sends none.
    pub notification: Option<Option<Notification>>,
}

/// What [`Resource::update`] did.
#[derive(Debug, Clone, PartialEq)]
pub enum Update {
    /// It saved the record.
    Saved(SavedRecord),
    /// It wrote nothing, because another save changed the record since the version that the input
    /// carries. The conflict holds the record's current values of the fields the edit page shows,
    /// and its current version.
    Conflict(schema::Conflict),
}

/// The version token of a record (D24), which its edit and View pages receive as `version` and a
/// save sends back: the value of its version column or of its `updated_at`, when the model has one
/// and it holds a value, or else a hash of `projected`, the record as the edit page receives it.
///
/// The hash changes only when a column of the form's fields does, so a save can't tell that another
/// save changed a column the form doesn't show.
pub fn version_token(column: Option<Value>, projected: &Value) -> Value {
    column.unwrap_or_else(|| {
        let mut hasher = DefaultHasher::new();
        projected.to_string().hash(&mut hasher);
        Value::String(format!("{:016x}", hasher.finish()))
    })
}

/// The attributes that the list page receives of each record: its route key, its title, and the
/// table's columns with the columns of their descriptions.
pub fn index_attributes(schema: &schema::Resource) -> Vec<String> {
    let columns = schema.table.columns.iter().flat_map(|column| {
        let description = column.props.get("description").and_then(Value::as_str);
        std::iter::once(column.name.clone()).chain(description.map(Into::into))
    });
    unique(record_keys(schema).chain(columns))
}

/// The attributes that the edit and View pages receive of the record: its route key, its title, and
/// the form's fields other than passwords, whose inputs start blank. The form's entries add their own
/// values to it (see [`Form::entry_states`](crate::form::Form::entry_states)). The View page of a
/// resource with an infolist receives only its route key, its title and the infolist's entries.
pub fn edit_attributes(schema: &schema::Resource) -> Vec<String> {
    let mut fields = Vec::new();
    for component in &schema.form.components {
        form_attributes(&component.component, &component.props, &mut fields);
    }
    unique(record_keys(schema).chain(fields))
}

fn record_keys(schema: &schema::Resource) -> impl Iterator<Item = String> {
    [
        Some(schema.record_route_key_name.clone()),
        schema.record_title_attribute.clone(),
    ]
    .into_iter()
    .flatten()
}

/// The names of a form component's fields that the edit page shows a value of, and of its children's
/// in a layout. A field's own children, such as a repeater's, fill its items rather than the record.
fn form_attributes(component: &str, props: &Map<String, Value>, names: &mut Vec<String>) {
    let is_entry = component == "TextEntry";
    let is_password = component == "TextInput" && props.get("type") == Some(&"password".into());
    if let Some(Value::String(name)) = props.get("name") {
        if !is_entry && !is_password {
            names.push(name.clone());
        }
        return;
    }
    for child in props.get("children").and_then(Value::as_array).into_iter().flatten() {
        if let (Some(Value::String(component)), Some(props)) = (child.get("component"), child.as_object()) {
            form_attributes(component, props, names);
        }
    }
}

fn unique(names: impl Iterator<Item = String>) -> Vec<String> {
    let mut unique = Vec::new();
    for name in names {
        if !unique.contains(&name) {
            unique.push(name);
        }
    }
    unique
}

/// The names a resource shows for its model, derived from the model's name as Filament does: the
/// records of `BlogPost` are listed at `blog-posts` under "Blog Posts", and each is a "blog post".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Labels {
    /// The URL segment, as in `blog-posts`.
    pub slug: String,
    /// The name of one record, as in "blog post".
    pub model_label: String,
    /// The name of many records, as in "blog posts".
    pub plural_model_label: String,
    /// The label of the sidebar item, as in "Blog Posts".
    pub navigation_label: String,
}

impl Labels {
    /// The names derived from the model's name, such as `BlogPost`.
    pub fn new(model: &str) -> Self {
        let model = model.kebab();
        Self::derived(model.plural(), &model.replace('-', " "))
    }

    fn derived(slug: String, model_label: &str) -> Self {
        let plural_model_label = model_label.plural();
        Self {
            slug,
            model_label: model_label.to_owned(),
            navigation_label: plural_model_label.title(),
            plural_model_label,
        }
    }

    /// Sets the URL segment, which defaults to the model's name in plural kebab case.
    pub fn slug(mut self, slug: &str) -> Self {
        self.slug = slug.to_owned();
        self
    }

    /// Sets the name of one record. The plural and the navigation label follow from it.
    pub fn model_label(self, label: &str) -> Self {
        Self::derived(self.slug, label)
    }

    /// Sets the name of many records. The navigation label follows from it.
    pub fn plural_model_label(mut self, label: &str) -> Self {
        self.plural_model_label = label.to_owned();
        self.navigation_label = label.title();
        self
    }

    /// Sets the label of the sidebar item, which defaults to the plural model label in title case.
    pub fn navigation_label(mut self, label: &str) -> Self {
        self.navigation_label = label.to_owned();
        self
    }
}

/// Parses a record's key from a URL segment into its type, such as `i64` or `String`. Resources
/// find records by the model's route key, which is its key unless `#[model(route_key = "..")]`.
/// A segment that isn't a valid key is a `404`, like a key that no record has.
pub fn parse_key<K: DeserializeOwned>(key: &str) -> laravel::Result<K> {
    serde_json::from_value(Value::String(key.to_owned()))
        .or_else(|_| serde_json::from_str(key))
        .map_err(|_| laravel::abort(404))
}

/// The characters a route key keeps in a URL path segment: RFC 3986's unreserved ones.
const UNRESERVED: &AsciiSet = &NON_ALPHANUMERIC.remove(b'-').remove(b'.').remove(b'_').remove(b'~');

/// A record's route key as the URL path segment that [`parse_key`] reads back, so that a key such
/// as `a/b?c` stays one segment rather than adding a path, a query or a fragment.
pub(crate) fn key_segment(key: &str) -> String {
    utf8_percent_encode(key, UNRESERVED).to_string()
}

/// Decodes a record's key from its JSON value, such as a foreign key in a record, into its type.
/// A key that a URL segment would carry as text, such as `"42"` for an `i64`, decodes too.
pub fn decode_key<K: DeserializeOwned>(value: &Value) -> Option<K> {
    match value {
        Value::Null => None,
        Value::String(text) => parse_key(text).ok(),
        value => serde_json::from_value(value.clone()).ok(),
    }
}

/// A table's search, sort, group, filters, tab and page, read from a query string such as
/// `?search=ann&sort=-name,email&group=role&filter[verified]=1&filter[status][]=draft&tab=mine&page=2`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableQuery {
    /// The search, `?search=..`.
    pub search: Option<String>,
    /// The searches of the columns searched on their own, by column name,
    /// `?search_columns[email]=..`.
    pub search_columns: BTreeMap<String, String>,
    /// The levels of the sort, in turn, `?sort=-published_at,title`: at most
    /// [`MAX_SORT_LEVELS`](crate::table::MAX_SORT_LEVELS), each a column, or `-column` from the
    /// highest value down.
    pub sort: Vec<SortLevel>,
    /// The group that keeps the records together before the sort, `?group=stage`, or
    /// `?group=-stage` for the groups from the highest value down.
    pub group: Option<SortLevel>,
    /// The page, `?page=..`.
    pub page: Option<u64>,
    /// The page of a cursor-paginated table, `?cursor=..`, which the table reads from here rather
    /// than from the request, so that a relation manager's `posts[cursor]` pages its own table.
    pub cursor: Option<String>,
    /// The page size, `?per_page=..`.
    pub per_page: Option<u64>,
    /// The total of records that the list counted before, `?total=..`, which a visit to another of
    /// its pages carries so that the list doesn't count them again. Only the pager shows it.
    #[serde(skip)]
    pub total: Option<u64>,
    /// The filters' values, by filter name: one for `filter[name]`, and a list for a repeated
    /// `filter[name][]`, or fields for `filter[name][key]`, of at most
    /// [`MAX_FILTER_VALUES`](crate::table::MAX_FILTER_VALUES) values, and the open tab under [`TAB`].
    pub filters: BTreeMap<String, FilterValue>,
}

impl TableQuery {
    /// Reads a table's query from a query string without its `?`, ignoring empty values and unknown keys.
    pub fn parse(query: &str) -> Self {
        let mut table = Self::default();
        for (key, value) in form_urlencoded::parse(query.as_bytes()) {
            let value = value.trim();
            if value.is_empty() {
                continue;
            }
            match &*key {
                "search" => table.search = Some(value.to_owned()),
                "sort" => table.sort = crate::table::sort::parse_levels(value),
                "group" => table.group = Some(crate::table::sort::parse_level(value)),
                "page" => table.page = value.parse().ok(),
                "cursor" => table.cursor = Some(value.to_owned()),
                "per_page" => table.per_page = value.parse().ok(),
                "total" => table.total = value.parse().ok(),
                TAB => {
                    table.filters.insert(TAB.to_owned(), value.into());
                }
                key => {
                    if let Some(name) = key
                        .strip_prefix("search_columns[")
                        .and_then(|name| name.strip_suffix(']'))
                    {
                        if table.search_columns.len() < MAX_FILTER_VALUES || table.search_columns.contains_key(name) {
                            table.search_columns.insert(name.to_owned(), value.to_owned());
                        }
                        continue;
                    }
                    if let Some(brackets) = key.strip_prefix("filter") {
                        read_filter_key(&mut table.filters, brackets, value);
                    }
                }
            }
        }
        table
    }

    /// The query of the table under `namespace` in `query`, such as a relation manager's
    /// `?posts[search]=ann&posts[page]=2&posts[filter][status][]=draft` under `posts`, which keeps
    /// the state of several tables on one page apart (see
    /// [`scoped_query`](crate::relation_manager::scoped_query)).
    pub fn parse_in(query: &str, namespace: &str) -> Self {
        Self::parse(&scoped_query(query, namespace))
    }
}

/// A create that one action makes in place of the model's insert, as `CreateAction::using(..)` gives
/// it: an `async fn` or an async closure that takes the form's valid values and the user and
/// returns the saved record, whose future is `Send`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't create a `{M}` for a `{U}`",
    label = "expected an async closure or function that takes `FormData<{M}>` and `&{U}`",
    note = "write it as `async fn create_tag(data: FormData<{M}>, user: &{U}) -> laravel::Result<{M}>`; its future \
            must be `Send`"
)]
pub trait CreateWrite<'a, M: 'a, U: 'a>: Fn(FormData<M>, &'a U) -> Self::Future {
    /// The write's future.
    type Future: Future<Output = laravel::Result<M>> + Send + 'a;
}

impl<'a, M: 'a, U: 'a, F, Fut> CreateWrite<'a, M, U> for F
where
    F: Fn(FormData<M>, &'a U) -> Fut,
    Fut: Future<Output = laravel::Result<M>> + Send + 'a,
{
    type Future = Fut;
}

/// An update that one action makes in place of the model's, as `EditAction::using(..)` gives it: an
/// `async fn` or an async closure that takes the record as it is stored, the form's valid values and
/// the user, and returns the saved record.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't save a `{M}` for a `{U}`",
    label = "expected an async closure or function that takes `{M}`, `FormData<{M}>` and `&{U}`",
    note = "write it as `async fn save_tag(tag: {M}, data: FormData<{M}>, user: &{U}) -> laravel::Result<{M}>`; its \
            future must be `Send`"
)]
pub trait SaveWrite<'a, M: 'a, U: 'a>: Fn(M, FormData<M>, &'a U) -> Self::Future {
    /// The write's future.
    type Future: Future<Output = laravel::Result<M>> + Send + 'a;
}

impl<'a, M: 'a, U: 'a, F, Fut> SaveWrite<'a, M, U> for F
where
    F: Fn(M, FormData<M>, &'a U) -> Fut,
    Fut: Future<Output = laravel::Result<M>> + Send + 'a,
{
    type Future = Fut;
}

/// A delete that one action makes in place of the model's, as `DeleteAction::using(..)` gives it:
/// an `async fn` or an async closure that takes the record and the user.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't delete a `{M}` for a `{U}`",
    label = "expected an async closure or function that takes `{M}` and `&{U}`",
    note = "write it as `async fn retire(tag: {M}, user: &{U}) -> laravel::Result<()>`; its future must be `Send`"
)]
pub trait DeleteWrite<'a, M: 'a, U: 'a>: Fn(M, &'a U) -> Self::Future {
    /// The write's future.
    type Future: Future<Output = laravel::Result<()>> + Send + 'a;
}

impl<'a, M: 'a, U: 'a, F, Fut> DeleteWrite<'a, M, U> for F
where
    F: Fn(M, &'a U) -> Fut,
    Fut: Future<Output = laravel::Result<()>> + Send + 'a,
{
    type Future = Fut;
}

type CreateFn<M, U> = dyn for<'a> Fn(FormData<M>, &'a U) -> BoxFuture<'a, M> + Send + Sync;
type SaveFn<M, U> = dyn for<'a> Fn(M, FormData<M>, &'a U) -> BoxFuture<'a, M> + Send + Sync;
type DeleteFn<M, U> = dyn for<'a> Fn(M, &'a U) -> BoxFuture<'a, ()> + Send + Sync;

/// The create of a record of the model `M` by a `U` that replaces the model's insert for one action
/// (S-AC-27). The generated write path still authorizes, validates, runs `mutate_before_create`,
/// opens the transaction, then calls it in place of the insert, and runs the after hooks, the write
/// events and the log as for the insert.
pub struct CreateUsing<M, U>(Arc<CreateFn<M, U>>);

/// The update of a record of the model `M` by a `U` that replaces the model's for one action, inside
/// the generated write path, as [`CreateUsing`] replaces an insert.
pub struct SaveUsing<M, U>(Arc<SaveFn<M, U>>);

/// The delete of a record of the model `M` by a `U` that replaces the model's for one action, between
/// the `before_delete` and `after_delete` hooks and before `RecordDeleted`, as [`CreateUsing`] replaces
/// an insert.
pub struct DeleteUsing<M, U>(Arc<DeleteFn<M, U>>);

impl<M: Send + 'static, U: Sync + 'static> CreateUsing<M, U> {
    /// The create that `write` makes.
    pub fn new<F: for<'a> CreateWrite<'a, M, U> + Send + Sync + 'static>(write: F) -> Self {
        Self(Arc::new(move |data, user| Box::pin(write(data, user))))
    }

    /// Creates the record from `data` for `user`.
    pub fn call<'a>(&self, data: FormData<M>, user: &'a U) -> BoxFuture<'a, M> {
        (self.0)(data, user)
    }
}

impl<M: Send + 'static, U: Sync + 'static> SaveUsing<M, U> {
    /// The update that `write` makes.
    pub fn new<F: for<'a> SaveWrite<'a, M, U> + Send + Sync + 'static>(write: F) -> Self {
        Self(Arc::new(move |record, data, user| Box::pin(write(record, data, user))))
    }

    /// Saves `record` with `data` for `user`.
    pub fn call<'a>(&self, record: M, data: FormData<M>, user: &'a U) -> BoxFuture<'a, M> {
        (self.0)(record, data, user)
    }
}

impl<M: Send + 'static, U: Sync + 'static> DeleteUsing<M, U> {
    /// The delete that `write` makes.
    pub fn new<F: for<'a> DeleteWrite<'a, M, U> + Send + Sync + 'static>(write: F) -> Self {
        Self(Arc::new(move |record, user| Box::pin(write(record, user))))
    }

    /// Deletes `record` for `user`.
    pub fn call<'a>(&self, record: M, user: &'a U) -> BoxFuture<'a, ()> {
        (self.0)(record, user)
    }
}

macro_rules! clone_using {
    ($($using:ident),*) => {
        $(
            impl<M, U> Clone for $using<M, U> {
                fn clone(&self) -> Self {
                    Self(Arc::clone(&self.0))
                }
            }

            impl<M, U> fmt::Debug for $using<M, U> {
                fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                    formatter.write_str(stringify!($using))
                }
            }
        )*
    };
}

clone_using!(CreateUsing, SaveUsing, DeleteUsing);

type CheckFn<U> = dyn for<'a> Fn(Option<&'a U>) -> BoxFuture<'a, Access> + Send + Sync;

/// A boxed `#[policy]` method without a record, such as the panel's access rule. A method that takes
/// `&User` denies a guest without running, and one that takes `Option<&User>` runs for a guest with
/// `None`, as laravel-rust's `Ability` does.
pub(crate) struct BoxAbility<U>(Arc<CheckFn<U>>);

impl<U: Send + Sync + 'static> BoxAbility<U> {
    pub fn new<F, M>(ability: F) -> Self
    where
        F: Ability<U, (), M> + 'static,
        M: 'static,
    {
        Self(Arc::new(move |user| Box::pin(ability.check(user, ()))))
    }

    pub fn check<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Access> {
        (self.0)(Some(user))
    }

    /// What the method says of `user`, or of a guest when `user` is `None`.
    pub fn check_viewer<'a>(&'a self, user: Option<&'a U>) -> BoxFuture<'a, Access> {
        (self.0)(user)
    }
}

impl<U> Clone for BoxAbility<U> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_route_key_is_one_path_segment() {
        assert_eq!(key_segment("42"), "42");
        assert_eq!(key_segment("my-post_1.v2~"), "my-post_1.v2~");
        assert_eq!(key_segment("a/b?c#d e%"), "a%2Fb%3Fc%23d%20e%25");
        assert_eq!(key_segment("café"), "caf%C3%A9");
    }

    #[test]
    fn a_policy_method_runs_for_a_guest_only_when_it_takes_one() {
        struct Reader;
        fn members(_reader: &Reader) -> bool {
            true
        }
        fn anyone(reader: Option<&Reader>) -> bool {
            reader.is_none()
        }
        let check = |ability: BoxAbility<Reader>, user: Option<&Reader>| {
            crate::entries::tests::ready(ability.check_viewer(user))
                .unwrap()
                .allowed()
        };
        assert!(!check(BoxAbility::new(members), None), "`&Reader` denies a guest");
        assert!(check(BoxAbility::new(members), Some(&Reader)));
        assert!(
            check(BoxAbility::new(anyone), None),
            "`Option<&Reader>` runs with `None`"
        );
        assert!(!check(BoxAbility::new(anyone), Some(&Reader)));
    }

    #[test]
    fn labels_derive_from_the_model_name() {
        let labels = Labels::new("BlogPost");
        assert_eq!(labels.slug, "blog-posts");
        assert_eq!(labels.model_label, "blog post");
        assert_eq!(labels.plural_model_label, "blog posts");
        assert_eq!(labels.navigation_label, "Blog Posts");
        assert_eq!(Labels::new("Category").slug, "categories");
    }

    #[test]
    fn labels_follow_their_overrides() {
        let labels = Labels::new("Post").model_label("article");
        assert_eq!(labels.slug, "posts");
        assert_eq!(labels.plural_model_label, "articles");
        assert_eq!(labels.navigation_label, "Articles");

        let labels = Labels::new("Person")
            .slug("staff")
            .plural_model_label("staff")
            .navigation_label("Team");
        assert_eq!(labels.slug, "staff");
        assert_eq!(labels.model_label, "person");
        assert_eq!(labels.plural_model_label, "staff");
        assert_eq!(labels.navigation_label, "Team");
    }

    #[test]
    fn keys_parse_into_the_model_key_type() {
        assert_eq!(parse_key::<i64>("42").unwrap(), 42);
        assert_eq!(parse_key::<String>("42").unwrap(), "42");
        assert_eq!(parse_key::<String>("hello-world").unwrap(), "hello-world");
        for bad in ["abc", "4.2", "", "99999999999999999999"] {
            assert_eq!(parse_key::<i64>(bad).unwrap_err().status(), 404, "{bad}");
        }
    }

    #[test]
    fn keys_decode_from_json() {
        use serde_json::json;
        assert_eq!(decode_key::<i64>(&json!(42)), Some(42));
        assert_eq!(decode_key::<i64>(&json!("42")), Some(42));
        assert_eq!(decode_key::<String>(&json!("news")), Some("news".to_owned()));
        assert_eq!(decode_key::<i64>(&json!(null)), None);
        assert_eq!(decode_key::<i64>(&json!("x")), None);
    }

    fn post_schema(record_title_attribute: Option<&str>) -> schema::Resource {
        use crate::entries::TextEntry;
        use crate::form::{Form, Grid, TextInput, Textarea};
        use crate::model_column::fixtures::Post;
        use crate::table::{Table, TextColumn};

        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE),
            Grid::new().schema((Textarea::new(Post::BODY), TextEntry::new(Post::CREATED_AT))),
            TextEntry::state("notice", |_| "Shown as it is."),
        ));
        let table = Table::<Post>::new().columns((
            TextColumn::new(Post::TITLE).description(Post::BODY),
            TextColumn::new(Post::ID),
        ));
        schema::Resource {
            v: schema::Version,
            slug: "posts".into(),
            model_label: "post".into(),
            plural_model_label: "posts".into(),
            navigation_label: "Posts".into(),
            record_route_key_name: "id".into(),
            record_title_attribute: record_title_attribute.map(Into::into),
            form: form.to_schema(),
            infolist: None,
            table: table.to_schema(),
            max_content_width: None,
            form_actions_are_sticky: true,
            autosave: None,
            breadcrumbs: Vec::new(),
        }
    }

    #[test]
    fn the_list_receives_the_key_the_title_and_the_table_columns_with_their_descriptions() {
        assert_eq!(index_attributes(&post_schema(None)), ["id", "title", "body"]);
        assert_eq!(
            index_attributes(&post_schema(Some("slug"))),
            ["id", "slug", "title", "body"]
        );
    }

    #[test]
    fn the_edit_page_receives_the_form_fields_but_not_the_entries() {
        assert_eq!(edit_attributes(&post_schema(Some("title"))), ["id", "title", "body"]);
    }

    #[test]
    fn the_edit_page_receives_no_password() {
        use crate::form::{Form, Grid, TextInput};
        use crate::model_column::fixtures::Post;

        let mut schema = post_schema(None);
        schema.form = Form::<Post>::new()
            .components((
                TextInput::new(Post::TITLE).password(),
                Grid::new().schema((TextInput::new(Post::SECRET).email(),)),
            ))
            .to_schema();
        assert_eq!(edit_attributes(&schema), ["id"]);
    }

    #[test]
    fn a_record_without_a_version_column_is_versioned_by_the_hash_of_its_projection() {
        use serde_json::json;
        let record = json!({ "id": 1, "title": "Hello", "body": null });
        let version = version_token(None, &record);
        assert!(version.as_str().is_some_and(|hash| hash.len() == 16), "{version}");
        assert_eq!(version_token(None, &record.clone()), version);
        assert_ne!(
            version_token(None, &json!({ "id": 1, "title": "Hi", "body": null })),
            version
        );

        let updated_at = json!("2026-12-02T10:00:00Z");
        assert_eq!(version_token(Some(updated_at.clone()), &record), updated_at);
        assert_eq!(version_token(Some(json!(4)), &record), json!(4));
    }

    #[test]
    fn parses_a_table_query_string() {
        let query = TableQuery::parse(
            "search=ann&sort=-name,email&group=-role&search_columns%5Bemail%5D=ann%40&page=2&per_page=&filter%5Bverified%5D=1&x=y",
        );
        assert_eq!(query.search.as_deref(), Some("ann"));
        assert_eq!(crate::table::sort_param(&query.sort), "-name,email");
        assert_eq!(
            query.group.as_ref().map(crate::table::level_param).as_deref(),
            Some("-role")
        );
        assert_eq!(query.search_columns["email"], "ann@");
        assert_eq!(query.page, Some(2));
        assert_eq!(query.per_page, None);
        assert_eq!(query.filters.get("verified"), Some(&"1".into()));
    }

    #[test]
    fn a_repeated_filter_key_holds_a_list() {
        let query = TableQuery::parse(
            "filter%5Bstatus%5D%5B%5D=draft&filter[status][]=&filter[status][]=published&filter[mine]=1&filter[x]=1&filter[x][]=2",
        );
        assert_eq!(query.filters["status"], ["draft", "published"].into());
        assert_eq!(query.filters["mine"], "1".into());
        assert_eq!(query.filters["x"], ["2"].into());

        let many = "filter[id][]=1&".repeat(crate::table::MAX_FILTER_VALUES + 5);
        assert_eq!(
            TableQuery::parse(&many).filters["id"].values().len(),
            crate::table::MAX_FILTER_VALUES
        );
    }
}
