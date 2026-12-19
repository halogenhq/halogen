// The store is resolved from the container on each call, so a store that holds a client or a disk registers once, as a
// `#[singleton]`.

use std::any::TypeId;
use std::collections::{BTreeMap, HashMap};
use std::future::Future;
use std::sync::Arc;

use laravel::auth::Access;
use laravel::validation::{Rule, Rules};
use schemars::Schema;
use serde_json::{Map, Value};

use super::hooks::{StoreAdditions, StoreRegistration, WrittenHooks};
use super::{Capability, RecordStore, StoreUse, Stored, record_key, store_problems};
use crate::action::changes as action_changes;
use crate::action::queued::TimeBudget;
use crate::action::run::{ran_on_record, ran_on_resource};
use crate::action::{
    ActionGroup, ActionName, ActionResult, Actions, ActionsSpec, BulkActions, BulkActionsSpec, BulkCheck, BulkOutcome,
    DeleteAction, DeleteBulkAction, EditAction, QueuedRun, RecordAction, RecordLessAction, RecordOutcome, ViewAction,
};
use crate::activity_log::timeline::opened_pages;
use crate::activity_log::{ActivityReach, key_text};
use crate::cluster::ClusterInfo;
use crate::entries::{InfolistAccess, InfolistSpec};
use crate::events::{ActionRan, BulkActionRan, FieldChange, RecordCreated, RecordDeleted, RecordUpdated};
use crate::form::{
    Field, FieldAccess, FormData, FormSpec, ItemKeys, Operation, StoredFiles, UploadTarget, json_schema,
};
use crate::http::user_decisions::decided_once;
use crate::i18n::Label;
use crate::macro_support::{FormActionEntry, FormInput, dispatch_write, form_access, table_for, to_wire, written_by};
use crate::navigation::{Badge, NavigationParent};
use crate::panel::AbilityList;
use crate::records::{ExposedActions, ExposedSchema, exposed_schema};
use crate::relation_manager::RelationManager;
use crate::resource::Sealed;
use crate::resource::attributes::{attribute_of, attributes_of};
use crate::resource::decisions::{ReadRecord, reading};
use crate::resource::engine::actions::sent_keys;
use crate::resource::engine::aggregates::{Aggregated, Aggregation};
use crate::resource::engine::finders::record_object;
use crate::resource::pages::action_page;
use crate::resource::{
    Abilities, BoxFuture, ErasedRecord, Exposure, FormRecord, IndexRecords, Labels, ModelQuery, Narrowing, PageHeader,
    PageHeaders, RecordLessPage, RecordOptions, Revisions, SavedRecord, SchemaAnswer, TableActions, TableActionsAccess,
    TableAnswer, TableQuery, Update, ViewedRecords, Write, decode_key, edit_attributes, registration_slug,
    version_token,
};
use crate::resource::{
    ResourceActions, ResourceActivityLog, ResourceAuthorization, ResourceCapabilities, ResourceIdentity,
    ResourceNavigation, ResourceReads, ResourceSchema, ResourceTenancy, ResourceWrites, RunsOn,
};
use crate::schema::{self, BuiltinActionName, Icon, Version, Width, props::ColumnSummaries};
use crate::table::{RecordUrl, Row, SortDirection, SourceQuery, TableAccess, TableSource, TableSpec, records_of};
use crate::trace::Trace;
use crate::widgets::{WidgetConfiguration, Widgets};
use crate::{ModelResource, PanelUser, PolicyAbility, RecordAbility, Resource, ResourcePage, SubNavigationPage};
use laravel::validation::InvalidInput;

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

    /// Whether the list's modals create and edit the records, as `simple` declares, in place of a
    /// create and an edit page.
    const SIMPLE: bool = false;

    /// The hooks that the resource's `impl StoreHooks` writes. None by default.
    fn hooks() -> WrittenHooks<Self> {
        WrittenHooks::default()
    }

    /// Whether the policy's `view_any` lets `user` list the records.
    fn check_view_any(user: &Self::User) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// The policy's methods that the resource's pages call, which the panel lists and its
    /// [`authorize_with`](crate::Panel::authorize_with) hooks answer first.
    fn policy_abilities() -> Vec<PolicyAbility>;

    /// The policy's type, which tells its abilities apart from another policy's of the same name.
    fn policy_type() -> TypeId;

    /// Each ability with the policy method that decides it, for `halogen:mcp`.
    #[cfg(feature = "dev-mcp")]
    fn policy_methods() -> Vec<(&'static str, String)>;

    /// The panel's user whose key is `key`, or none when the users' type isn't a model, for
    /// `halogen:mcp`.
    #[cfg(feature = "dev-mcp")]
    fn user_by_key(key: &str) -> BoxFuture<'_, Option<Self::User>>;
}

/// The pages of a store-backed resource besides its list, each of which needs its store to be able
/// to do something. A resource has each unless it opts out, as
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
    pub form: FormSpec,
    /// The list's table.
    pub table: TableSpec,
    /// What the View page shows, or else the form read-only.
    pub infolist: Option<InfolistSpec>,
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
    /// The sidebar group of the resource's item, matched by its key.
    pub navigation_group: Option<fn() -> Label>,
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
    /// What the resource opens to AI, which its `fn ai` declares.
    pub ai: Exposure,
    /// What the resource opens to the panel's HTTP API, which its `fn api` declares.
    pub api: Exposure,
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
    record_actions: ActionsSpec<R::User>,
    toolbar_actions: BulkActionsSpec<R::User>,
    index_actions: ActionsSpec<R::User>,
    create_actions: ActionsSpec<R::User>,
    edit_actions: ActionsSpec<R::User>,
    view_actions: ActionsSpec<R::User>,
    sub_navigation: Vec<SubNavigationPage<R::User>>,
    header_widgets: Vec<WidgetConfiguration<R::User>>,
    footer_widgets: Vec<WidgetConfiguration<R::User>>,
    registration: Option<StoreRegistration>,
    problems: Vec<String>,
    revisions: Revisions,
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
    /// can't serve, a table that sorts, searches or filters in a way that the store doesn't, a
    /// field that only a model's table can check, such as a unique one, and a
    /// table that only a model's query can list, such as one with tabs or groups.
    pub fn new(declaration: StoreDeclaration<R>) -> Self {
        Self::with(declaration, StoreAdditions::default())
    }

    /// The resource that `declaration` declares, as [`new`](Self::new) builds it, with `additions`.
    pub fn with(mut declaration: StoreDeclaration<R>, additions: StoreAdditions<R>) -> Self {
        let StoreAdditions {
            index_header_actions,
            create_header_actions,
            record_sub_navigation,
            header_widgets,
            footer_widgets,
            registration,
        } = additions;
        declaration.pages.create &= registration
            .as_ref()
            .is_none_or(|registration| registration.has_create_page);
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
        let toolbar_actions = declaration.toolbar_actions.take().unwrap_or_else(|| {
            if can(Capability::Delete) {
                BulkActions::new().add::<DeleteBulkAction>()
            } else {
                BulkActions::new()
            }
        });
        let edit_actions = declaration.edit_header_actions.take().unwrap_or_else(|| {
            let mut actions = Actions::new();
            if R::SIMPLE {
                return actions;
            }
            if pages.view {
                actions = actions.add::<ViewAction>();
            }
            if can(Capability::Delete) {
                actions = actions.add::<DeleteAction>();
            }
            actions
        });
        let view_actions = declaration.view_header_actions.take().unwrap_or_else(|| {
            if pages.edit {
                Actions::new().add::<EditAction>()
            } else {
                Actions::new()
            }
        });
        let mut parts = Self {
            labels: match &registration {
                Some(registration) => registration.labels.clone(),
                None => R::labels(),
            },
            record_actions: record_actions.into(),
            toolbar_actions: toolbar_actions.into(),
            index_actions: index_header_actions.unwrap_or_default().into(),
            create_actions: create_header_actions.unwrap_or_default().into(),
            edit_actions: edit_actions.into(),
            view_actions: view_actions.into(),
            sub_navigation: record_sub_navigation.map_or_else(Vec::new, crate::SubNavigation::into_vec),
            header_widgets: header_widgets.map_or_else(Vec::new, Widgets::into_vec),
            footer_widgets: footer_widgets.map_or_else(Vec::new, Widgets::into_vec),
            registration,
            problems: Vec::new(),
            revisions: Revisions::default(),
            declaration,
        };
        parts.problems = parts.check();
        parts
    }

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
            delete: record_lists.iter().any(|actions| actions.deletes_records())
                || self.toolbar_actions.has_builtin(BuiltinActionName::Delete),
            actions: record_lists
                .iter()
                .any(|actions| !actions.record_action_names().is_empty())
                || !self.toolbar_actions.to_schema().is_empty(),
        };
        problems.extend(store_problems::<R::User, R::Store>(name, uses, &self.declaration.table));
        problems.extend(self.declaration.table.callback_problems::<R::User>(name));
        if self.declaration.form.fields().next().is_none() {
            for (page, has, opt_out) in [
                ("a Create page", pages.create, "without_create_page"),
                ("an Edit page", pages.edit, "without_edit_page"),
            ] {
                if has {
                    problems.push(format!(
                        "{name} has {page}, whose form has no field: give the resource `fn form`, or leave the page \
                         out with `{opt_out}`"
                    ));
                }
            }
        }
        problems.extend(self.exposure_problems());
        problems.extend(self.page_problems());
        if let Err(error) = self.declaration.form.check(&[]) {
            problems.push(format!("{name}: {error}"));
        }
        for field in self.declaration.form.fields() {
            if field.is_unique() {
                problems.push(format!(
                    "{name} can't check that `{}` is unique, which only a model's table can: check it in the store's \
                     `create` and `update`",
                    field.name(),
                ));
            }
            if field.related_value().is_some() {
                problems.push(format!(
                    "{name}'s store writes the record alone, not the related value of its `{}` field, which a plugin \
                     keeps in rows of its own: keep the value in the record that the store saves",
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
                !table.query_filters().is_empty() || table.has_query_callbacks(),
                "a filter whose `query_with` narrows a model's query",
            ),
            (
                table.has_search_callback(),
                "a `search_with` that narrows a model's query",
            ),
            (
                !table.named_sorts().is_empty(),
                "a named sort, whose `query_with` orders a model's query",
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

    fn page_problems(&self) -> Vec<String> {
        let name = self.declaration.name;
        let mut problems = SubNavigationPage::problems(&self.sub_navigation, name);
        for (place, actions) in [
            ("index_header_actions", &self.index_actions),
            ("create_header_actions", &self.create_actions),
        ] {
            for action in actions.record_action_names() {
                problems.push(format!(
                    "{name}'s `{place}` shows `{action}`, which runs on a record, and the page has none: show it in \
                     `record_actions`, `edit_header_actions` or `view_header_actions`"
                ));
            }
        }
        for page in self
            .sub_navigation
            .iter()
            .filter_map(SubNavigationPage::relation_manager)
        {
            problems.push(format!(
                "{name}'s `record_sub_navigation` shows the relation manager of `{}`, which a resource over a record \
                 store doesn't have",
                page.manager().relationship()
            ));
        }
        problems
    }

    // An interface runs what the pages run, so it opens nothing that they don't.
    fn exposure_problems(&self) -> Vec<String> {
        let name = self.declaration.name;
        let record_lists = self.action_lists();
        let mut problems = Vec::new();
        for (hook, exposure) in [("ai", &self.declaration.ai), ("api", &self.declaration.api)] {
            for &action in exposure.actions() {
                let runs = record_lists
                    .iter()
                    .any(|actions| actions.find(action).is_ok() || actions.find_record_less(action).is_ok())
                    || self.toolbar_actions.find_record_less(action).is_ok();
                if !runs {
                    problems.push(format!(
                        "{name}'s `{hook}` opens the action `{action}`, which the resource doesn't run: show it in \
                         `record_actions`, a page's header actions or `toolbar_actions`"
                    ));
                }
            }
            let delete = <DeleteAction as ActionName>::NAME;
            if exposure.deletes && !record_lists.iter().any(|actions| actions.find(delete).is_ok()) {
                problems.push(format!(
                    "{name}'s `{hook}` opens deleting a record, which the resource doesn't run: show `DeleteAction` in \
                     `record_actions` or a record page's header actions"
                ));
            }
            for &action in exposure.bulk_actions() {
                if self.toolbar_actions.find(action).is_err() {
                    problems.push(format!(
                        "{name}'s `{hook}` opens the bulk action `{action}`, which the resource doesn't run: show it in \
                         `toolbar_actions`"
                    ));
                }
            }
            for &relation in exposure.relation_managers() {
                problems.push(format!(
                    "{name}'s `{hook}` opens the relation manager of `{relation}`, which a resource over a record store \
                     doesn't have"
                ));
            }
        }
        problems
    }

    // What its parts check beside its policy, as a declared resource's do.
    fn list_abilities<'p>(&'p self, list: &mut AbilityList<'p, R::User>) {
        let declaration = &self.declaration;
        declaration.form.list_abilities(list);
        declaration.table.list_abilities(list);
        if let Some(infolist) = &declaration.infolist {
            infolist.list_abilities(list);
        }
        for actions in self.action_lists() {
            actions.list_abilities(list);
            for (_, form) in actions.modal_forms() {
                form.list_abilities(list);
            }
        }
        self.toolbar_actions.list_abilities(list);
        for (_, form) in self.toolbar_actions.modal_forms() {
            form.list_abilities(list);
        }
        for widget in self.header_widgets.iter().chain(&self.footer_widgets) {
            widget.list_abilities(list);
        }
        for page in &self.sub_navigation {
            page.list_abilities(list);
        }
    }

    fn action_lists(&self) -> [&ActionsSpec<R::User>; 5] {
        [
            &self.record_actions,
            &self.index_actions,
            &self.create_actions,
            &self.edit_actions,
            &self.view_actions,
        ]
    }

    // A page's header action or one of the toolbar's, on no record.
    fn record_less_action(&self, name: &str) -> laravel::Result<&RecordLessAction<R::User>> {
        [
            &self.index_actions,
            &self.create_actions,
            &self.edit_actions,
            &self.view_actions,
        ]
        .into_iter()
        .find_map(|actions| actions.find_record_less(name).ok())
        .map_or_else(|| self.toolbar_actions.find_record_less(name), Ok)
    }

    fn form(&self) -> &FormSpec {
        &self.declaration.form
    }

    fn table(&self) -> &TableSpec {
        &self.declaration.table
    }

    fn can(capability: Capability) -> bool {
        <R::Store as RecordStore<R::User>>::CAPABILITIES.contains(&capability)
    }

    fn record_action(&self, name: &str) -> laravel::Result<&RecordAction<R::User>> {
        self.record_actions
            .find(name)
            .or_else(|_| self.edit_actions.find(name))
            .or_else(|_| self.view_actions.find(name))
    }

    fn actions_of(&self, name: &str) -> laravel::Result<&ActionsSpec<R::User>> {
        [&self.record_actions, &self.edit_actions, &self.view_actions]
            .into_iter()
            .find(|actions| actions.find(name).is_ok())
            .ok_or_else(|| laravel::abort(404))
    }

    fn title_of(&self, record: &R::Model) -> laravel::Result<Option<String>> {
        if let Some(title) = R::hooks().record_title {
            return Ok(Some(title(record)));
        }
        let Some(name) = self.declaration.record_title_attribute else {
            return Ok(None);
        };
        Ok(crate::macro_support::option_text(&attribute_of(record, name)?))
    }

    fn edit_record(&self, record: &R::Model, schema: &schema::Resource) -> laravel::Result<Value> {
        let names = edit_attributes(schema);
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        self.form()
            .format_states(Value::Object(attributes_of(record, &names, Map::new())?))
    }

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

    async fn abilities(&self, user: &R::User, record: &R::Model) -> laravel::Result<Abilities> {
        let pages = self.declaration.pages;
        let mut can = Vec::new();
        if pages.view && R::check(user, record, RecordAbility::View).await?.allowed() {
            can.push(schema::props::RecordAbility::View);
        }
        if pages.edit && R::check(user, record, RecordAbility::Update).await?.allowed() {
            can.push(schema::props::RecordAbility::Update);
        }
        if Self::can(Capability::Delete) && R::check(user, record, RecordAbility::Delete).await?.allowed() {
            can.push(schema::props::RecordAbility::Delete);
        }
        Ok(can)
    }

    async fn saved(&self, user: &R::User, operation: Operation, record: &R::Model) -> laravel::Result<SavedRecord> {
        let hooks = R::hooks();
        let (redirect, notification) = match operation {
            Operation::Create => (hooks.create_page_redirect, hooks.created_notification),
            _ => (hooks.edit_page_redirect, hooks.saved_notification),
        };
        Ok(SavedRecord {
            key: record_key(record)?,
            model_key: key_value(record)?,
            can: self.abilities(user, record).await?,
            title: self.title_of(record)?,
            redirect: redirect.map(|redirect| page_url::<R>(redirect(record))).transpose()?,
            notification: notification.map(|notification| notification(record)),
        })
    }

    async fn form_record(
        &self,
        user: &R::User,
        store: &R::Store,
        read: &ReadRecord,
        operation: Operation,
        can_view: bool,
    ) -> laravel::Result<FormRecord> {
        let record = read.record().downcast_ref::<R::Model>()?;
        let schema = self.schema();
        let attributes = match to_json(record)? {
            Value::Object(attributes) => attributes,
            _ => Map::new(),
        };
        let version = self.version(store, record, &schema)?;
        let (mut shown, entries, infolist, lazy_sections) = match (operation, &self.declaration.infolist) {
            (Operation::View, Some(infolist)) => {
                let access = infolist
                    .access_on(
                        user,
                        read.record(),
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
                let entries = infolist.entry_states(read.record(), &attributes, &access).await?;
                let lazy_sections = infolist.lazy_sections(&access);
                (Value::Object(shown), entries, Some(access), lazy_sections)
            }
            _ => {
                let entries = self.form().entry_states(operation, read.record(), &attributes)?;
                let mut shown = self.edit_record(record, &schema)?;
                if let (Some(fill), Value::Object(shown)) = (R::hooks().mutate_before_fill, &mut shown) {
                    let mut data = FormData::from_values(std::mem::take(shown));
                    fill(&mut data, record, user).await?;
                    *shown = data.into_values();
                }
                if let (Some(version), Value::Object(shown)) = (&version, &mut shown) {
                    shown.insert("version".to_owned(), version.clone());
                }
                (shown, entries, None, Vec::new())
            }
        };
        if let Value::Object(shown) = &mut shown {
            shown.extend(entries.values);
            if let Some(title) = R::hooks().record_title {
                shown.insert(schema::RECORD_TITLE.to_owned(), Value::String(title(record)));
            }
        }
        let locked_form = match operation {
            Operation::Edit => {
                let reason = lock_reason::<R>(record, user).await?;
                crate::macro_support::locked_form(self.form(), user, &attributes, reason).await?
            }
            _ => None,
        };
        let actions = match operation {
            Operation::View => &self.view_actions,
            _ => &self.edit_actions,
        };
        let mut action_states = actions
            .states(user, &ErasedRecord::new(&self.labels.slug, record))
            .await?;
        if let Some(version) = version.as_ref().filter(|_| actions.requires_version()) {
            actions.set_version(&mut action_states, version);
        }
        Ok(FormRecord {
            model: read.clone(),
            key: key_value(record)?,
            record: shown,
            entry_urls: entries.urls,
            header_actions: actions.schema_for(user).await?,
            action_badges: actions.badges(user, &action_states),
            action_states,
            can_view,
            locked_form,
            infolist,
            lazy_sections,
        })
    }

    fn schema(&self) -> schema::Resource {
        schema::Resource {
            form: self.form().to_schema(),
            infolist: self.declaration.infolist.as_ref().map(InfolistSpec::to_schema),
            table: schema::Table {
                record_actions: self.record_actions.to_schema(),
                toolbar_actions: self.toolbar_actions.to_schema(),
                ..self.table_schema(self.table())
            },
            ..self.settings()
        }
    }

    fn table_schema(&self, table: &TableSpec) -> schema::Table {
        crate::macro_support::resource_table(table, self.declaration.record_title_attribute)
    }

    fn settings(&self) -> schema::Resource {
        let declaration = &self.declaration;
        schema::Resource {
            v: Version,
            slug: self.labels.slug.clone(),
            model_label: self.labels.model_label.text(),
            plural_model_label: self.labels.plural_model_label.text(),
            navigation_label: self.labels.navigation_label.text(),
            record_route_key_name: <R::Model as Row>::KEY.to_owned(),
            record_title_attribute: declaration.record_title_attribute.map(str::to_owned),
            max_content_width: declaration.max_content_width,
            form_actions_are_sticky: declaration.form_actions_are_sticky,
            autosave: declaration.autosave,
            ..schema::Resource::default()
        }
    }

    async fn list(
        &self,
        user: &R::User,
        store: &R::Store,
        query: TableQuery,
        limit: Option<u64>,
    ) -> laravel::Result<IndexRecords> {
        let table = table_for(self.table(), Some(user)).await?;
        let query = client_query(&table, query);
        let mut asked = SourceQuery::new(&table, <R::Model as Row>::KEY, &query);
        if let Some(limit) = limit {
            (asked.page, asked.per_page) = (1, limit);
        }
        let page = store.records(&asked, user).await?;
        let mut schema = self.schema();
        // The columns that the user may see, those with a visibility check included, as the page shows them.
        schema.table = self.table_schema(&table);
        let mut index = IndexRecords {
            records: Value::Null,
            can: BTreeMap::new(),
            record_urls: BTreeMap::new(),
            record_actions: BTreeMap::new(),
            record_icon_nodes: schema::IconNodes::new(),
            bulk_actions: BTreeMap::new(),
            record_versions: BTreeMap::new(),
            groups: None,
            page_summaries: None,
            all_summaries: None,
            lazy_states: None,
            filter_indicators: table.filter_indicators(&query.filters),
            scroll: None,
            search_capped: false,
            options: Vec::new(),
        };
        for record in &page.rows {
            let key = record_key(record)?;
            let erased = ErasedRecord::new(&self.labels.slug, record);
            match table.record_url_of(&erased) {
                RecordUrl::Page => {}
                RecordUrl::Url(url) => {
                    index.record_urls.insert(key.clone(), Some(url));
                }
                RecordUrl::Disabled => {
                    index.record_urls.insert(key.clone(), None);
                }
            }
            let version = if self.record_actions.requires_version()
                || self.toolbar_actions.requires_version()
                || table.has_editable_columns()
            {
                self.version(store, record, &schema)?
            } else {
                None
            };
            let (mut states, allowed, can) = reading(Some(user), record, async {
                let states = self.record_actions.states(user, &erased).await?;
                let allowed = self.toolbar_actions.allowed(user, &erased).await?;
                Ok::<_, laravel::Error>((states, allowed, self.abilities(user, record).await?))
            })
            .await?;
            if let Some(version) = version.as_ref().filter(|_| self.record_actions.requires_version()) {
                self.record_actions.set_version(&mut states, version);
            }
            index.record_actions.insert(key.clone(), states);
            let selectable = !allowed.is_empty();
            if selectable {
                index.bulk_actions.insert(key.clone(), allowed);
            }
            if let Some(version) = version
                .filter(|_| (selectable && self.toolbar_actions.requires_version()) || table.has_editable_columns())
            {
                index.record_versions.insert(key.clone(), version);
            }
            index.can.insert(key, can);
        }
        let records = records_of(
            &table,
            &schema,
            &page,
            &asked,
            "page",
            &index.can,
            R::hooks().record_title,
        )
        .await?;
        index.record_icon_nodes = table.record_icon_nodes(&records, &index.record_actions);
        index.records = records;
        Ok(index)
    }

    async fn each_key(
        &self,
        user: &R::User,
        store: &R::Store,
        query: &TableQuery,
        mut keep: impl FnMut(String) -> bool,
    ) -> laravel::Result<()> {
        let table = table_for(self.table(), Some(user)).await?;
        let mut asked = SourceQuery::new(&table, <R::Model as Row>::KEY, query);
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

    async fn validate(
        &self,
        user: &R::User,
        operation: Operation,
        record: Option<&R::Model>,
        write: Write,
        related: &[(&str, &dyn Resource<R::User>)],
    ) -> laravel::Result<(FormData<R::Model>, StoredFiles)> {
        let form = self.form();
        let stored = match record {
            Some(record) => Some(record_object::<R::Model>(to_json(record)?)?),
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
            write,
            stored.as_ref(),
            rules,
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

impl<R: StoreResource> Sealed for R {}

impl<R: StoreResource> Resource<R::User> for R {
    fn identity(&self) -> &dyn ResourceIdentity<R::User> {
        self
    }
}

impl<R: StoreResource> ResourceCapabilities<R::User> for R {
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
        self.parts().declaration.activity_log.then_some(self)
    }

    #[cfg(feature = "dev-mcp")]
    fn development(&self) -> Option<&dyn crate::resource::ResourceDevelopment<R::User>> {
        Some(self)
    }
}

#[cfg(feature = "dev-mcp")]
impl<R: StoreResource> crate::resource::ResourceDevelopment<R::User> for R {
    fn model_name(&self) -> &'static str {
        crate::boot::short_name::<R::Model>()
    }

    fn policy(&self) -> Vec<(&'static str, String)> {
        R::policy_methods()
    }

    fn declaration(&self) -> crate::dev_mcp::ResourceDeclaration {
        let parts = self.parts();
        let actions = ExposedActions {
            records: &parts.action_lists(),
            toolbar: &parts.toolbar_actions,
        };
        crate::dev_mcp::resource_declaration(
            parts.form(),
            parts.table(),
            parts.declaration.infolist.as_ref(),
            actions,
            parts.declaration.record_title_attribute,
        )
    }

    fn find_user<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Option<R::User>> {
        R::user_by_key(key)
    }

    fn has_edit_page(&self) -> bool {
        self.parts().declaration.pages.edit
    }
}

impl<R: StoreResource> ResourceIdentity<R::User> for R {
    fn slug(&self) -> &str {
        &self.parts().labels.slug
    }

    fn model_label(&self) -> String {
        self.parts().labels.model_label.text()
    }

    fn plural_model_label(&self) -> String {
        self.parts().labels.plural_model_label.text()
    }

    fn model(&self) -> TypeId {
        TypeId::of::<R::Model>()
    }

    fn record_route_key_name(&self) -> &'static str {
        <R::Model as Row>::KEY
    }

    fn record_title_attribute(&self) -> Option<&'static str> {
        self.parts().declaration.record_title_attribute
    }

    fn record_title(&self, record: &ErasedRecord<'_>) -> laravel::Result<String> {
        let record = record.downcast_ref::<R::Model>()?;
        match self.parts().title_of(record)? {
            Some(title) => Ok(title),
            None => record_key(record),
        }
    }

    fn record_key(&self, record: &ErasedRecord<'_>) -> laravel::Result<Value> {
        key_value(record.downcast_ref::<R::Model>()?)
    }

    fn cluster(&self) -> Option<ClusterInfo> {
        let parts = self.parts();
        let registration = parts.registration.as_ref();
        registration
            .and_then(|registration| registration.cluster)
            .or(parts.declaration.cluster)
    }

    fn is_simple(&self) -> bool {
        R::SIMPLE
    }

    fn default_registration_slug(&self) -> Option<String> {
        let registration = self.parts().registration.as_ref()?;
        Some(registration.default_slug.clone())
    }
}

impl<R: StoreResource> ResourceNavigation<R::User> for R {
    fn declared_slug(&self) -> &str {
        &self.parts().labels.slug
    }

    fn navigation_label(&self) -> String {
        self.parts().labels.navigation_label.text()
    }

    fn navigation_icon(&self) -> Option<Icon> {
        let parts = self.parts();
        let registration = parts.registration.as_ref();
        registration
            .and_then(|registration| registration.navigation_icon)
            .or(parts.declaration.navigation_icon)
    }

    fn navigation_group(&self) -> Option<Label> {
        let parts = self.parts();
        let registration = parts.registration.as_ref();
        registration
            .and_then(|registration| registration.navigation_group.clone())
            .or_else(|| parts.declaration.navigation_group.map(|group| group()))
    }

    fn navigation_sort(&self) -> Option<i32> {
        let parts = self.parts();
        let registration = parts.registration.as_ref();
        registration
            .and_then(|registration| registration.navigation_sort)
            .or(parts.declaration.navigation_sort)
    }

    fn should_register_navigation(&self) -> bool {
        self.parts().declaration.navigation
    }

    fn navigation_badge<'a>(&'a self, user: &'a R::User) -> Option<BoxFuture<'a, Option<Badge>>> {
        R::hooks().navigation_badge.map(|badge| badge(user))
    }

    fn has_navigation_badge(&self) -> bool {
        R::hooks().navigation_badge.is_some()
    }

    fn sub_navigation(&self) -> &[SubNavigationPage<R::User>] {
        &self.parts().sub_navigation
    }

    fn page_heading<'a>(
        &'a self,
        user: &'a R::User,
        page: ResourcePage<'a, ErasedRecord<'a>>,
    ) -> BoxFuture<'a, schema::PageHeading> {
        Box::pin(async move {
            let hooks = R::hooks();
            match (page, hooks.page_heading, hooks.record_heading) {
                (ResourcePage::Index, Some(heading), _) => heading(RecordLessPage::Index, user).await,
                (ResourcePage::Create, Some(heading), _) => heading(RecordLessPage::Create, user).await,
                (ResourcePage::Edit(record), _, Some(heading)) => {
                    heading(Operation::Edit, record.downcast_ref::<R::Model>()?, user).await
                }
                (ResourcePage::View(record), _, Some(heading)) => {
                    heading(Operation::View, record.downcast_ref::<R::Model>()?, user).await
                }
                _ => Ok(schema::PageHeading::default()),
            }
        })
    }

    fn has_record_headings(&self) -> bool {
        R::hooks().record_heading.is_some()
    }

    fn navigation_parent_item(&self) -> Option<NavigationParent> {
        self.parts().declaration.navigation_parent_item
    }

    fn navigation_active_icon(&self) -> Option<Icon> {
        self.parts().declaration.navigation_active_icon
    }
}

impl<R: StoreResource> ResourceSchema<R::User> for R {
    fn problems(&self) -> &[String] {
        &self.parts().problems
    }

    fn list_abilities<'p>(&'p self, list: &mut AbilityList<'p, R::User>) {
        self.parts().list_abilities(list);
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

    // A store's columns hold what their closures read, whose types it doesn't name.
    fn attribute_schema(&self, name: &str) -> Option<Schema> {
        let parts = self.parts();
        let mut columns = parts.table().iter_columns();
        let entries = parts.declaration.infolist.iter().flat_map(InfolistSpec::all_entries);
        let is_computed = columns.any(|column| column.name() == name && column.is_computed())
            || entries.into_iter().any(|shown| shown.entry.computes(name));
        (!is_computed).then(json_schema::any)
    }

    fn infolist(&self) -> Option<&InfolistSpec> {
        self.parts().declaration.infolist.as_ref()
    }

    fn expansion(&self) -> Option<&InfolistSpec> {
        self.parts().table().expansion()
    }

    fn declared(&self) -> schema::Resource {
        self.parts().schema()
    }

    fn revision(&self) -> laravel::Result<Arc<str>> {
        let parts = self.parts();
        parts.revisions.current(|| {
            // `schema` leaves out the columns that a policy decides.
            let every_column = parts.table().for_access(&TableAccess::default());
            (parts.schema(), parts.table_schema(&every_column))
        })
    }

    fn table_answer<'a>(&'a self, user: Option<&'a R::User>) -> BoxFuture<'a, TableAnswer> {
        Box::pin(async move {
            let table = table_for(self.parts().table(), user).await?;
            Ok(TableAnswer {
                access: table.seen().clone(),
                ..TableAnswer::default()
            })
        })
    }

    fn schema_answer<'a>(&'a self, user: Option<&'a R::User>) -> BoxFuture<'a, SchemaAnswer> {
        Box::pin(async move {
            let parts = self.parts();
            Ok(SchemaAnswer {
                slug: parts.labels.slug.clone(),
                table: self.table_answer(user).await?,
                // A guest runs no action.
                actions: match user {
                    Some(user) => Some(TableActionsAccess {
                        record_actions: parts.record_actions.access(user).await?,
                        toolbar_actions: parts.toolbar_actions.access(user).await?,
                    }),
                    None => None,
                },
                infolist: match &parts.declaration.infolist {
                    Some(infolist) => infolist.access(user).await?,
                    None => InfolistAccess::default(),
                },
                ..SchemaAnswer::default()
            })
        })
    }

    fn table_schema_for(&self, answer: &TableAnswer) -> schema::Table {
        let parts = self.parts();
        parts.table_schema(&parts.table().for_access(&answer.access))
    }

    fn schema_for(&self, answer: &SchemaAnswer) -> schema::Resource {
        let parts = self.parts();
        let mut table = self.table_schema_for(&answer.table);
        if let Some(actions) = &answer.actions {
            table.record_actions = parts.record_actions.to_schema_for(&actions.record_actions);
            table.toolbar_actions = parts.toolbar_actions.to_schema_for(&actions.toolbar_actions);
        }
        let infolist = parts.declaration.infolist.as_ref();
        schema::Resource {
            slug: answer.slug.clone(),
            breadcrumbs: answer.breadcrumbs.clone(),
            infolist: infolist.map(|infolist| infolist.to_schema_for(&answer.infolist)),
            table,
            ..parts.settings()
        }
    }

    fn loads_filter_options(&self) -> bool {
        self.parts().table().loads_filter_options()
    }

    /// A store's table has no relationship filter, so it offers what each select filter's `options_with` gives
    /// `user` alone.
    fn offer_related<'a>(
        &'a self,
        user: Option<&'a R::User>,
        related: &'a [(&'a str, &'a dyn Resource<R::User>)],
        table: &'a mut schema::Table,
    ) -> BoxFuture<'a, ()> {
        if !self.parts().table().loads_filter_options() {
            return Box::pin(async { Ok(()) });
        }
        crate::resource::engine::options::offer_related(self.parts().table(), &[], user, related, table)
    }

    fn form_access<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, Arc<FieldAccess>> {
        Box::pin(form_access(self, self.parts().form(), user))
    }

    // A store's record has no related record to edit.
    fn record_form_access<'a>(&'a self, user: &'a R::User, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, FieldAccess> {
        let _ = record;
        Box::pin(async move { Ok(FieldAccess::clone(&*ResourceSchema::form_access(self, user).await?)) })
    }

    /// A store reads for a user, so a guest sees none of its records.
    fn guest_form_access(&self) -> BoxFuture<'_, FieldAccess> {
        Box::pin(async { Err(laravel::abort(403)) })
    }

    fn form_schema_for(&self, access: &FieldAccess) -> schema::Form {
        self.parts().form().to_schema_for(access)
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
                record_actions: self.parts().record_actions.schema_for(user).await?,
                toolbar_actions: self.parts().toolbar_actions.schema_for(user).await?,
            })
        })
    }

    fn page_header_for<'a>(&'a self, user: &'a R::User, page: RecordLessPage) -> BoxFuture<'a, PageHeader> {
        Box::pin(async move {
            let parts = self.parts();
            let actions = match page {
                RecordLessPage::Index => &parts.index_actions,
                RecordLessPage::Create => &parts.create_actions,
            };
            let mut states = actions.record_less_states(user).await?;
            if page == RecordLessPage::Index {
                states.extend(parts.toolbar_actions.record_less_states(user).await?);
            }
            let mut badges = actions.badges(user, &states);
            if page == RecordLessPage::Index {
                badges.extend(parts.toolbar_actions.badges(user, &states));
            }
            Ok(PageHeader {
                actions: actions.schema_for(user).await?,
                states,
                badges,
            })
        })
    }

    fn has_count_badges(&self, page: RecordLessPage) -> bool {
        let parts = self.parts();
        match page {
            RecordLessPage::Index => parts.index_actions.has_count_badges() || parts.toolbar_actions.has_count_badges(),
            RecordLessPage::Create => parts.create_actions.has_count_badges(),
        }
    }

    fn page_headers(&self) -> PageHeaders {
        let parts = self.parts();
        PageHeaders {
            index: parts.index_actions.to_schema(),
            create: parts.create_actions.to_schema(),
            edit: parts.edit_actions.to_schema(),
            view: parts.view_actions.to_schema(),
        }
    }

    fn header_widgets(&self) -> &[WidgetConfiguration<R::User>] {
        &self.parts().header_widgets
    }

    fn footer_widgets(&self) -> &[WidgetConfiguration<R::User>] {
        &self.parts().footer_widgets
    }

    fn offers_impersonation(&self) -> bool {
        let parts = self.parts();
        [&parts.record_actions, &parts.edit_actions, &parts.view_actions]
            .into_iter()
            .any(|actions| actions.offers_impersonation())
    }

    fn is_table_read_only<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, bool> {
        Box::pin(async move { Ok(table_for(self.parts().table(), Some(user)).await?.is_read_only()) })
    }

    fn relation_managers(&self) -> &[RelationManager<R::User>] {
        &[]
    }

    fn ai_access(&self) -> &Exposure {
        &self.parts().declaration.ai
    }

    fn api_access(&self) -> &Exposure {
        &self.parts().declaration.api
    }

    fn exposed_schema<'a>(&'a self, user: &'a R::User, exposure: &'a Exposure) -> BoxFuture<'a, ExposedSchema> {
        Box::pin(async move {
            let parts = self.parts();
            let actions = ExposedActions {
                records: &parts.action_lists(),
                toolbar: &parts.toolbar_actions,
            };
            let access = form_access(self, parts.form(), user).await?;
            let table = table_for(parts.table(), Some(user)).await?;
            let schema = exposed_schema(parts.form(), &access, &table, actions, user, exposure).await?;
            Ok(if parts.declaration.version_check {
                schema
            } else {
                schema.without_versions()
            })
        })
    }
}

impl<R: StoreResource> ResourceReads<R::User> for R {
    fn route_key_of<'a>(&'a self, user: &'a R::User, key: &'a str) -> BoxFuture<'a, Option<String>> {
        let _ = (user, key);
        Box::pin(async { Ok(None) })
    }

    fn record_attributes(&self, record: &ErasedRecord<'_>, names: &[&str]) -> laravel::Result<Map<String, Value>> {
        attributes_of(record.downcast_ref::<R::Model>()?, names, Map::new())
    }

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
        user: Option<&'a R::User>,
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

    fn filter_search_results<'a>(
        &'a self,
        filter: &'a str,
        search: &'a str,
        values: Vec<String>,
    ) -> BoxFuture<'a, Option<Vec<schema::SelectOption>>> {
        Box::pin(self.parts().table().filter_search_results(filter, search, values))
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
        user: Option<&'a R::User>,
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
            trace.authorize(view_any::<R>(user)).await?.authorize()?;
            let parts = self.parts();
            let query = crate::macro_support::validate_filters(parts.table(), query).await?;
            let store = laravel::resolve::<R::Store>().await?;
            trace.query(parts.list(user, &store, query, narrowing.limit())).await
        })
    }

    /// The store answers one query at a time: with its total, or else with every key, counted.
    fn tab_counts<'a>(&'a self, user: Option<&'a R::User>, tabs: Vec<String>) -> BoxFuture<'a, BTreeMap<String, u64>> {
        Box::pin(async move {
            let user = member(user)?;
            let trace = Trace::new(self.slug(), "index");
            trace.authorize(view_any::<R>(user)).await?.authorize()?;
            let parts = self.parts();
            let table = table_for(parts.table(), Some(user)).await?;
            let store = laravel::resolve::<R::Store>().await?;
            let mut counts = BTreeMap::new();
            for tab in tabs {
                let query = TableQuery {
                    tab: Some(tab.clone()),
                    ..TableQuery::default()
                };
                let mut asked = SourceQuery::new(&table, <R::Model as Row>::KEY, &query);
                (asked.page, asked.per_page) = (1, 1);
                let count = match store.records(&asked, user).await?.total {
                    Some(total) => total,
                    None => {
                        let mut count = 0;
                        parts
                            .each_key(user, &store, &query, |_| {
                                count += 1;
                                true
                            })
                            .await?;
                        count
                    }
                };
                counts.insert(tab, count);
            }
            Ok(counts)
        })
    }

    /// A store's table summarizes no column, which its boot checks refuse.
    fn summaries<'a>(
        &'a self,
        user: Option<&'a R::User>,
        query: TableQuery,
        withheld: Vec<&'static str>,
    ) -> BoxFuture<'a, Option<ColumnSummaries>> {
        let _ = (user, query, withheld);
        Box::pin(async { Ok(None) })
    }

    /// A store's records live outside the database's queries, so none aggregates them.
    fn aggregate<'a>(
        &'a self,
        user: &'a R::User,
        query: TableQuery,
        aggregation: Aggregation,
        withheld: Vec<&'static str>,
    ) -> BoxFuture<'a, Aggregated> {
        let _ = (user, query, aggregation, withheld);
        Box::pin(async {
            Err(InvalidInput::new()
                .with("aggregate", "These records can't be aggregated.")
                .into())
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
            trace.authorize(view_any::<R>(user)).await?.authorize()?;
            let parts = self.parts();
            let table = table_for(parts.table(), Some(user)).await?;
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

    // A store's record has no relation to load.
    fn viewed_records<'a>(
        &'a self,
        user: &'a R::User,
        keys: &'a [String],
        related: &'a [(&'a str, &'a dyn Resource<R::User>)],
    ) -> BoxFuture<'a, Option<ViewedRecords>> {
        let _ = related;
        Box::pin(async move {
            let records = ResourceAuthorization::viewable(self, user, keys).await?;
            Ok(Some(ViewedRecords {
                records: records.into_iter().collect(),
                is_complete: true,
            }))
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
            let trace = Trace::new(self.slug(), "view");
            let store = laravel::resolve::<R::Store>().await?;
            let record = trace.query(find::<R>(&store, user, key)).await?;
            let read = ReadRecord::new(ErasedRecord::owned(self.slug(), record));
            let record = read.record().downcast_ref::<R::Model>()?;
            read.reading(Some(user), async {
                trace
                    .authorize(R::check(user, record, RecordAbility::View))
                    .await?
                    .authorize()?;
                parts.form_record(user, &store, &read, Operation::View, true).await
            })
            .await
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
            let erased = ErasedRecord::new(self.slug(), &record);
            let access = infolist.access_to(Some(user), &erased).await?;
            infolist.lazy_entry_states(section, &erased, &attributes, &access).await
        })
    }

    fn expansion<'a>(&'a self, user: Option<&'a R::User>, key: &'a str) -> BoxFuture<'a, Option<schema::EntryStates>> {
        Box::pin(async move {
            let user = member(user)?;
            // The expansion belongs to the list, so it shows what the list may.
            let trace = Trace::new(self.slug(), "index");
            trace.authorize(view_any::<R>(user)).await?.authorize()?;
            let table = table_for(self.parts().table(), Some(user)).await?;
            let store = laravel::resolve::<R::Store>().await?;
            let record = trace.query(find::<R>(&store, user, key)).await?;
            let Value::Object(attributes) = to_json(&record)? else {
                return Ok(None);
            };
            table
                .expansion_states(Some(user), &ErasedRecord::new(self.slug(), &record), &attributes)
                .await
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
            let read = ReadRecord::new(ErasedRecord::owned(self.slug(), record));
            let record = read.record().downcast_ref::<R::Model>()?;
            read.reading(Some(user), async {
                trace
                    .authorize(R::check(user, record, RecordAbility::Update))
                    .await?
                    .authorize()?;
                let can_view = parts.declaration.pages.view
                    && trace
                        .authorize(R::check(user, record, RecordAbility::View))
                        .await?
                        .allowed();
                parts.form_record(user, &store, &read, Operation::Edit, can_view).await
            })
            .await
        })
    }
}

impl<R: StoreResource> ResourceWrites<R::User> for R {
    fn store<'a>(
        &'a self,
        user: &'a R::User,
        write: Write,
        related: &'a [(&'a str, &'a dyn Resource<R::User>)],
    ) -> BoxFuture<'a, SavedRecord> {
        Box::pin(async move {
            let parts = self.parts();
            if !parts.declaration.pages.create {
                return Err(laravel::abort(404));
            }
            let trace = Trace::new(self.slug(), "store");
            trace.authorize(create::<R>(user)).await?.authorize()?;
            let hooks = R::hooks();
            let (mut data, files) = trace
                .validate(parts.validate(user, Operation::Create, None, write, related))
                .await?;
            let created = async {
                if let Some(mutate) = hooks.mutate_before_create {
                    mutate(&mut data, user).await?;
                }
                if let Some(hook) = hooks.before_create {
                    hook(user).await?;
                }
                let store = laravel::resolve::<R::Store>().await?;
                trace.write(store.create(data, user)).await
            }
            .await;
            let record = match created {
                Ok(record) => record,
                Err(error) => {
                    files.discard().await;
                    return Err(error);
                }
            };
            // The store holds the record and its files, whatever fails after.
            files.settle(&Ok(())).await;
            if let Some(hook) = hooks.after_create {
                hook(&record, user).await?;
            }
            let (panel, actor, origin) = written_by(user)?;
            dispatch_write(RecordCreated {
                panel,
                resource: self.slug().to_owned(),
                key: key_value(&record)?,
                actor,
                origin,
                changes: changes(None, Some(&record))?,
            })
            .await?;
            parts.saved(user, Operation::Create, &record).await
        })
    }

    fn update<'a>(
        &'a self,
        user: &'a R::User,
        key: &'a str,
        write: Write,
        related: &'a [(&'a str, &'a dyn Resource<R::User>)],
    ) -> BoxFuture<'a, Update> {
        Box::pin(async move {
            let parts = self.parts();
            if !parts.declaration.pages.edit {
                return Err(laravel::abort(404));
            }
            let mut write = write;
            // Without the version check, a field of the form may be named `version`.
            let sent = if parts.declaration.version_check {
                write.values.remove("version");
                write.version.take().filter(|_| write.check.is_none())
            } else {
                None
            };
            let trace = Trace::new(self.slug(), "update");
            let store = laravel::resolve::<R::Store>().await?;
            let record = trace.query(find::<R>(&store, user, key)).await?;
            trace
                .authorize(R::check(user, &record, RecordAbility::Update))
                .await?
                .authorize()?;
            if let Some(reason) = lock_reason::<R>(&record, user).await? {
                return Err(laravel::abort_with(409, reason));
            }
            let schema = parts.schema();
            let current = parts.version(&store, &record, &schema)?;
            let conflict = |record: &R::Model, version: Option<Value>| -> laravel::Result<Update> {
                let theirs = record_object::<R::Model>(parts.edit_record(record, &schema)?)?;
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
            let hooks = R::hooks();
            let (mut data, files) = trace
                .validate(parts.validate(user, Operation::Edit, Some(&record), write, related))
                .await?;
            // A store without versions of its own was checked above.
            let version = sent
                .as_ref()
                .filter(|_| store.version(&record).is_some())
                .map(crate::action::version_text);
            let written = async {
                if let Some(mutate) = hooks.mutate_before_save {
                    mutate(&mut data, &record, user).await?;
                }
                if let Some(hook) = hooks.before_save {
                    hook(&record, user).await?;
                }
                trace.write(store.update(key, version.as_deref(), data, user)).await
            }
            .await;
            let saved = match written {
                // The store holds the record and its files, whatever fails after.
                Ok(Stored::Saved(saved)) => {
                    files.settle(&Ok(())).await;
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
            if let Some(hook) = hooks.after_save {
                hook(&saved, user).await?;
            }
            let changes = changes(Some(&record), Some(&saved))?;
            if !changes.is_empty() {
                let (panel, actor, origin) = written_by(user)?;
                dispatch_write(RecordUpdated {
                    panel,
                    resource: self.slug().to_owned(),
                    key: key_value(&saved)?,
                    actor,
                    origin,
                    changes,
                })
                .await?;
            }
            Ok(Update::Saved(parts.saved(user, Operation::Edit, &saved).await?))
        })
    }

    fn delete_model<'a>(&'a self, user: &'a R::User, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let record = record.downcast_ref::<R::Model>()?;
            let store = laravel::resolve::<R::Store>().await?;
            store.delete(&record_key(record)?, user).await
        })
    }
}

impl<R: StoreResource> ResourceAuthorization<R::User> for R {
    fn abilities(&self) -> Vec<PolicyAbility> {
        R::policy_abilities()
    }

    fn policy_type(&self) -> Option<TypeId> {
        Some(R::policy_type())
    }

    /// A store reads its records for a user, so a guest lists none of them.
    fn can_view_any<'a>(&'a self, user: Option<&'a R::User>) -> BoxFuture<'a, bool> {
        Box::pin(async move {
            match user {
                Some(user) => Ok(view_any::<R>(user).await?.allowed()),
                None => Ok(false),
            }
        })
    }

    fn can_create<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, bool> {
        Box::pin(async move { Ok(self.parts().declaration.pages.create && create::<R>(user).await?.allowed()) })
    }

    fn has_create_page(&self) -> bool {
        !R::SIMPLE && self.parts().declaration.pages.create
    }

    fn has_view_page(&self) -> bool {
        self.parts().declaration.pages.view
    }

    fn viewable<'a>(
        &'a self,
        user: &'a R::User,
        keys: &'a [String],
    ) -> BoxFuture<'a, Vec<(String, ErasedRecord<'static>)>> {
        Box::pin(async move {
            let mut viewable = Vec::new();
            for key in keys {
                match ResourceAuthorization::owner(self, user, ResourcePage::View(key.as_str())).await {
                    Ok(record) => viewable.push((key.clone(), record)),
                    Err(error) if [403, 404].contains(&error.status().as_u16()) => {}
                    Err(error) => return Err(error),
                }
            }
            Ok(viewable)
        })
    }

    fn owner<'a>(&'a self, user: &'a R::User, page: ResourcePage<'a, str>) -> BoxFuture<'a, ErasedRecord<'static>> {
        Box::pin(async move {
            let (key, ability) = match page {
                ResourcePage::Edit(key) => (key, RecordAbility::Update),
                ResourcePage::View(key) => (key, RecordAbility::View),
                ResourcePage::Index | ResourcePage::Create => return Err(laravel::abort(404)),
            };
            let store = laravel::resolve::<R::Store>().await?;
            let record = find::<R>(&store, user, key).await?;
            R::check(user, &record, ability).await?.authorize()?;
            Ok(ErasedRecord::owned(&self.parts().labels.slug, record))
        })
    }

    fn record<'a>(&'a self, user: &'a R::User, key: &'a str) -> BoxFuture<'a, ErasedRecord<'static>> {
        Box::pin(async move {
            let store = laravel::resolve::<R::Store>().await?;
            Ok(ErasedRecord::owned(
                &self.parts().labels.slug,
                find::<R>(&store, user, key).await?,
            ))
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
        record: &'a ErasedRecord<'a>,
        ability: RecordAbility,
    ) -> BoxFuture<'a, Access> {
        Box::pin(async move {
            let record = record.downcast_ref::<R::Model>()?;
            R::check(user, record, ability).await
        })
    }
}

impl<R: StoreResource> ResourceActions<R::User> for R {
    /// A store has no transaction: the write runs as it is.
    fn transaction<'a>(&'a self, write: BoxFuture<'a, ()>) -> BoxFuture<'a, ()> {
        write
    }

    fn has_transactions(&self) -> bool {
        false
    }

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
            action.undo_offer(user, &ErasedRecord::new(self.slug(), &record)).await
        })
    }

    fn run_action<'a>(
        &'a self,
        user: &'a R::User,
        key: &'a str,
        action: &'a str,
        input: Map<String, Value>,
        version: Option<&'a str>,
        _: &'a [(&'a str, &'a dyn Resource<R::User>)],
    ) -> BoxFuture<'a, ActionResult> {
        Box::pin(action_changes::collecting(async move {
            let parts = self.parts();
            let name = action;
            let action = parts.record_action(name)?;
            let trace = Trace::new(self.slug(), action.name());
            let store = laravel::resolve::<R::Store>().await?;
            let record = trace.query(find::<R>(&store, user, key)).await?;
            let mut ran = ErasedRecord::owned(self.slug(), record.clone());
            trace.authorize(action.authorize(user, &ran)).await?;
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
            let uploads = UploadTarget::ResourceAction(self.slug().to_owned(), name.to_owned());
            let mut input = input;
            // The selected records' keys reach the action only for the records that the store finds.
            if let Some(field) = action.selected_records_field() {
                let wanted = sent_keys(input.remove(field), parts.table().selection_limit())?;
                let mut keys = Vec::with_capacity(wanted.len());
                for wanted in wanted.iter().filter_map(decode_key::<String>) {
                    if let Some(selected) = store.find(&wanted, user).await? {
                        keys.push(key_value(&selected)?);
                    }
                }
                input.insert(field.to_owned(), Value::Array(keys));
            }
            if let Some(using) = action.replaced_delete() {
                crate::macro_support::stop_precognition()?;
                delete_record::<R>(user, record, Some(using)).await?;
                return DeleteAction::deleted::<R::User>(R::page_url(ResourcePage::Index)?, false).await;
            }
            let (result, files) = trace.write(action.run(user, &mut ran, input, Some(&uploads))).await?;
            // The action ran, whatever fails after.
            files.settle(&Ok(())).await;
            // A download action's first request checked the run, which its link makes.
            if result.is_pending_download() {
                return Ok(result);
            }
            let (panel, actor, origin) = written_by(user)?;
            let ran = ran.downcast_ref::<R::Model>()?;
            dispatch_write(ActionRan {
                panel,
                resource: self.slug().to_owned(),
                key: key_value(ran)?,
                actor,
                origin,
                action: action.name().into(),
                changes: changes(Some(&record), Some(ran))?,
                action_changes: action_changes::reported(),
            })
            .await?;
            Ok(result)
        }))
    }

    fn action_modal<'a>(
        &'a self,
        user: &'a R::User,
        key: &'a str,
        action: &'a str,
        input: Option<Map<String, Value>>,
    ) -> BoxFuture<'a, schema::ActionModal> {
        Box::pin(async move {
            let actions = self.parts().actions_of(action.split('.').next().unwrap_or_default())?;
            let store = laravel::resolve::<R::Store>().await?;
            let record = find::<R>(&store, user, key).await?;
            let erased = ErasedRecord::new(self.slug(), &record);
            actions.modal(user, &erased, &to_json(&record)?, action, input).await
        })
    }

    fn action_page<'a>(&self, on: RunsOn<'a>, action: &str) -> Option<ResourcePage<'a, str>> {
        let parts = self.parts();
        action_page(parts.action_lists(), &parts.toolbar_actions, on, action)
    }

    fn action_form<'a>(&'a self, user: &'a R::User, on: RunsOn<'a>, action: &'a str) -> BoxFuture<'a, &'a FormSpec> {
        Box::pin(async move {
            match on {
                RunsOn::Record(key) => {
                    let actions = self.parts().actions_of(action.split('.').next().unwrap_or_default())?;
                    let store = laravel::resolve::<R::Store>().await?;
                    let record = find::<R>(&store, user, key).await?;
                    actions
                        .form(user, &ErasedRecord::new(self.slug(), &record), action)
                        .await
                }
                RunsOn::NoRecord => self.parts().record_less_action(action)?.form_for(user).await,
                RunsOn::Selection => {
                    let form = self.parts().toolbar_actions.find(action)?.form()?;
                    view_any::<R>(user).await?.authorize()?;
                    Ok(form)
                }
            }
        })
    }

    fn modal_forms(&self) -> Vec<(&str, &FormSpec)> {
        let parts = self.parts();
        let mut forms = parts.toolbar_actions.modal_forms();
        for actions in parts.action_lists() {
            forms.extend(actions.modal_forms());
        }
        forms
    }

    fn record_page_saved<'a>(
        &'a self,
        user: &'a R::User,
        before: &'a ErasedRecord<'a>,
        after: &'a ErasedRecord<'a>,
        page: Vec<FieldChange>,
    ) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let (before, after) = (before.downcast_ref::<R::Model>()?, after.downcast_ref::<R::Model>()?);
            let mut changes = changes(Some(before), Some(after))?;
            let columns = match to_json(after)? {
                Value::Object(fields) => fields,
                _ => Map::new(),
            };
            changes.extend(page.into_iter().filter(|change| !columns.contains_key(&change.field)));
            if changes.is_empty() {
                return Ok(());
            }
            let (panel, actor, origin) = written_by(user)?;
            dispatch_write(RecordUpdated {
                panel,
                resource: self.slug().to_owned(),
                key: key_value(after)?,
                actor,
                origin,
                changes,
            })
            .await
        })
    }

    fn ran_without_changes<'a>(
        &'a self,
        user: &'a R::User,
        action: &'a str,
        record: Option<&'a ErasedRecord<'a>>,
        is_bulk: bool,
    ) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            match record {
                Some(record) => {
                    let key = key_value(record.downcast_ref::<R::Model>()?)?;
                    ran_on_record(user, self.slug(), action, key, is_bulk).await
                }
                None => ran_on_resource(user, self.slug(), action).await,
            }
        })
    }

    fn run_record_less_action<'a>(
        &'a self,
        user: &'a R::User,
        action: &'a str,
        input: Map<String, Value>,
    ) -> BoxFuture<'a, ActionResult> {
        Box::pin(async move {
            let action = self.parts().record_less_action(action)?;
            let trace = Trace::new(self.slug(), action.name());
            trace.authorize(action.authorize(user)).await?;
            action.throttle(user, self.slug()).await?;
            let uploads = UploadTarget::ResourceAction(self.slug().to_owned(), action.name().to_owned());
            let result = trace.write(action.run(user, input, Some(&uploads))).await?;
            if !result.is_pending_queue() {
                ran_on_resource(user, self.slug(), action.name()).await?;
            }
            Ok(result)
        })
    }

    fn check_bulk_action<'a>(
        &'a self,
        user: &'a R::User,
        action: &'a str,
        keys: &'a [String],
    ) -> BoxFuture<'a, BulkCheck> {
        Box::pin(async move {
            let bulk_action = self.parts().toolbar_actions.find(action)?;
            let slug = self.slug();
            let store = laravel::resolve::<R::Store>().await?;
            let mut accesses = HashMap::new();
            for key in keys {
                if let Some(record) = store.find(key, user).await? {
                    let access = bulk_action
                        .record_access(user, &ErasedRecord::new(slug, &record))
                        .await?;
                    accesses.insert(key.clone(), access);
                }
            }
            Ok(BulkCheck::new(keys, accesses))
        })
    }

    fn queue_run<'a>(&'a self, user: &'a R::User, run: QueuedRun) -> BoxFuture<'a, laravel::queue::BatchId> {
        Box::pin(crate::action::queued::queue(user, run, &self.parts().toolbar_actions))
    }

    fn run_bulk_action<'a>(
        &'a self,
        user: &'a R::User,
        action: &'a str,
        keys: &'a [String],
        versions: BTreeMap<String, String>,
        input: Map<String, Value>,
    ) -> BoxFuture<'a, BulkOutcome> {
        Box::pin(async move {
            let parts = self.parts();
            let bulk_action = parts.toolbar_actions.find(action)?;
            let slug = self.slug();
            let trace = Trace::new(slug, bulk_action.name());
            bulk_action.throttle(user, slug).await?;
            let run = bulk_action.prepare(user, input).await?.versions(versions);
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
                let Some(record) = trace.query(store.find(key, user)).await? else {
                    continue;
                };
                let title = parts.title_of(&record)?;
                if let Some(rejected) = trace
                    .authorize(run.rejection(&ErasedRecord::new(slug, &record)))
                    .await?
                {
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
                let ran = action_changes::collecting(async {
                    let mut ran = ErasedRecord::owned(slug, record.clone());
                    trace.write(run.run(&mut ran)).await?;
                    bulk_action_ran::<R>(slug, user, run.name(), &record, ran.downcast_ref()?).await?;
                    Ok(true)
                })
                .await;
                outcome.record(key, title, ran);
            }
            if allowed.is_empty() {
                return Ok(outcome);
            }
            let ran_on: Vec<String> = allowed.iter().map(record_key).collect::<laravel::Result<_>>()?;
            let mut ran: Vec<_> = allowed
                .iter()
                .map(|record| ErasedRecord::owned(slug, record.clone()))
                .collect();
            match trace.write(run.run_all(&mut ran)).await {
                Ok(result) => {
                    for (before, record) in allowed.iter().zip(&ran) {
                        bulk_action_ran::<R>(slug, user, run.name(), before, record.downcast_ref()?).await?;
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
    fn activity_subject<'a>(
        &'a self,
        user: &'a R::User,
        record: &'a ErasedRecord<'a>,
    ) -> BoxFuture<'a, Option<String>> {
        Box::pin(async move {
            let record = record.downcast_ref::<R::Model>()?;
            if !R::check(user, record, RecordAbility::View).await?.allowed() {
                return Ok(None);
            }
            Ok(Some(key_text(&key_value(record)?)))
        })
    }

    /// What `user` may reach of the records whose keys are `keys`: a record that the store doesn't
    /// find for them may be outside their reach as well as gone, so it is hidden.
    fn activity_reach<'a>(&'a self, user: &'a R::User, keys: &'a [String]) -> BoxFuture<'a, Vec<ActivityReach>> {
        Box::pin(async move {
            let store = laravel::resolve::<R::Store>().await?;
            let has_view_page = self.parts().declaration.pages.view;
            let tells_gone = <R::Store as RecordStore<R::User>>::CAPABILITIES.contains(&Capability::Exists);
            let mut reach = Vec::with_capacity(keys.len());
            for key in keys {
                reach.push(match store.find(key, user).await? {
                    Some(record) if R::check(user, &record, RecordAbility::View).await?.allowed() => {
                        let erased = ErasedRecord::new(self.slug(), &record);
                        ActivityReach::Viewable {
                            route_key: has_view_page.then(|| record_key(&record)).transpose()?,
                            pages: opened_pages(self, user, &erased).await?,
                        }
                    }
                    None if tells_gone && !store.exists(key).await? => ActivityReach::Gone,
                    _ => ActivityReach::Hidden,
                });
            }
            Ok(reach)
        })
    }
}

fn member<U>(user: Option<&U>) -> laravel::Result<&U> {
    user.ok_or_else(|| laravel::abort(403))
}

async fn view_any<R: StoreResource>(user: &R::User) -> laravel::Result<Access> {
    decided_once(TypeId::of::<R>(), "view_any", Some(user), R::check_view_any(user)).await
}

async fn create<R: StoreResource>(user: &R::User) -> laravel::Result<Access> {
    decided_once(TypeId::of::<R>(), "create", Some(user), R::check_create(user)).await
}

async fn find<R: StoreResource>(store: &R::Store, user: &R::User, key: &str) -> laravel::Result<R::Model> {
    // No page or action needs it, but a program may still ask for a record of the list.
    if !<R::Store as RecordStore<R::User>>::CAPABILITIES.contains(&Capability::Find) {
        return Err(laravel::abort(404));
    }
    store.find(key, user).await?.ok_or_else(|| laravel::abort(404))
}

async fn lock_reason<R: StoreResource>(record: &R::Model, user: &R::User) -> laravel::Result<Option<String>> {
    match R::hooks().form_locked {
        Some(locked) => locked(record, user).await,
        None => Ok(None),
    }
}

fn to_json<M: Row>(record: &M) -> laravel::Result<Value> {
    Ok(to_wire(serde_json::to_value(record)?))
}

fn key_value<M: Row>(record: &M) -> laravel::Result<Value> {
    attribute_of(record, M::KEY)
}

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
                label: None,
                old: old.cloned().unwrap_or(Value::Null),
                new: new.cloned().unwrap_or(Value::Null),
            })
        })
        .collect())
}

fn client_query(table: &TableSpec, query: TableQuery) -> TableQuery {
    if table.is_client_side() {
        TableQuery {
            search: None,
            search_columns: BTreeMap::default(),
            ..query
        }
    } else {
        query
    }
}

async fn bulk_action_ran<R: StoreResource>(
    slug: &str,
    user: &R::User,
    action: &str,
    before: &R::Model,
    record: &R::Model,
) -> laravel::Result<()> {
    let (panel, actor, origin) = written_by(user)?;
    dispatch_write(BulkActionRan {
        panel,
        resource: slug.to_owned(),
        key: key_value(record)?,
        actor,
        origin,
        action: action.to_owned(),
        changes: changes(Some(before), Some(record))?,
        action_changes: action_changes::reported(),
    })
    .await
}

/// Deletes `record` of the store-backed resource `R` for `user`, through the replaced write when an action
/// replaces the delete, or else the store, and dispatches `RecordDeleted` with the values that the
/// fields had, as `R`'s [`ModelResource::delete`] does.
pub async fn delete_record<R: StoreResource>(
    user: &R::User,
    record: R::Model,
    using: Option<&crate::ReplacedDelete<R::User>>,
) -> laravel::Result<()> {
    let slug = registration_slug(&R::labels().slug);
    let trace = Trace::new(&slug, "delete");
    let hooks = R::hooks();
    if let Some(hook) = hooks.before_delete {
        hook(&record, user).await?;
    }
    let deleted = hooks.after_delete.map(|hook| (hook, record.clone()));
    let key = key_value(&record)?;
    let changes = changes(Some(&record), None)?;
    match using {
        Some(using) => {
            trace
                .write(using.call(ErasedRecord::owned(&slug, record), user))
                .await?
        }
        None => {
            let store = laravel::resolve::<R::Store>().await?;
            trace.write(store.delete(&record_key(&record)?, user)).await?;
        }
    }
    if let Some((hook, record)) = deleted {
        hook(&record, user).await?;
    }
    let (panel, actor, origin) = written_by(user)?;
    dispatch_write(RecordDeleted {
        panel,
        resource: slug,
        key,
        actor,
        origin,
        changes,
    })
    .await
}

/// The URL of `page` of the store-backed resource `R`, whose records' keys are text, in the panel `P`.
pub fn url<R: StoreResource, P: crate::PanelId>(page: ResourcePage<'_, str>) -> laravel::Result<String> {
    url_at::<R, P>(page, &R::labels().slug)
}

/// The URL of `page` of the registration of the store-backed resource `R` at `slug`, in the panel `P`.
pub fn url_at<R: StoreResource, P: crate::PanelId>(page: ResourcePage<'_, str>, slug: &str) -> laravel::Result<String> {
    if R::SIMPLE {
        page.simple_url::<R::User, P>(slug)
    } else {
        page.url::<R::User, P>(slug)
    }
}

/// The URL of `page` of the store-backed resource `R` in the request's panel, or else in the panel
/// [`Admin`](crate::Admin), which a run's redirect follows.
pub fn page_url<R: StoreResource>(page: ResourcePage<'_, R::Model>) -> laravel::Result<String> {
    let mut key = String::new();
    let page = page.by_route_key(&mut key, record_key)?;
    crate::resource_url::current_url::<R::User, str>(page, &registration_slug(&R::labels().slug), R::SIMPLE)
}

/// The names that a store-backed resource derives from its record's type, `M`, by its declared
/// [`Row::NAME`], as a model's resource derives them from its model's name: `MediaFile`'s records
/// are listed at `media-files`.
pub fn row_labels<M: Row>() -> Labels {
    Labels::new(M::NAME)
}
