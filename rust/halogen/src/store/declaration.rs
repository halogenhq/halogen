// The store is resolved from the container on each call, so a store that holds a client or a disk registers once, as a
// `#[singleton]`.

use std::sync::Arc;

use laravel::validation::Rules;

use super::hooks::{StoreAdditions, WrittenHooks};
use super::typed::StoreTyped;
use super::{Capability, RecordStore, StoreUse, store_problems};
use crate::action::{
    ActionGroup, ActionName, Actions, BulkActions, DeleteAction, DeleteBulkAction, EditAction, ViewAction,
};
use crate::cluster::ClusterInfo;
use crate::entries::InfolistSpec;
use crate::events::RecordDeleted;
use crate::form::FormSpec;
use crate::i18n::Label;
use crate::macro_support::{dispatch_write, written_by};
use crate::navigation::NavigationParent;
#[cfg(feature = "dev-mcp")]
use crate::resource::BoxFuture;
#[cfg(feature = "dev-mcp")]
use crate::resource::ResourceDevelopment;
use crate::resource::engine::facts::RecordFacts;
use crate::resource::engine::writes::{WriteFacts, field_changes};
use crate::resource::{
    DeclaredResource, ErasedRecord, Exposure, Labels, NavigationFacts, Policy, RecordPages, ResourceAdditions,
    ResourceFacts, ResourceParts, edit_attributes, registration_slug,
};
use crate::resource::{
    Resource, ResourceActions, ResourceActivityLog, ResourceAuthorization, ResourceCapabilities, ResourceIdentity,
    ResourceNavigation, ResourceReads, ResourceSchema, ResourceTenancy, ResourceWrites, Sealed,
};
use crate::schema::{BuiltinActionName, Icon, Width};
use crate::table::{Row, TableSpec};
use crate::tenancy::TenantOwnership;
use crate::trace::Trace;
use crate::widgets::Widgets;
use crate::{ModelResource, PanelUser, ResourcePage, SubNavigationPage};

/// A resource whose records the store [`Store`](Self::Store) holds, which
/// `#[halogen::resource(store = MediaStore, policy = MediaPolicy)]` implements beside
/// [`ModelResource`], whose `Model` is the store's record and whose checks are the policy's. The
/// panel serves it as any other [`Resource`].
pub trait StoreResource: ModelResource<User: PanelUser, Model: Row + Clone> + Sized {
    /// The store that holds the records.
    type Store: RecordStore<Self::User, Row = Self::Model>;

    /// The resource's names: its slug, under its cluster's when it joins one, and its labels.
    fn labels() -> Labels;

    /// The resource as its `new` built it, which the panel reads.
    fn parts(&self) -> &StoreParts<Self>;

    /// Whether the list's modals create and edit the records, as `simple` declares, in place of a
    /// create and an edit page.
    const SIMPLE: bool = false;

    /// The hooks that the resource's `impl StoreHooks` writes. None by default.
    fn hooks() -> WrittenHooks<Self> {
        WrittenHooks::default()
    }

    /// The resource's policy, which its pages and its programs ask.
    fn policy() -> Policy<Self::User>;

    /// The resource's form, whose fields a delete's event carries.
    fn form() -> FormSpec;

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
/// `impl`, which [`StoreParts::with`] checks. An action list left `None` takes the default that the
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

/// A store-backed resource as its `new` built it: a declared resource over its store, whose parts hold its
/// declaration with its action lists, its names, and what keeps it from booting.
pub struct StoreParts<R: StoreResource> {
    resource: DeclaredResource<'static, R::User>,
}

impl<R: StoreResource> std::fmt::Debug for StoreParts<R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("StoreParts")
            .field("problems", &self.resource.problems)
            .finish_non_exhaustive()
    }
}

// The write facts of a store's records, which keep no column of a model: by whether a save checks the version, whether
// the resource's `form_locked` may lock a form, and whether its `mutate_before_fill` may change what one shows.
static STORE_WRITES: [WriteFacts; 8] = [
    store_writes(false, false, false),
    store_writes(false, false, true),
    store_writes(false, true, false),
    store_writes(false, true, true),
    store_writes(true, false, false),
    store_writes(true, false, true),
    store_writes(true, true, false),
    store_writes(true, true, true),
];

const fn store_writes(version_check: bool, has_form_locked: bool, has_fill: bool) -> WriteFacts {
    WriteFacts {
        database_transactions: None,
        has_tree: false,
        has_form_locked,
        has_fill,
        creates_itself: false,
        version_check,
        version_column: None,
        changed: Vec::new(),
        links: Vec::new(),
        children: Vec::new(),
        trash: None,
        representation: None,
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
            if pages.edit || can(Capability::Delete) {
                Actions::new().group(group)
            } else {
                Actions::new()
            }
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
        let labels = match &registration {
            Some(registration) => registration.labels.clone(),
            None => R::labels(),
        };
        let hooks = R::hooks();
        let navigation = NavigationFacts {
            icon: registration
                .as_ref()
                .and_then(|registration| registration.navigation_icon)
                .or(declaration.navigation_icon),
            group: registration
                .as_ref()
                .and_then(|registration| registration.navigation_group.clone())
                .or_else(|| declaration.navigation_group.map(|group| group())),
            sort: registration
                .as_ref()
                .and_then(|registration| registration.navigation_sort)
                .or(declaration.navigation_sort),
            parent_item: declaration.navigation_parent_item,
            active_icon: declaration.navigation_active_icon,
            should_register: declaration.navigation,
            badge: hooks.navigation_badge.is_some(),
        };
        let facts = ResourceFacts {
            title_attribute: declaration.record_title_attribute,
            max_content_width: declaration.max_content_width,
            form_actions_are_sticky: declaration.form_actions_are_sticky,
            // A store gives its records by page, and finds no record's neighbours.
            without_record_navigation: true,
            autosave: declaration.autosave,
            required: Vec::new(),
            relationships: declaration
                .form
                .fields()
                .filter_map(|field| Some((field.name(), field.relationship()?.model()?)))
                .collect(),
            entry_relations: Vec::new(),
            relation_filters: Vec::new(),
            navigation,
            cluster: registration
                .as_ref()
                .and_then(|registration| registration.cluster)
                .or(declaration.cluster),
            is_simple: R::SIMPLE,
            creates: pages.create,
            has_create_page: !R::SIMPLE && pages.create,
            default_registration_slug: registration
                .as_ref()
                .map(|registration| registration.default_slug.clone()),
            tenant_ownership: TenantOwnership::Store,
            requires_tenant_subscription: declaration.requires_tenant_subscription,
            has_record_headings: hooks.record_heading.is_some(),
            parent_model: None,
            has_global_search: false,
            has_activity_log: declaration.activity_log,
            has_discussions: false,
            is_restorable: false,
            has_development: true,
            decode: |_, value| Some(value),
            record_pages: RecordPages {
                view: pages.view,
                edit: pages.edit,
                delete: can(Capability::Delete),
            },
            has_pages: true,
        };
        let writes = &STORE_WRITES[usize::from(declaration.version_check) * 4
            + usize::from(hooks.form_locked.is_some()) * 2
            + usize::from(hooks.mutate_before_fill.is_some())];
        let StoreDeclaration {
            name,
            form,
            table,
            infolist,
            rules,
            ai,
            api,
            version_check,
            ..
        } = declaration;
        let mut parts = ResourceParts {
            form,
            infolist,
            table,
            lenses: Vec::new(),
            export: None,
            import: None,
            labels,
            problems: Vec::new(),
            revisions: Default::default(),
            record_actions: record_actions.into(),
            toolbar_actions: toolbar_actions.into(),
            index_actions: index_header_actions.unwrap_or_default().into(),
            create_actions: create_header_actions.unwrap_or_default().into(),
            edit_actions: edit_actions.into(),
            view_actions: view_actions.into(),
            hidden_actions: Default::default(),
            relation_managers: Vec::new(),
            header_widgets: header_widgets.map_or_else(Vec::new, Widgets::into_vec),
            footer_widgets: footer_widgets.map_or_else(Vec::new, Widgets::into_vec),
            sub_navigation: record_sub_navigation.map_or_else(Vec::new, crate::SubNavigation::into_vec),
            ai,
            api,
            program: Exposure::whole(),
            edit_attributes: None,
            record: RecordFacts::row::<R::Model>(),
            model: None,
            writes,
            policy: Some(R::policy()),
            facts,
        };
        parts.edit_attributes = Some(shown_names(&parts));
        parts.problems = problems::<R>(name, pages, version_check, &parts);
        let typed = StoreTyped::<R>::new(&parts, pages, rules);
        Self {
            resource: DeclaredResource::new(parts, typed),
        }
    }

    /// The declared resource that the panel reads.
    pub fn resource(&self) -> &DeclaredResource<'static, R::User> {
        &self.resource
    }
}

// The attributes that the edit and View pages show of a record: its key, its title and the form's fields.
fn shown_names<U: PanelUser>(parts: &ResourceParts<U>) -> Vec<&'static str> {
    let declared: Vec<&'static str> = [Some(parts.record.key), parts.facts.title_attribute]
        .into_iter()
        .flatten()
        .chain(parts.form.fields().map(|field| field.name()))
        .collect();
    let shown = edit_attributes(&parts.declared_schema());
    shown
        .iter()
        .filter_map(|name| declared.iter().copied().find(|declared| declared == name))
        .collect()
}

// What keeps a store-backed resource from booting.
fn problems<R: StoreResource>(
    name: &str,
    pages: StorePages,
    version_check: bool,
    parts: &ResourceParts<R::User>,
) -> Vec<String> {
    let record_lists = [&parts.record_actions, &parts.edit_actions, &parts.view_actions];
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
            || parts.toolbar_actions.has_builtin(BuiltinActionName::Delete),
        actions: record_lists
            .iter()
            .any(|actions| !actions.record_action_names().is_empty())
            || !parts.toolbar_actions.to_schema().is_empty(),
    };
    problems.extend(store_problems::<R::User, R::Store>(name, uses, &parts.table));
    problems.extend(parts.table.callback_problems::<R::User>(name));
    if parts.form.fields().next().is_none() {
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
    let edit = BuiltinActionName::Edit.as_str();
    let replaced = record_lists
        .iter()
        .any(|actions| actions.find(edit).is_ok_and(|action| action.replaced_save().is_some()));
    if replaced && !R::SIMPLE {
        problems.push(format!(
            "{name}'s `EditAction::save_with` replaces nothing: its `EditAction` opens the edit page, which saves \
             through the store's `update`"
        ));
    }
    problems.extend(exposure_problems(name, parts));
    problems.extend(page_problems(name, parts));
    if let Err(error) = parts.form.check(&[]) {
        problems.push(format!("{name}: {error}"));
    }
    for field in parts.form.fields() {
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
        if version_check && field.name() == "version" {
            problems.push(format!(
                "{name} can't show a field named `version`: the edit page's record holds the record's version \
                 there. Add `without_version_check` to `#[halogen::resource]`",
            ));
        }
    }
    let table = &parts.table;
    let model_only = [
        (!table.to_schema().tabs.is_empty(), "tabs, which narrow a model's query"),
        (table.has_groups(), "groups, which order a model's query"),
        (table.board.is_some(), "a board, which groups a model's query"),
        (table.calendar.is_some(), "a calendar, which narrows a model's query"),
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

fn page_problems<U: PanelUser>(name: &str, parts: &ResourceParts<U>) -> Vec<String> {
    let mut problems = SubNavigationPage::problems(&parts.sub_navigation, name);
    for (place, actions) in [
        ("index_header_actions", &parts.index_actions),
        ("create_header_actions", &parts.create_actions),
    ] {
        for action in actions.record_action_names() {
            problems.push(format!(
                "{name}'s `{place}` shows `{action}`, which runs on a record, and the page has none: show it in \
                 `record_actions`, `edit_header_actions` or `view_header_actions`"
            ));
        }
    }
    for page in parts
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
fn exposure_problems<U: PanelUser>(name: &str, parts: &ResourceParts<U>) -> Vec<String> {
    let record_lists = [
        &parts.record_actions,
        &parts.index_actions,
        &parts.create_actions,
        &parts.edit_actions,
        &parts.view_actions,
    ];
    let mut problems = Vec::new();
    for (hook, exposure) in [("ai", &parts.ai), ("api", &parts.api)] {
        for &action in exposure.actions() {
            let runs = record_lists
                .iter()
                .any(|actions| actions.find(action).is_ok() || actions.find_record_less(action).is_ok())
                || parts.toolbar_actions.find_record_less(action).is_ok();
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
            if parts.toolbar_actions.find(action).is_err() {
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

impl<R: StoreResource> Sealed for R {}

impl<R: StoreResource> Resource<R::User> for R {
    fn identity(&self) -> &dyn ResourceIdentity<R::User> {
        self.parts().resource()
    }
}

impl<R: StoreResource> ResourceCapabilities<R::User> for R {
    fn navigation(&self) -> &dyn ResourceNavigation<R::User> {
        self.parts().resource()
    }

    fn schema(&self) -> &dyn ResourceSchema<R::User> {
        self.parts().resource()
    }

    fn reads(&self) -> &dyn ResourceReads<R::User> {
        self.parts().resource()
    }

    fn authorization(&self) -> &dyn ResourceAuthorization<R::User> {
        self.parts().resource()
    }

    fn actions(&self) -> &dyn ResourceActions<R::User> {
        self.parts().resource()
    }

    fn writes(&self) -> Option<&dyn ResourceWrites<R::User>> {
        ResourceCapabilities::writes(self.parts().resource())
    }

    fn tenancy(&self) -> Option<&dyn ResourceTenancy> {
        ResourceCapabilities::tenancy(self.parts().resource())
    }

    fn activity_log(&self) -> Option<&dyn ResourceActivityLog<R::User>> {
        ResourceCapabilities::activity_log(self.parts().resource())
    }

    #[cfg(feature = "dev-mcp")]
    fn development(&self) -> Option<&dyn ResourceDevelopment<R::User>> {
        ResourceCapabilities::development(self.parts().resource())
    }

    fn add(&self, additions: ResourceAdditions<R::User>) -> Option<Arc<dyn Resource<R::User>>> {
        Some(Arc::new(self.parts().resource().add(additions)?))
    }
}

/// Deletes `record` of the store-backed resource `R` for `user`, through the replaced write when an action
/// replaces the delete, or else the store, and dispatches `RecordDeleted` with the values that the
/// form's fields had, as `R`'s [`ModelResource::delete`] does.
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
    let facts = RecordFacts::row::<R::Model>();
    let erased = ErasedRecord::new(&slug, &record);
    let key = facts.key_of(&erased)?;
    let changes = field_changes(&facts, &R::form(), Some(&erased), None)?;
    match using {
        Some(using) => {
            trace
                .write(using.call(ErasedRecord::owned(&slug, record), user))
                .await?
        }
        None => {
            let store = laravel::resolve::<R::Store>().await?;
            trace.write(store.delete(&super::record_key(&record)?, user)).await?;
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
    let page = page.by_route_key(&mut key, super::record_key)?;
    crate::resource_url::current_url::<R::User, str>(page, &registration_slug(&R::labels().slug), R::SIMPLE)
}

/// The names that a store-backed resource derives from its record's type, `M`, by its declared
/// [`Row::NAME`], as a model's resource derives them from its model's name: `MediaFile`'s records
/// are listed at `media-files`.
pub fn row_labels<M: Row>() -> Labels {
    Labels::new(M::NAME)
}
