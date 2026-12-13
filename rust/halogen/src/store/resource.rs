//! The resource over a [`RecordStore`], which `#[halogen::resource(store = MediaStore, ..)]` declares:
//! its pages and actions run the checks of a model's resource, its policy, its form's validation,
//! the version check and the write events, which the activity log records, with the store's calls in
//! place of the model's queries and writes.
//!
//! The store is resolved from the application's container on each call, as
//! [`assert_store_conforms`](crate::testing::assert_store_conforms) resolves it, so a store that
//! holds a client or a disk registers once, as a `#[singleton]`. A store has no transaction: each of
//! its calls is a write of its own, and a bulk action runs on the records one at a time.

use std::any::{Any, TypeId};
use std::collections::BTreeMap;
use std::future::Future;

use laravel::auth::Access;
use laravel::pagination::Paginator;
use laravel::validation::{Rule, Rules};
use serde_json::{Map, Value, json};

use super::{Capability, RecordStore, StoreUse, Stored, record_key, store_problems};
use crate::action::{
    ActionGroup, ActionResult, Actions, BulkActions, BulkOutcome, DeleteAction, DeleteBulkAction, EditAction,
    RecordAction, RecordOutcome, Relationships, ViewAction,
};
use crate::activity_log::{ActivityReach, key_text};
use crate::cluster::ClusterInfo;
use crate::entries::Infolist;
use crate::events::{ActionRan, BulkActionRan, FieldChange, RecordCreated, RecordDeleted, RecordUpdated};
use crate::form::{Field, FieldAccess, FileRules, Form, FormData, ItemKeys, Operation, StoredFiles};
use crate::http::PanelUser;
use crate::macro_support::{FormActionEntry, FormInput, TimeBudget, form_for, to_wire, written_by};
use crate::navigation::{Badge, NavigationParent};
use crate::relation_manager::{ModelQuery, Owner, RelationManager};
use crate::resource::{
    Abilities, BoxFuture, Exposure, FormRecord, IndexRecords, Labels, Narrowing, PageHeaders, RecordOptions,
    RecordPage, SavedRecord, TableActions, TableQuery, Update, edit_attributes, index_attributes, version_token,
};
use crate::resource::{
    ResourceActions, ResourceActivityLog, ResourceAuthorization, ResourceIdentity, ResourceNavigation, ResourceReads,
    ResourceSchema, ResourceTenancy, ResourceWrites,
};
use crate::schema::{self, BuiltinActionName, Icon, Version, Width};
use crate::table::{LazyStates, RecordUrl, Row, SortDirection, SourceQuery, Table, TableSource};
use crate::trace::Trace;
use crate::{ModelResource, RecordAbility, Resource, ResourcePage};

/// How many records a page of the store holds when the panel reads them all, as a selection of
/// every matching record and a count without a total do.
const READ_PAGE: u64 = 100;

/// A resource whose records the store [`Store`](Self::Store) holds, which
/// `#[halogen::resource(store = MediaStore, policy = MediaPolicy)]` implements beside
/// [`ModelResource`], whose `Model` is the store's record and whose checks are the policy's. The
/// panel serves it as any other [`Resource`].
pub trait StoreResource: ModelResource<User: PanelUser, Model: Row + Clone> + Sized {
    /// The store that holds the records.
    type Store: RecordStore<Self::User, Row = Self::Model>;

    /// The resource's names: its slug, under its cluster's when it joins one, and its labels.
    fn labels() -> Labels;

    /// The resource's form, table, actions and settings, which its `new` builds once.
    fn parts(&self) -> &StoreParts<Self>;

    /// Whether the policy's `view_any` lets `user` list the records.
    fn check_view_any(user: &Self::User) -> impl Future<Output = laravel::Result<Access>> + Send;
}

/// The pages of a store-backed resource besides its list, each of which needs its store to be able
/// to do something (see [`store_problems`]). A resource has each unless it opts out, as
/// `without_create_page` does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorePages {
    /// The Create page, which the store's `create` writes through.
    pub create: bool,
    /// The Edit page, which the store's `find` reads and its `update` saves through.
    pub edit: bool,
    /// The View page, which the store's `find` reads.
    pub view: bool,
}

/// The validation rules of a store-backed resource's form beyond its fields' own, for the user and
/// on an edit the record.
pub type StoreRules<R> =
    Box<dyn Fn(&<R as ModelResource>::User, Option<&<R as ModelResource>::Model>) -> Rules + Send + Sync>;

/// What `#[halogen::resource(store = ..)]` declares of a resource, from its arguments and its
/// `impl`, which [`StoreParts::new`] checks. An action list left `None` takes the default that the
/// resource's pages and its store's capabilities allow.
pub struct StoreDeclaration<R: StoreResource> {
    /// The resource's type name, which its boot problems name it by.
    pub name: &'static str,
    /// The create and edit form.
    pub form: Form<R::Model>,
    /// The list's table.
    pub table: Table<R::Model>,
    /// What the View page shows, or else the form read-only.
    pub infolist: Option<Infolist<R::Model>>,
    /// The actions of each row: Edit and Delete by default.
    pub record_actions: Option<Actions<R>>,
    /// The actions on the selected rows: Delete by default.
    pub toolbar_actions: Option<BulkActions<R>>,
    /// The Edit page's header actions: View and Delete by default.
    pub edit_header_actions: Option<Actions<R>>,
    /// The View page's header actions: Edit by default.
    pub view_header_actions: Option<Actions<R>>,
    /// The form's rules beyond its fields' own.
    pub rules: Option<StoreRules<R>>,
    /// The icon of the resource's sidebar item.
    pub navigation_icon: Option<Icon>,
    /// The label of the sidebar group of the resource's item, read on each request.
    pub navigation_group: Option<fn() -> String>,
    /// The item's place in its group.
    pub navigation_sort: Option<i32>,
    /// The resource or the page whose item the resource's item nests under.
    pub navigation_parent_item: Option<NavigationParent>,
    /// The icon in place of the item's icon while one of the resource's pages is open.
    pub navigation_active_icon: Option<Icon>,
    /// Whether the sidebar has an item for the resource.
    pub navigation: bool,
    /// The record's field that titles it.
    pub record_title_attribute: Option<&'static str>,
    /// How wide the content of the resource's pages is at most.
    pub max_content_width: Option<Width>,
    /// Whether the create and edit pages keep the form's buttons in a bar at the bottom.
    pub form_actions_are_sticky: bool,
    /// After how many milliseconds the edit page saves the form on its own.
    pub autosave: Option<u32>,
    /// Whether a save checks that the record is still at the version that the edit page showed.
    pub version_check: bool,
    /// Whether the panel's activity log records the resource's writes.
    pub activity_log: bool,
    /// Whether the resource needs the tenant's subscription, `requires_tenant_subscription = ..`, or
    /// else what the panel says.
    pub requires_tenant_subscription: Option<bool>,
    /// The cluster that the resource joins.
    pub cluster: Option<ClusterInfo>,
    /// The pages that the resource has besides its list.
    pub pages: StorePages,
}

impl<R: StoreResource> std::fmt::Debug for StoreDeclaration<R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("StoreDeclaration")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

/// A store-backed resource as its `new` built it: its declaration with its action lists, its names,
/// and what keeps it from booting.
pub struct StoreParts<R: StoreResource> {
    declaration: StoreDeclaration<R>,
    labels: Labels,
    record_actions: Actions<R>,
    toolbar_actions: BulkActions<R>,
    edit_actions: Actions<R>,
    view_actions: Actions<R>,
    problems: Vec<String>,
}

impl<R: StoreResource> std::fmt::Debug for StoreParts<R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("StoreParts")
            .field("problems", &self.problems)
            .finish_non_exhaustive()
    }
}

impl<R: StoreResource> StoreParts<R> {
    /// The resource that `declaration` declares, with the default of each action list it leaves out,
    /// and what keeps it from booting, which the panel reports: a page or an action that its store
    /// can't serve, a table that sorts, searches or filters in a way that the store doesn't (see
    /// [`store_problems`]), a field that only a model's table can check, such as a unique one, and a
    /// table that only a model's query can list, such as one with tabs or groups.
    pub fn new(mut declaration: StoreDeclaration<R>) -> Self {
        let can = |capability| <R::Store as RecordStore<R::User>>::CAPABILITIES.contains(&capability);
        let pages = declaration.pages;
        let record_actions = declaration.record_actions.take().unwrap_or_else(|| {
            let mut group = ActionGroup::new();
            if pages.edit {
                group = group.add::<EditAction>();
            }
            if can(Capability::Delete) {
                group = group.add::<DeleteAction>();
            }
            Actions::new().group(group)
        });
        let toolbar_actions = declaration
            .toolbar_actions
            .take()
            .unwrap_or_else(|| match can(Capability::Delete) {
                true => BulkActions::new().add::<DeleteBulkAction>(),
                false => BulkActions::new(),
            });
        let edit_actions = declaration.edit_header_actions.take().unwrap_or_else(|| {
            let mut actions = Actions::new();
            if pages.view {
                actions = actions.add::<ViewAction>();
            }
            if can(Capability::Delete) {
                actions = actions.add::<DeleteAction>();
            }
            actions
        });
        let view_actions = declaration
            .view_header_actions
            .take()
            .unwrap_or_else(|| match pages.edit {
                true => Actions::new().add::<EditAction>(),
                false => Actions::new(),
            });
        let mut parts = Self {
            labels: R::labels(),
            record_actions,
            toolbar_actions,
            edit_actions,
            view_actions,
            problems: Vec::new(),
            declaration,
        };
        parts.problems = parts.check();
        parts
    }

    /// What keeps the resource from booting.
    fn check(&self) -> Vec<String> {
        let name = self.declaration.name;
        let pages = self.declaration.pages;
        let record_lists = [&self.record_actions, &self.edit_actions, &self.view_actions];
        let lists = |builtin: BuiltinActionName| record_lists.iter().any(|actions| actions.has_builtin(builtin));
        let mut problems = Vec::new();
        for (builtin, action, page, opt_out) in [
            (BuiltinActionName::Edit, "EditAction", pages.edit, "without_edit_page"),
            (BuiltinActionName::View, "ViewAction", pages.view, "without_view_page"),
        ] {
            if lists(builtin) && !page {
                problems.push(format!(
                    "{name} lists `{action}`, which opens the page that `{opt_out}` leaves out: remove the action, or \
                     the opt-out"
                ));
            }
        }
        let uses = StoreUse {
            view: pages.view,
            create: pages.create,
            edit: pages.edit,
            delete: lists(BuiltinActionName::Delete) || self.toolbar_actions.has_builtin(BuiltinActionName::Delete),
            actions: record_lists
                .iter()
                .any(|actions| !actions.record_action_names().is_empty())
                || !self.toolbar_actions.to_schema().is_empty(),
        };
        problems.extend(store_problems::<R::User, R::Store>(name, uses, &self.declaration.table));
        for field in self.declaration.form.fields() {
            if field.is_unique() {
                problems.push(format!(
                    "{name} can't check that `{}` is unique, which only a model's table can: check it in the store's \
                     `create` and `update`",
                    field.name(),
                ));
            }
            if self.declaration.version_check && field.name() == "version" {
                problems.push(format!(
                    "{name} can't show a field named `version`: the edit page's record holds the record's version \
                     there. Add `without_version_check` to `#[halogen::resource]`",
                ));
            }
        }
        let table = &self.declaration.table;
        let model_only = [
            (!table.to_schema().tabs.is_empty(), "tabs, which narrow a model's query"),
            (table.has_groups(), "groups, which order a model's query"),
            (
                table.is_reorderable(),
                "`reorderable(..)`, which writes the positions through a model's query",
            ),
            (
                table.pagination_mode().is_cursor(),
                "cursor pagination, which reads a model's query after a cursor",
            ),
            (
                !table.query_filters().is_empty() || !table.ternary_methods().is_empty(),
                "a filter that a `#[filter]` method applies to a model's query",
            ),
            (
                table.search_method().is_some(),
                "a `#[search]` method of a model's query",
            ),
            (
                !table.sort_methods().is_empty(),
                "a `#[sort]` method of a model's query",
            ),
        ];
        for (_, what) in model_only.into_iter().filter(|(has, _)| *has) {
            problems.push(format!(
                "{name}'s table has {what}: its store lists the records itself, from the list's query"
            ));
        }
        problems.extend(table.list_problems(name));
        problems
    }

    fn form(&self) -> &Form<R::Model> {
        &self.declaration.form
    }

    fn table(&self) -> &Table<R::Model> {
        &self.declaration.table
    }

    fn can(capability: Capability) -> bool {
        <R::Store as RecordStore<R::User>>::CAPABILITIES.contains(&capability)
    }

    /// The record action named `name`, of the rows or of the Edit or View page's header, which every
    /// run and modal of a record action finds it among.
    fn record_action(&self, name: &str) -> laravel::Result<&RecordAction<R>> {
        self.record_actions
            .find(name)
            .or_else(|_| self.edit_actions.find(name))
            .or_else(|_| self.view_actions.find(name))
    }

    /// The list of record actions that holds the action named `name`, whose modals start from it.
    fn actions_of(&self, name: &str) -> laravel::Result<&Actions<R>> {
        [&self.record_actions, &self.edit_actions, &self.view_actions]
            .into_iter()
            .find(|actions| actions.find(name).is_ok())
            .ok_or_else(|| laravel::abort(404))
    }

    /// The record's title: the value of its title field, when the resource names one.
    fn title_of(&self, record: &R::Model) -> laravel::Result<Option<String>> {
        let Some(name) = self.declaration.record_title_attribute else {
            return Ok(None);
        };
        Ok(crate::macro_support::option_text(&to_json(record)?[name]))
    }

    /// The record as the edit and View pages receive it: its key, its title and the form's fields,
    /// as their states hydrate them.
    fn edit_record(&self, record: &R::Model, schema: &schema::Resource) -> laravel::Result<Value> {
        let projected = project(&to_json(record)?, &edit_attributes(schema));
        self.form().format_states(projected)
    }

    /// The record's version token (D24): the store's own, or else a hash of its edit record. None
    /// for a resource without its version check.
    fn version(
        &self,
        store: &R::Store,
        record: &R::Model,
        schema: &schema::Resource,
    ) -> laravel::Result<Option<Value>> {
        if !self.declaration.version_check {
            return Ok(None);
        }
        Ok(Some(match store.version(record) {
            Some(version) => Value::String(version),
            None => version_token(None, &self.edit_record(record, schema)?),
        }))
    }

    /// What `user` may do to `record`: `view` and `update` on the pages that the resource has, and
    /// `delete` when its store deletes, as the policy allows each.
    async fn abilities(&self, user: &R::User, record: &R::Model) -> laravel::Result<Abilities> {
        let pages = self.declaration.pages;
        let mut can = Vec::new();
        if pages.view && R::check(user, record, RecordAbility::View).await?.allowed() {
            can.push("view");
        }
        if pages.edit && R::check(user, record, RecordAbility::Update).await?.allowed() {
            can.push("update");
        }
        if Self::can(Capability::Delete) && R::check(user, record, RecordAbility::Delete).await?.allowed() {
            can.push("delete");
        }
        Ok(can)
    }

    /// The record that a create or an update saved.
    async fn saved(&self, user: &R::User, record: &R::Model) -> laravel::Result<SavedRecord> {
        Ok(SavedRecord {
            key: record_key(record)?,
            model_key: key_value(record)?,
            can: self.abilities(user, record).await?,
            title: self.title_of(record)?,
            redirect: None,
            notification: None,
        })
    }

    /// The record of the edit or View page, with the page's header actions and what each is on the
    /// record for `user`, as a model's resource gives it.
    async fn form_record(
        &self,
        user: &R::User,
        store: &R::Store,
        record: &R::Model,
        operation: Operation,
        can_view: bool,
    ) -> laravel::Result<FormRecord> {
        let schema = self.schema();
        let attributes = match to_json(record)? {
            Value::Object(attributes) => attributes,
            _ => Map::new(),
        };
        let version = self.version(store, record, &schema)?;
        let (mut shown, entries, infolist) = match (operation, &self.declaration.infolist) {
            (Operation::View, Some(infolist)) => {
                let access = infolist
                    .access_on(
                        user,
                        record,
                        &[&self.record_actions, &self.view_actions],
                        version.as_ref(),
                    )
                    .await?;
                let keys = [Some(<R::Model as Row>::KEY), self.declaration.record_title_attribute];
                let shown: Map<String, Value> = keys
                    .into_iter()
                    .flatten()
                    .filter_map(|key| Some((key.to_owned(), attributes.get(key)?.clone())))
                    .collect();
                let entries = infolist.entry_states(record, &attributes, &access).await?;
                (Value::Object(shown), entries, Some(infolist.to_schema_for(&access)))
            }
            _ => {
                let entries = self.form().entry_states(operation, record, &attributes)?;
                let mut shown = self.edit_record(record, &schema)?;
                if let (Some(version), Value::Object(shown)) = (&version, &mut shown) {
                    shown.insert("version".to_owned(), version.clone());
                }
                (shown, entries, None)
            }
        };
        if let Value::Object(shown) = &mut shown {
            shown.extend(entries.values);
        }
        let locked_form = match operation {
            Operation::Edit => crate::macro_support::locked_form(self.form(), user, &attributes, None).await?,
            _ => None,
        };
        let actions = match operation {
            Operation::View => &self.view_actions,
            _ => &self.edit_actions,
        };
        let mut action_states = actions.states(user, record).await?;
        if let Some(version) = version.as_ref().filter(|_| actions.requires_version()) {
            actions.with_version(&mut action_states, version);
        }
        Ok(FormRecord {
            key: key_value(record)?,
            record: shown,
            entry_urls: entries.urls,
            header_actions: actions.to_schema_for(user).await?,
            action_states,
            can_view,
            locked_form,
            infolist,
        })
    }

    /// The schema of the resource's pages, with every field, column and action.
    fn schema(&self) -> schema::Resource {
        let declaration = &self.declaration;
        schema::Resource {
            v: Version,
            slug: self.labels.slug.clone(),
            model_label: self.labels.model_label.text(),
            plural_model_label: self.labels.plural_model_label.text(),
            navigation_label: self.labels.navigation_label.text(),
            record_route_key_name: <R::Model as Row>::KEY.to_owned(),
            record_title_attribute: declaration.record_title_attribute.map(str::to_owned),
            form: self.form().to_schema(),
            infolist: declaration.infolist.as_ref().map(Infolist::to_schema),
            table: schema::Table {
                record_actions: self.record_actions.to_schema(),
                toolbar_actions: self.toolbar_actions.to_schema(),
                ..crate::macro_support::resource_table(self.table(), declaration.record_title_attribute)
            },
            max_content_width: declaration.max_content_width,
            form_actions_are_sticky: declaration.form_actions_are_sticky,
            autosave: declaration.autosave,
            breadcrumbs: Vec::new(),
        }
    }

    /// The page of records that the list's query asks the store for, with what the user may do to
    /// each: a numbered page when the store counts its records, or else one that offers the next
    /// page while this one is full.
    async fn list(
        &self,
        user: &R::User,
        store: &R::Store,
        query: TableQuery,
        limit: Option<u64>,
    ) -> laravel::Result<IndexRecords> {
        let table = self.table().for_user(Some(user)).await?;
        let query = client_query(&table, query);
        let mut asked = SourceQuery::new(&table, &query);
        if let Some(limit) = limit {
            (asked.page, asked.per_page) = (1, limit);
        }
        let page = store.records(&asked, user).await?;
        let mut schema = self.schema();
        // The columns that the user may see, those with a visibility check included, as the page shows them.
        schema.table = crate::macro_support::resource_table(&table, self.declaration.record_title_attribute);
        let shown = index_attributes(&schema);
        let mut rows = Vec::with_capacity(page.rows.len());
        let mut index = IndexRecords {
            records: Value::Null,
            can: BTreeMap::new(),
            record_urls: BTreeMap::new(),
            record_actions: BTreeMap::new(),
            bulk_actions: BTreeMap::new(),
            record_versions: BTreeMap::new(),
            groups: None,
            summaries: None,
            lazy_states: None,
            filter_indicators: table.filter_indicators(&query.filters),
            scroll: None,
            search_capped: false,
        };
        for record in &page.rows {
            let key = record_key(record)?;
            let mut row = project(&to_json(record)?, &shown);
            if let Value::Object(row) = &mut row {
                row.extend(table.computed_states(record, LazyStates::Inline));
            }
            match table.record_url_of(record) {
                RecordUrl::Page => {}
                RecordUrl::Url(url) => {
                    index.record_urls.insert(key.clone(), Some(url));
                }
                RecordUrl::Disabled => {
                    index.record_urls.insert(key.clone(), None);
                }
            }
            let version = match self.record_actions.requires_version()
                || self.toolbar_actions.requires_version()
                || table.has_editable_columns()
            {
                true => self.version(store, record, &schema)?,
                false => None,
            };
            let mut states = self.record_actions.states(user, record).await?;
            if let Some(version) = version.as_ref().filter(|_| self.record_actions.requires_version()) {
                self.record_actions.with_version(&mut states, version);
            }
            index.record_actions.insert(key.clone(), states);
            let allowed = self.toolbar_actions.allowed(user, record).await?;
            let selectable = !allowed.is_empty();
            if selectable {
                index.bulk_actions.insert(key.clone(), allowed);
            }
            if let Some(version) = version
                .filter(|_| (selectable && self.toolbar_actions.requires_version()) || table.has_editable_columns())
            {
                index.record_versions.insert(key.clone(), version);
            }
            index.can.insert(key, self.abilities(user, record).await?);
            rows.push(row);
        }
        let full = rows.len() as u64 >= asked.per_page;
        let mut records = match page.total {
            Some(total) => serde_json::to_value(Paginator::new(rows, total, asked.per_page, asked.page))?,
            // laravel-rust's `SimplePaginator` has no public constructor, so its JSON is written here.
            None => {
                let from = (!rows.is_empty()).then(|| asked.offset() + 1);
                let to = from.map(|from| from + rows.len() as u64 - 1);
                json!({
                    "current_page": asked.page,
                    "data": rows,
                    "from": from,
                    "to": to,
                    "per_page": asked.per_page,
                    "next_page_url": full.then(|| format!("?page={}", asked.page + 1)),
                    "prev_page_url": (asked.page > 1).then(|| format!("?page={}", asked.page - 1)),
                })
            }
        };
        crate::macro_support::resolve_image_urls(&table, &mut records, <R::Model as Row>::KEY, &index.can).await?;
        table.render_values(&mut records);
        index.records = records;
        Ok(index)
    }

    /// The keys of the records that the list's query matches, in key order, page after page of the
    /// store's, each passed to `keep` until it says to stop.
    async fn each_key(
        &self,
        user: &R::User,
        store: &R::Store,
        query: &TableQuery,
        mut keep: impl FnMut(String) -> bool,
    ) -> laravel::Result<()> {
        let table = self.table().for_user(Some(user)).await?;
        let mut asked = SourceQuery::new(&table, query);
        asked.sort = vec![(<R::Model as Row>::KEY, SortDirection::Asc)];
        asked.per_page = READ_PAGE;
        asked.page = 1;
        loop {
            let page = store.records(&asked, user).await?;
            let read = page.rows.len() as u64;
            for record in &page.rows {
                if !keep(record_key(record)?) {
                    return Ok(());
                }
            }
            if read < asked.per_page {
                return Ok(());
            }
            asked.page += 1;
        }
    }

    /// The validated input of a create or an update by `user`, of `record` on an update, with the
    /// uploads of its file fields stored, which the save then settles.
    async fn validate(
        &self,
        user: &R::User,
        operation: Operation,
        record: Option<&R::Model>,
        input: Map<String, Value>,
        related: &[(&str, &dyn Resource<R::User>)],
    ) -> laravel::Result<(FormData<R::Model>, StoredFiles)> {
        let form = self.form();
        let stored = match record {
            Some(record) => match to_json(record)? {
                Value::Object(stored) => Some(stored),
                _ => return Err(laravel::abort(500)),
            },
            None => None,
        };
        let rules = match &self.declaration.rules {
            Some(rules) => rules(user, record),
            None => Rules::new(),
        };
        let mut input = FormInput::validate(
            form,
            operation,
            user,
            input,
            stored.as_ref(),
            rules,
            &[],
            &[],
            |column: &'static str| -> Rule {
                unreachable!("the panel refuses to boot with the unique field `{column}` of a store-backed resource")
            },
        )
        .await?;
        let except = record.map(record_key).transpose()?;
        input
            .check_relationships(form, user, related, stored.as_ref(), except.as_deref())
            .await?;
        input.stop_precognition(form, operation, user, |_| {}).await?;
        let record = stored.map(Value::Object);
        let key = except.map(Value::String);
        let files = input
            .store_files(
                form,
                &self.labels.slug,
                record.as_ref(),
                key.as_ref(),
                &ItemKeys::default(),
            )
            .await?;
        let data = input.take_data();
        input.finish()?;
        Ok((data, files))
    }
}

impl<R: StoreResource> Resource<R::User> for R {
    fn identity(&self) -> &dyn ResourceIdentity<R::User> {
        self
    }

    fn navigation(&self) -> &dyn ResourceNavigation<R::User> {
        self
    }

    fn schema(&self) -> &dyn ResourceSchema<R::User> {
        self
    }

    fn reads(&self) -> &dyn ResourceReads<R::User> {
        self
    }

    /// A store that neither creates, updates nor deletes records has no writes.
    fn writes(&self) -> Option<&dyn ResourceWrites<R::User>> {
        [Capability::Create, Capability::Update, Capability::Delete]
            .into_iter()
            .any(StoreParts::<R>::can)
            .then_some(self)
    }

    fn authorization(&self) -> &dyn ResourceAuthorization<R::User> {
        self
    }

    fn actions(&self) -> &dyn ResourceActions<R::User> {
        self
    }

    fn tenancy(&self) -> Option<&dyn ResourceTenancy> {
        Some(self)
    }

    fn activity_log(&self) -> Option<&dyn ResourceActivityLog<R::User>> {
        match self.parts().declaration.activity_log {
            true => Some(self),
            false => None,
        }
    }
}

impl<R: StoreResource> ResourceIdentity<R::User> for R {
    fn slug(&self) -> &str {
        &self.parts().labels.slug
    }

    fn labels(&self) -> &Labels {
        &self.parts().labels
    }

    fn model(&self) -> TypeId {
        TypeId::of::<R::Model>()
    }

    fn problems(&self) -> &[String] {
        &self.parts().problems
    }

    fn doctor<'a>(&'a self) -> Option<BoxFuture<'a, crate::macro_support::Inspection>> {
        None
    }

    /// The relationship fields of the form, which hold the keys of a model's records.
    fn relationships(&self) -> Vec<(&'static str, TypeId)> {
        self.parts()
            .form()
            .fields()
            .filter_map(|field| Some((field.name(), field.relationship()?.model()?)))
            .collect()
    }

    fn route_key_of<'a>(&'a self, user: &'a R::User, key: &'a str) -> BoxFuture<'a, Option<String>> {
        let _ = (user, key);
        Box::pin(async { Ok(None) })
    }

    /// A store has no transaction: the write runs as it is.
    fn transaction<'a>(&'a self, write: BoxFuture<'a, ()>) -> BoxFuture<'a, ()> {
        write
    }

    fn has_transactions(&self) -> bool {
        false
    }

    fn record_title(&self, record: &(dyn Any + Send + Sync)) -> laravel::Result<String> {
        let record = record.downcast_ref::<R::Model>().ok_or_else(|| laravel::abort(500))?;
        match self.parts().title_of(record)? {
            Some(title) => Ok(title),
            None => record_key(record),
        }
    }

    fn cluster(&self) -> Option<ClusterInfo> {
        self.parts().declaration.cluster
    }
}

impl<R: StoreResource> ResourceNavigation<R::User> for R {
    fn navigation_label(&self) -> String {
        self.parts().labels.navigation_label.text()
    }

    fn navigation_icon(&self) -> Option<Icon> {
        self.parts().declaration.navigation_icon
    }

    fn navigation_group(&self) -> Option<String> {
        self.parts().declaration.navigation_group.map(|group| group())
    }

    fn navigation_sort(&self) -> Option<i32> {
        self.parts().declaration.navigation_sort
    }

    fn should_register_navigation(&self) -> bool {
        self.parts().declaration.navigation
    }

    fn navigation_badge<'a>(&'a self, user: &'a R::User) -> Option<BoxFuture<'a, Option<Badge>>> {
        let _ = user;
        None
    }

    fn navigation_parent_item(&self) -> Option<NavigationParent> {
        self.parts().declaration.navigation_parent_item
    }

    fn navigation_active_icon(&self) -> Option<Icon> {
        self.parts().declaration.navigation_active_icon
    }
}

impl<R: StoreResource> ResourceSchema<R::User> for R {
    fn declared(&self) -> schema::Resource {
        self.parts().schema()
    }

    fn form_for<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, (schema::Form, FieldAccess)> {
        Box::pin(form_for(self, self.parts().form(), user))
    }

    fn form_fields(&self) -> Vec<&Field> {
        self.parts().form().fields().collect()
    }

    fn form_actions(&self) -> Vec<&FormActionEntry> {
        self.parts().form().actions().collect()
    }

    fn table_actions_for<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, TableActions> {
        Box::pin(async move {
            Ok(TableActions {
                record_actions: self.parts().record_actions.to_schema_for(user).await?,
                toolbar_actions: self.parts().toolbar_actions.to_schema_for(user).await?,
            })
        })
    }

    fn page_headers(&self) -> PageHeaders {
        PageHeaders {
            edit: self.parts().edit_actions.to_schema(),
            view: self.parts().view_actions.to_schema(),
            ..PageHeaders::default()
        }
    }

    fn offers_impersonation(&self) -> bool {
        let parts = self.parts();
        [&parts.record_actions, &parts.edit_actions, &parts.view_actions]
            .into_iter()
            .any(|actions| actions.offers_impersonation())
    }

    fn index_schema<'a>(
        &'a self,
        user: Option<&'a R::User>,
        related: &'a [(&'a str, &'a dyn Resource<R::User>)],
    ) -> BoxFuture<'a, schema::Resource> {
        let _ = related;
        Box::pin(async move {
            let parts = self.parts();
            let table = parts.table().for_user(user).await?;
            let actions = match user {
                Some(user) => self.table_actions_for(user).await?,
                None => TableActions::default(),
            };
            let mut schema = parts.schema();
            schema.table = schema::Table {
                record_actions: actions.record_actions,
                toolbar_actions: actions.toolbar_actions,
                ..crate::macro_support::resource_table(&table, parts.declaration.record_title_attribute)
            };
            if let Some(infolist) = &parts.declaration.infolist {
                schema.infolist = Some(infolist.to_schema_for(&infolist.access(user).await?));
            }
            Ok(schema)
        })
    }

    fn is_table_read_only<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, bool> {
        Box::pin(async move { Ok(self.parts().table().for_user(Some(user)).await?.is_read_only()) })
    }

    fn relation_managers(&self) -> &[RelationManager<R::User>] {
        &[]
    }

    // D49: an AI client reads what the user may read, unless the resource closes it.
    fn mcp_access(&self) -> &Exposure {
        static READ: Exposure = Exposure::read();
        &READ
    }
}

impl<R: StoreResource> ResourceReads<R::User> for R {
    fn relationship_options<'a>(
        &'a self,
        user: &'a R::User,
        field: &'a str,
        related: &'a dyn Resource<R::User>,
        search: Option<&'a str>,
        record: Option<&'a str>,
    ) -> BoxFuture<'a, Vec<schema::SelectOption>> {
        Box::pin(async move {
            self.parts()
                .form()
                .relationship_options(user, field, related, search, record)
                .await
        })
    }

    fn relationship_options_for<'a>(
        &'a self,
        user: &'a R::User,
        field: &'a str,
        related: &'a dyn Resource<R::User>,
        values: &'a [Value],
    ) -> BoxFuture<'a, Vec<Option<schema::SelectOption>>> {
        Box::pin(async move {
            self.parts()
                .form()
                .relationship_options_for(user, field, related, values)
                .await
        })
    }

    fn dependent_options<'a>(
        &'a self,
        field: &'a str,
        parent: Value,
    ) -> BoxFuture<'a, Option<Vec<schema::SelectOption>>> {
        Box::pin(self.parts().form().dependent_options(field, parent))
    }

    /// A store's records are no model's related records, so they are no relationship's options.
    fn record_options<'a>(
        &'a self,
        user: &'a R::User,
        options: &'a RecordOptions,
    ) -> BoxFuture<'a, laravel::pagination::Paginator<schema::SelectOption>> {
        let _ = user;
        let page = laravel::pagination::Paginator::new(Vec::new(), 0, options.limit(), options.page());
        Box::pin(async move { Ok(page) })
    }

    fn record_options_for<'a>(
        &'a self,
        user: &'a R::User,
        options: &'a RecordOptions,
        keys: &'a [Value],
    ) -> BoxFuture<'a, Vec<Option<schema::SelectOption>>> {
        let _ = (user, options);
        Box::pin(async move { Ok(vec![None; keys.len()]) })
    }

    fn can_choose<'a>(
        &'a self,
        user: &'a R::User,
        options: &'a RecordOptions,
        keys: &'a [String],
    ) -> BoxFuture<'a, bool> {
        let _ = (user, options, keys);
        Box::pin(async { Ok(false) })
    }

    fn tree_node<'a>(&'a self, parent: &'a str, key: &'a Value) -> BoxFuture<'a, Option<(String, Value)>> {
        let _ = (parent, key);
        Box::pin(async { Ok(None) })
    }

    fn index<'a>(
        &'a self,
        user: Option<&'a R::User>,
        query: TableQuery,
        narrowing: Narrowing,
    ) -> BoxFuture<'a, IndexRecords> {
        Box::pin(async move {
            let user = member(user)?;
            let trace = Trace::new(self.slug(), "index");
            trace.authorize(R::check_view_any(user)).await?.authorize()?;
            let parts = self.parts();
            let query = crate::macro_support::validate_filters(parts.table(), query).await?;
            let store = laravel::resolve::<R::Store>().await?;
            trace.query(parts.list(user, &store, query, narrowing.limit())).await
        })
    }

    /// The number of records that the query matches: the store's total, or else every key counted.
    fn count<'a>(&'a self, user: Option<&'a R::User>, query: TableQuery) -> BoxFuture<'a, u64> {
        Box::pin(async move {
            let user = member(user)?;
            let trace = Trace::new(self.slug(), "index");
            trace.authorize(R::check_view_any(user)).await?.authorize()?;
            let parts = self.parts();
            let table = parts.table().for_user(Some(user)).await?;
            let query = crate::macro_support::validate_filters(&table, client_query(&table, query)).await?;
            let store = laravel::resolve::<R::Store>().await?;
            let mut asked = SourceQuery::new(&table, &query);
            (asked.page, asked.per_page) = (1, 1);
            if let Some(total) = store.records(&asked, user).await?.total {
                return Ok(total);
            }
            let mut count = 0;
            parts
                .each_key(user, &store, &query, |_| {
                    count += 1;
                    true
                })
                .await?;
            Ok(count)
        })
    }

    fn matching_keys<'a>(
        &'a self,
        user: &'a R::User,
        query: TableQuery,
        except: Vec<String>,
        limit: u64,
    ) -> BoxFuture<'a, Vec<String>> {
        Box::pin(async move {
            let trace = Trace::new(self.slug(), "index");
            trace.authorize(R::check_view_any(user)).await?.authorize()?;
            let parts = self.parts();
            let table = parts.table().for_user(Some(user)).await?;
            let query = client_query(&table, crate::macro_support::validate_filters(&table, query).await?);
            let store = laravel::resolve::<R::Store>().await?;
            let mut keys = Vec::new();
            parts
                .each_key(user, &store, &query, |key| {
                    if !except.contains(&key) {
                        keys.push(key);
                    }
                    (keys.len() as u64) < limit
                })
                .await?;
            Ok(keys)
        })
    }

    fn view_record<'a>(
        &'a self,
        user: Option<&'a R::User>,
        key: &'a str,
        related: &'a [(&'a str, &'a dyn Resource<R::User>)],
    ) -> BoxFuture<'a, FormRecord> {
        let _ = related;
        Box::pin(async move {
            let user = member(user)?;
            let parts = self.parts();
            if !parts.declaration.pages.view {
                return Err(laravel::abort(404));
            }
            let trace = Trace::new(self.slug(), "view");
            let store = laravel::resolve::<R::Store>().await?;
            let record = trace.query(find::<R>(&store, user, key)).await?;
            trace
                .authorize(R::check(user, &record, RecordAbility::View))
                .await?
                .authorize()?;
            parts.form_record(user, &store, &record, Operation::View, true).await
        })
    }

    fn lazy_entries<'a>(
        &'a self,
        user: Option<&'a R::User>,
        key: &'a str,
        section: &'a str,
        related: &'a [(&'a str, &'a dyn Resource<R::User>)],
    ) -> BoxFuture<'a, schema::EntryStates> {
        let _ = related;
        Box::pin(async move {
            let user = member(user)?;
            let trace = Trace::new(self.slug(), "view");
            let store = laravel::resolve::<R::Store>().await?;
            let record = trace.query(find::<R>(&store, user, key)).await?;
            trace
                .authorize(R::check(user, &record, RecordAbility::View))
                .await?
                .authorize()?;
            let Some(infolist) = &self.parts().declaration.infolist else {
                return Ok(schema::EntryStates::default());
            };
            let Value::Object(attributes) = to_json(&record)? else {
                return Ok(schema::EntryStates::default());
            };
            let access = infolist.access_to(Some(user), &record).await?;
            infolist.lazy_entry_states(section, &record, &attributes, &access).await
        })
    }

    fn expansion<'a>(&'a self, user: Option<&'a R::User>, key: &'a str) -> BoxFuture<'a, Option<schema::EntryStates>> {
        Box::pin(async move {
            let user = member(user)?;
            // The expansion belongs to the list, so it shows what the list may.
            let trace = Trace::new(self.slug(), "index");
            trace.authorize(R::check_view_any(user)).await?.authorize()?;
            let table = self.parts().table().for_user(Some(user)).await?;
            let store = laravel::resolve::<R::Store>().await?;
            let record = trace.query(find::<R>(&store, user, key)).await?;
            let Value::Object(attributes) = to_json(&record)? else {
                return Ok(None);
            };
            table.expansion_states(Some(user), &record, &attributes).await
        })
    }

    fn edit_record<'a>(&'a self, user: &'a R::User, key: &'a str) -> BoxFuture<'a, FormRecord> {
        Box::pin(async move {
            let parts = self.parts();
            if !parts.declaration.pages.edit {
                return Err(laravel::abort(404));
            }
            let trace = Trace::new(self.slug(), "edit");
            let store = laravel::resolve::<R::Store>().await?;
            let record = trace.query(find::<R>(&store, user, key)).await?;
            trace
                .authorize(R::check(user, &record, RecordAbility::Update))
                .await?
                .authorize()?;
            let can_view = parts.declaration.pages.view
                && trace
                    .authorize(R::check(user, &record, RecordAbility::View))
                    .await?
                    .allowed();
            parts
                .form_record(user, &store, &record, Operation::Edit, can_view)
                .await
        })
    }
}

impl<R: StoreResource> ResourceWrites<R::User> for R {
    fn store<'a>(
        &'a self,
        user: &'a R::User,
        input: Map<String, Value>,
        related: &'a [(&'a str, &'a dyn Resource<R::User>)],
        database_transactions: bool,
    ) -> BoxFuture<'a, SavedRecord> {
        let _ = database_transactions;
        Box::pin(async move {
            let parts = self.parts();
            if !parts.declaration.pages.create {
                return Err(laravel::abort(404));
            }
            let trace = Trace::new(self.slug(), "store");
            trace.authorize(R::check_create(user)).await?.authorize()?;
            let (data, files) = trace
                .validate(parts.validate(user, Operation::Create, None, input, related))
                .await?;
            let created = async {
                let store = laravel::resolve::<R::Store>().await?;
                trace.write(store.create(data, user)).await
            }
            .await;
            // Once the store holds the record, it holds its files too, whatever fails after.
            let record = files.settle(created).await?;
            let (panel, actor, origin) = written_by(user)?;
            laravel::event::dispatch(RecordCreated {
                panel,
                resource: self.slug().to_owned(),
                key: key_value(&record)?,
                actor,
                origin,
                changes: changes(None, Some(&record))?,
            })
            .await?;
            parts.saved(user, &record).await
        })
    }

    fn update<'a>(
        &'a self,
        user: &'a R::User,
        key: &'a str,
        input: Map<String, Value>,
        related: &'a [(&'a str, &'a dyn Resource<R::User>)],
        database_transactions: bool,
    ) -> BoxFuture<'a, Update> {
        let _ = database_transactions;
        Box::pin(async move {
            let parts = self.parts();
            if !parts.declaration.pages.edit {
                return Err(laravel::abort(404));
            }
            let mut input = input;
            // Without the version check, a field of the form may be named `version`.
            let sent = match parts.declaration.version_check {
                true => input.remove("version"),
                false => None,
            };
            let trace = Trace::new(self.slug(), "update");
            let store = laravel::resolve::<R::Store>().await?;
            let record = trace.query(find::<R>(&store, user, key)).await?;
            trace
                .authorize(R::check(user, &record, RecordAbility::Update))
                .await?
                .authorize()?;
            let schema = parts.schema();
            let current = parts.version(&store, &record, &schema)?;
            let conflict = |record: &R::Model, version: Option<Value>| -> laravel::Result<Update> {
                let Value::Object(theirs) = parts.edit_record(record, &schema)? else {
                    return Err(laravel::abort(500));
                };
                Ok(Update::Conflict(schema::Conflict {
                    theirs,
                    version: version.unwrap_or(Value::Null),
                }))
            };
            // A store without versions of its own is checked by the hash of the edit record.
            if let Some(sent) = &sent
                && store.version(&record).is_none()
                && current.as_ref() != Some(sent)
            {
                return conflict(&record, current);
            }
            let (data, files) = trace
                .validate(parts.validate(user, Operation::Edit, Some(&record), input, related))
                .await?;
            // A store without versions of its own was checked above.
            let version = sent
                .as_ref()
                .filter(|_| store.version(&record).is_some())
                .map(crate::action::version_text);
            let saved = match trace.write(store.update(key, version.as_deref(), data, user)).await {
                // Once the store holds the record, it holds its files too, whatever fails after.
                Ok(Stored::Saved(saved)) => {
                    files.commit().await?;
                    saved
                }
                // A conflict wrote nothing, so the files it stored go with it.
                Ok(Stored::Stale(theirs)) => {
                    files.discard().await;
                    let version = parts.version(&store, &theirs, &schema)?;
                    return conflict(&theirs, version);
                }
                Err(error) => {
                    files.discard().await;
                    return Err(error);
                }
            };
            let changes = changes(Some(&record), Some(&saved))?;
            if !changes.is_empty() {
                let (panel, actor, origin) = written_by(user)?;
                laravel::event::dispatch(RecordUpdated {
                    panel,
                    resource: self.slug().to_owned(),
                    key: key_value(&saved)?,
                    actor,
                    origin,
                    changes,
                })
                .await?;
            }
            Ok(Update::Saved(parts.saved(user, &saved).await?))
        })
    }

    fn delete_model<'a>(&'a self, user: &'a R::User, record: &'a (dyn Any + Send + Sync)) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let record = record.downcast_ref::<R::Model>().ok_or_else(|| laravel::abort(500))?;
            let store = laravel::resolve::<R::Store>().await?;
            store.delete(&record_key(record)?, user).await
        })
    }
}

impl<R: StoreResource> ResourceAuthorization<R::User> for R {
    /// A store reads its records for a user, so a guest lists none of them.
    fn can_view_any<'a>(&'a self, user: Option<&'a R::User>) -> BoxFuture<'a, bool> {
        Box::pin(async move {
            match user {
                Some(user) => Ok(R::check_view_any(user).await?.allowed()),
                None => Ok(false),
            }
        })
    }

    fn can_create<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, bool> {
        Box::pin(async move { Ok(self.parts().declaration.pages.create && R::check_create(user).await?.allowed()) })
    }

    fn has_create_page(&self) -> bool {
        self.parts().declaration.pages.create
    }

    fn owner<'a>(&'a self, user: &'a R::User, key: &'a str, page: RecordPage) -> BoxFuture<'a, Owner> {
        Box::pin(async move {
            let store = laravel::resolve::<R::Store>().await?;
            let record = find::<R>(&store, user, key).await?;
            let ability = match page {
                RecordPage::Edit => RecordAbility::Update,
                RecordPage::View => RecordAbility::View,
            };
            R::check(user, &record, ability).await?.authorize()?;
            Ok(Owner::new(record))
        })
    }

    fn record<'a>(&'a self, user: &'a R::User, key: &'a str) -> BoxFuture<'a, Owner> {
        Box::pin(async move {
            let store = laravel::resolve::<R::Store>().await?;
            Ok(Owner::new(find::<R>(&store, user, key).await?))
        })
    }

    /// A store's records have no model query to narrow.
    fn scope(&self, user: Option<&R::User>, query: ModelQuery) -> ModelQuery {
        let _ = user;
        query
    }

    fn access<'a>(
        &'a self,
        user: &'a R::User,
        record: &'a (dyn Any + Send + Sync),
        ability: RecordAbility,
    ) -> BoxFuture<'a, Access> {
        Box::pin(async move {
            let record = record.downcast_ref::<R::Model>().ok_or_else(|| laravel::abort(500))?;
            R::check(user, record, ability).await
        })
    }
}

impl<R: StoreResource> ResourceActions<R::User> for R {
    fn undo_offer<'a>(
        &'a self,
        user: &'a R::User,
        key: &'a str,
        undo: &'a str,
    ) -> BoxFuture<'a, Option<crate::NotificationAction>> {
        Box::pin(async move {
            let action = self.parts().record_action(undo)?;
            let store = laravel::resolve::<R::Store>().await?;
            let record = find::<R>(&store, user, key).await?;
            action.undo_offer(user, &record).await
        })
    }

    fn run_action<'a>(
        &'a self,
        user: &'a R::User,
        key: &'a str,
        action: &'a str,
        input: Map<String, Value>,
        version: Option<&'a str>,
        related: &'a [(&'a str, &'a dyn Resource<R::User>)],
        database_transactions: bool,
    ) -> BoxFuture<'a, ActionResult> {
        let _ = database_transactions;
        Box::pin(async move {
            let parts = self.parts();
            let name = action;
            let action = parts.record_action(name)?;
            let trace = Trace::new(self.slug(), action.name());
            let store = laravel::resolve::<R::Store>().await?;
            let mut record = trace.query(find::<R>(&store, user, key)).await?;
            trace.authorize(action.authorize(user, &record)).await?;
            action.throttle(user, self.slug(), key).await?;
            if action.replica().is_some() {
                return Err(laravel::Error::msg(format!(
                    "{} can't copy a record with `ReplicateAction`: a store creates its records from the Create page",
                    parts.declaration.name
                )));
            }
            if action.requires_version() || version.is_some() {
                let current = parts.version(&store, &record, &parts.schema())?;
                action
                    .check_version(version, current.as_ref(), &parts.labels.model_label.text())
                    .await?;
            }
            let relationships = Relationships::new(self, related).for_action(name);
            let mut input = input;
            // The selected records' keys reach the action only for the records that the store finds.
            if let Some(field) = action.selected_records_field() {
                let wanted: Vec<String> =
                    crate::macro_support::selected_keys(input.remove(field), parts.table().selection_limit())?;
                let mut keys = Vec::with_capacity(wanted.len());
                for wanted in wanted {
                    if let Some(selected) = store.find(&wanted, user).await? {
                        keys.push(key_value(&selected)?);
                    }
                }
                input.insert(field.to_owned(), Value::Array(keys));
            }
            if let Some(using) = action.replaced_delete() {
                delete_record::<R>(user, record, Some(using)).await?;
                return DeleteAction::deleted::<R>().await;
            }
            let before = record.clone();
            let (result, files) = trace
                .write(action.run(user, &mut record, input, &relationships))
                .await?;
            // A download action's first request checked the run, which its link makes.
            if result.is_pending_download() {
                return Ok(result);
            }
            let ran = async {
                let (panel, actor, origin) = written_by(user)?;
                laravel::event::dispatch(ActionRan {
                    panel,
                    resource: self.slug().to_owned(),
                    key: key_value(&record)?,
                    actor,
                    origin,
                    action: action.name().into(),
                    changes: changes(Some(&before), Some(&record))?,
                })
                .await
            }
            .await;
            files.settle(ran).await.map(|()| result)
        })
    }

    fn action_modal<'a>(
        &'a self,
        user: &'a R::User,
        key: &'a str,
        action: &'a str,
        input: Option<Map<String, Value>>,
        related: &'a [(&'a str, &'a dyn Resource<R::User>)],
    ) -> BoxFuture<'a, schema::ActionModal> {
        Box::pin(async move {
            let actions = self.parts().actions_of(action.split('.').next().unwrap_or_default())?;
            let store = laravel::resolve::<R::Store>().await?;
            let record = find::<R>(&store, user, key).await?;
            let relationships = Relationships::new(self, related).for_action(action);
            actions
                .modal(user, &record, &to_json(&record)?, action, input, &relationships)
                .await
        })
    }

    fn action_upload<'a>(
        &'a self,
        user: &'a R::User,
        key: Option<&'a str>,
        action: &'a str,
        path: &'a str,
    ) -> BoxFuture<'a, FileRules> {
        Box::pin(async move {
            let Some(key) = key else {
                return Err(laravel::abort(404));
            };
            let actions = self.parts().actions_of(action.split('.').next().unwrap_or_default())?;
            let store = laravel::resolve::<R::Store>().await?;
            let record = find::<R>(&store, user, key).await?;
            actions.upload(user, &record, action, path).await
        })
    }

    fn run_bulk_action<'a>(
        &'a self,
        user: &'a R::User,
        action: &'a str,
        keys: &'a [String],
        versions: BTreeMap<String, String>,
        input: Map<String, Value>,
        related: &'a [(&'a str, &'a dyn Resource<R::User>)],
        database_transactions: bool,
    ) -> BoxFuture<'a, BulkOutcome> {
        let _ = database_transactions;
        Box::pin(async move {
            let parts = self.parts();
            let bulk_action = parts.toolbar_actions.find(action)?;
            let slug = self.slug();
            let trace = Trace::new(slug, bulk_action.name());
            bulk_action.throttle(user, slug).await?;
            let relationships = Relationships::new(self, related);
            let run = bulk_action
                .prepare(user, input, &relationships)
                .await?
                .versions(versions);
            if run.is_atomic() {
                return Err(laravel::Error::msg(format!(
                    "{} can't run the atomic bulk action `{}`: a store has no transaction to write every record or \
                     none in",
                    parts.declaration.name,
                    run.name(),
                )));
            }
            let store = laravel::resolve::<R::Store>().await?;
            let schema = parts.schema();
            let mut outcome = run.outcome(keys);
            let mut allowed = Vec::new();
            let budget = TimeBudget::start::<R::User>().await?;
            for (index, key) in keys.iter().enumerate() {
                if !run.is_all_records() && budget.is_spent() {
                    for key in &keys[index..] {
                        outcome.set(key, None, budget.not_attempted());
                    }
                    break;
                }
                let Some(mut record) = trace.query(store.find(key, user)).await? else {
                    continue;
                };
                let title = parts.title_of(&record)?;
                if let Some(rejected) = trace.authorize(run.rejection(user, &record)).await? {
                    outcome.set(key, title, rejected);
                    continue;
                }
                // A record changed since the list showed it is left out, of a collection's run too.
                if run.requires_version() {
                    let checked = async {
                        run.check_version(key, parts.version(&store, &record, &schema)?.as_ref())
                            .await
                    }
                    .await;
                    if let Err(stale) = checked {
                        outcome.record(key, title, Err(stale));
                        continue;
                    }
                }
                if run.is_all_records() {
                    outcome.set(key, title, RecordOutcome::NotAttempted(None));
                    allowed.push(record);
                    continue;
                }
                let ran = async {
                    let before = record.clone();
                    trace.write(run.run(user, &mut record)).await?;
                    bulk_action_ran::<R>(slug, user, run.name(), &before, &record).await?;
                    Ok(true)
                }
                .await;
                outcome.record(key, title, ran);
            }
            if allowed.is_empty() {
                return Ok(outcome);
            }
            let ran_on: Vec<String> = allowed.iter().map(record_key).collect::<laravel::Result<_>>()?;
            let before = allowed.clone();
            match trace.write(run.run_all(user, &mut allowed)).await {
                Ok(result) => {
                    for (before, record) in before.iter().zip(&allowed) {
                        bulk_action_ran::<R>(slug, user, run.name(), before, record).await?;
                    }
                    outcome.collect(&ran_on, result);
                }
                Err(error) => outcome.fail_all(&ran_on, &error),
            }
            Ok(outcome)
        })
    }
}

impl<R: StoreResource> ResourceTenancy for R {
    fn tenant_ownership(&self) -> crate::tenancy::TenantOwnership {
        crate::tenancy::TenantOwnership::Store
    }

    fn requires_tenant_subscription(&self) -> Option<bool> {
        self.parts().declaration.requires_tenant_subscription
    }
}

impl<R: StoreResource> ResourceActivityLog<R::User> for R {
    /// The record's key, when the policy's `view` lets `user` see its timeline.
    fn activity_subject<'a>(&'a self, user: &'a R::User, key: &'a str) -> BoxFuture<'a, Option<String>> {
        Box::pin(async move {
            let store = laravel::resolve::<R::Store>().await?;
            let Some(record) = store.find(key, user).await? else {
                return Ok(None);
            };
            if !R::check(user, &record, RecordAbility::View).await?.allowed() {
                return Ok(None);
            }
            Ok(Some(key_text(&key_value(&record)?)))
        })
    }

    /// What `user` may reach of the records whose keys are `keys`: a record that the store doesn't
    /// find for them may be outside their reach as well as gone, so it is hidden.
    fn activity_reach<'a>(&'a self, user: &'a R::User, keys: &'a [String]) -> BoxFuture<'a, Vec<ActivityReach>> {
        Box::pin(async move {
            let store = laravel::resolve::<R::Store>().await?;
            let mut reach = Vec::with_capacity(keys.len());
            for key in keys {
                reach.push(match store.find(key, user).await? {
                    Some(record) if R::check(user, &record, RecordAbility::View).await?.allowed() => {
                        ActivityReach::Viewable {
                            route_key: record_key(&record)?,
                        }
                    }
                    _ => ActivityReach::Hidden,
                });
            }
            Ok(reach)
        })
    }
}

/// `user`, whom a store reads its records for: a guest, `None`, is a `403`, since the store has no
/// user to read for.
fn member<U>(user: Option<&U>) -> laravel::Result<&U> {
    user.ok_or_else(|| laravel::abort(403))
}

/// The record of the store whose key is `key`, as `user` may see it, or a `404`.
async fn find<R: StoreResource>(store: &R::Store, user: &R::User, key: &str) -> laravel::Result<R::Model> {
    store.find(key, user).await?.ok_or_else(|| laravel::abort(404))
}

/// The record as the pages receive it.
fn to_json<M: Row>(record: &M) -> laravel::Result<Value> {
    Ok(to_wire(serde_json::to_value(record)?))
}

/// The record's key, as the write events carry it.
fn key_value<M: Row>(record: &M) -> laravel::Result<Value> {
    Ok(to_json(record)?.get(M::KEY).cloned().unwrap_or(Value::Null))
}

/// What a write changed in the record's fields, from `before` to `after`: every field on a create or
/// a delete, and those whose value changed on an update.
fn changes<M: Row>(before: Option<&M>, after: Option<&M>) -> laravel::Result<Vec<FieldChange>> {
    let fields = |record: Option<&M>| -> laravel::Result<Map<String, Value>> {
        Ok(match record.map(to_json).transpose()? {
            Some(Value::Object(fields)) => fields,
            _ => Map::new(),
        })
    };
    let (old, new) = (fields(before)?, fields(after)?);
    let names = new.keys().chain(old.keys().filter(|name| !new.contains_key(*name)));
    Ok(names
        .filter_map(|name| {
            let (old, new) = (old.get(name), new.get(name));
            let changed = before.is_none() || after.is_none() || old != new;
            changed.then(|| FieldChange {
                field: name.clone(),
                old: old.cloned().unwrap_or(Value::Null),
                new: new.cloned().unwrap_or(Value::Null),
            })
        })
        .collect())
}

/// `record` with the attributes `names` alone.
fn project(record: &Value, names: &[String]) -> Value {
    Value::Object(
        names
            .iter()
            .filter_map(|name| Some((name.clone(), record.get(name)?.clone())))
            .collect(),
    )
}

/// `query` as the server reads it for `table`: without its search when the browser searches the
/// records of a client-side table itself.
fn client_query<M: 'static>(table: &Table<M>, query: TableQuery) -> TableQuery {
    match table.is_client_side() {
        true => TableQuery {
            search: None,
            search_columns: BTreeMap::default(),
            ..query
        },
        false => query,
    }
}

/// Dispatches `BulkActionRan` with what the bulk action named `action` changed in `record`, which
/// was `before`.
async fn bulk_action_ran<R: StoreResource>(
    slug: &str,
    user: &R::User,
    action: &str,
    before: &R::Model,
    record: &R::Model,
) -> laravel::Result<()> {
    let (panel, actor, origin) = written_by(user)?;
    laravel::event::dispatch(BulkActionRan {
        panel,
        resource: slug.to_owned(),
        key: key_value(record)?,
        actor,
        origin,
        action: action.to_owned(),
        changes: changes(Some(before), Some(record))?,
    })
    .await
}

/// Deletes `record` of the store-backed resource `R` for `user`, through the replaced write when an action
/// replaces the delete, or else the store, and dispatches `RecordDeleted` with the values that the
/// fields had, as `R`'s [`ModelResource::delete`] does.
pub async fn delete_record<R: StoreResource>(
    user: &R::User,
    record: R::Model,
    using: Option<&crate::ReplacedDelete<R::Model, R::User>>,
) -> laravel::Result<()> {
    let labels = R::labels();
    let trace = Trace::new(&labels.slug, "delete");
    let key = key_value(&record)?;
    let changes = changes(Some(&record), None)?;
    match using {
        Some(using) => trace.write(using.call(record, user)).await?,
        None => {
            let store = laravel::resolve::<R::Store>().await?;
            trace.write(store.delete(&record_key(&record)?, user)).await?;
        }
    }
    let (panel, actor, origin) = written_by(user)?;
    laravel::event::dispatch(RecordDeleted {
        panel,
        resource: labels.slug.clone(),
        key,
        actor,
        origin,
        changes,
    })
    .await
}

/// The URL of `page` of the store-backed resource `R`, whose records' keys are text, in the panel `P`.
pub fn url<R: StoreResource, P: crate::PanelId>(page: ResourcePage<'_, str>) -> laravel::Result<String> {
    page.url::<R::User, P>(&R::labels().slug)
}

/// The URL of `page` of the store-backed resource `R` in the request's panel, or else in the panel
/// [`Admin`](crate::Admin), which a run's redirect follows.
pub fn current_url<R: StoreResource>(page: ResourcePage<'_, str>) -> laravel::Result<String> {
    crate::resource_url::current_url::<R::User, str>(page, &R::labels().slug, false)
}

/// The URL of `page` of `record`, a record of the store-backed resource `R`, in the request's panel.
pub fn record_url<R: StoreResource>(record: &R::Model, page: RecordPage) -> laravel::Result<String> {
    let key = record_key(record)?;
    current_url::<R>(match page {
        RecordPage::Edit => ResourcePage::Edit(&key),
        RecordPage::View => ResourcePage::View(&key),
    })
}

/// The names that a store-backed resource derives from its record's type, `M`, by its declared
/// [`Row::NAME`], as a model's resource derives them from its model's name: `MediaFile`'s records
/// are listed at `media-files`.
pub fn row_labels<M: Row>() -> Labels {
    Labels::new(M::NAME)
}
