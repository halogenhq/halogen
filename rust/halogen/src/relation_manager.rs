//! Relation managers: tables of a record's related records under its edit and View pages, each in
//! a tab, as Filament's are.
//!
//! A relation manager is an `impl` of [`RelationManagerHooks`](crate::RelationManagerHooks) under
//! `#[halogen::relation_manager]`, with `form` and `table` functions typed by the related model, as a
//! resource's are:
//!
//! ```ignore
//! #[halogen::relation_manager(relationship = User::posts, record_title_attribute = Post::title)]
//! impl halogen::RelationManagerHooks for PostsRelationManager {
//!     fn form(form: Form<Post>) -> Form<Post> {
//!         form.components((TextInput::new(Post::title).required(),))
//!     }
//!
//!     fn table(table: Table<Post>) -> Table<Post> {
//!         table.columns((TextColumn::new(Post::title).searchable(),))
//!     }
//! }
//! ```
//!
//! The owner's resource lists its managers, which the compiler checks are managers of its model:
//!
//! ```ignore
//! fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
//!     managers.add::<PostsRelationManager>()
//! }
//! ```
//!
//! A manager's records are the owner's related records that the related model's resource in the
//! panel gives the user: its `query` scope applies, and its policy authorizes every read and write.
//! The owner itself is authorized as its page is: `update` on the edit page, `view` on the View
//! page, where the managers are read-only. A create through a manager fills the owner's key in.
//!
//! A manager's table loads when its tab first shows (D33): the page sends it as an optional prop,
//! which the tab's `<WhenVisible>` asks for. [`RelationManager::eager`] sends it with the page, and
//! so does a link to the page that opens the manager's tab.

use std::any::{Any, TypeId, type_name};
use std::collections::BTreeMap;
use std::fmt;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::str::Str;
use laravel::validation::{Rule, Rules};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::action::form_action::form_actions_problem;
use crate::action::{Actions, BulkActions, RecordLessAction};
use crate::form::state::{after_validation_problem, live_fields_problem};
use crate::form::{Form, FormInput, OPTIONS_LIMIT, Operation, has_uploads, item_form_fields};
use crate::http::PanelUser;
use crate::model_column::{HasQuery, ModelColumn, Searchable};
use crate::panel::AnyPanel;
use crate::resource::{BoxFuture, ErasedRecord, ModelResource, RecordOptions, Resource};
use crate::schema::{self, ActionItem, BuiltinActionName, Icon, SelectOption, names};
use crate::table::Table;
use crate::{Badge, ResourcePage, Width};

/// The query string key that names the open manager tab, such as `?relation=posts`.
pub const RELATION: &str = "relation";

/// A relation manager, which `#[halogen::relation_manager]` implements: what binds it to an owner
/// record, whose related records it then reads and writes as a [`Resource`] of the related model.
pub trait ManagesRelation<U>: Send + Sync + 'static {
    /// The relation's name, such as `posts` for `User::posts`, which names the manager's tab, its
    /// URLs and its table's query string keys.
    fn relationship(&self) -> &'static str;

    /// The model whose records own the related records.
    fn owner_model(&self) -> TypeId;

    /// The related model, whose resource in the panel scopes and authorizes the manager's records.
    fn related_model(&self) -> TypeId;

    /// What keeps the manager from booting, each naming the manager: the panel reports them at boot.
    fn problems(&self) -> &[String];

    /// The manager's title, which defaults to the relation's name in title case, such as "Posts".
    fn title(&self) -> String;

    /// The tab's icon.
    fn icon(&self) -> Option<Icon>;

    /// Whether the manager has a `badge` function, which counts on its tab: the page then loads the
    /// badges after it.
    fn has_badge(&self) -> bool;

    /// Whether the manager has an `is_visible` function, which shows its tab for some owners only.
    fn has_visibility(&self) -> bool;

    /// The names of the [queued](crate::ActionDefinition::queued) actions of the manager's rows and
    /// toolbar, whose runs tell their user how they went in a database notification, which the
    /// panel's boot asks for.
    fn queued_actions(&self) -> Vec<String>;

    /// The import that the manager's `fn import` configures, which the panel's boot reads for the
    /// largest file it takes, `halogen:doctor` for the table that records its rows and
    /// `halogen:prune` for the disk of its files. None by default.
    fn importer(&self) -> Option<&crate::import::Importer> {
        None
    }

    /// The disk that the manager's `fn export` names for its files, which `halogen:prune` cleans.
    /// None by default, as for an export that keeps its files on the panel's disk.
    fn export_file_disk(&self) -> Option<&str> {
        None
    }

    /// Whether the database of the related model, where the manager's import records its rows, has
    /// [`IMPORTED_ROWS_TABLE`](crate::import::IMPORTED_ROWS_TABLE), which `halogen:doctor` checks.
    fn has_imported_rows_table(&self) -> BoxFuture<'_, bool>;

    /// The name of the connection that the related model reads, the default connection's when it
    /// names none, which `halogen:doctor` reports a missing
    /// [`IMPORTED_ROWS_TABLE`](crate::import::IMPORTED_ROWS_TABLE) once for.
    fn imported_rows_connection(&self) -> Option<&'static str>;

    /// Deletes the record of the rows of every import on the related model's database whose id,
    /// which grows with time, is below `before`, as `halogen:prune` does for a resource's imports.
    fn prune_imported_rows<'a>(&'a self, before: &'a str) -> BoxFuture<'a, ()>;

    /// Whether the manager's `fn export` can queue, which needs the panel's database notifications.
    /// False by default.
    fn has_queued_export(&self) -> bool {
        false
    }

    /// The manager of `owner`'s related records, which `related`, the related model's resource,
    /// scopes and authorizes. `owner` is the owner's record, which its resource found and authorized
    /// (see [`ResourceAuthorization::owner`](crate::ResourceAuthorization::owner)). A record of another
    /// model is a `500`.
    fn bind<'a>(
        &'a self,
        owner: ErasedRecord<'static>,
        related: &'a dyn Resource<U>,
    ) -> laravel::Result<Box<dyn BoundRelation<U> + 'a>>;
}

/// A relation manager bound to its owner record: a [`Resource`] of the owner's related records,
/// whose writes keep them related, and which links records to the owner and unlinks them.
pub trait BoundRelation<U>: Resource<U> {
    /// What the tab's badge shows for the owner, as the manager's `badge` function counts it: none
    /// without one.
    fn badge(&self) -> BoxFuture<'_, Option<Badge>>;

    /// Whether the owner has the manager's tab, as the manager's `is_visible` function decides:
    /// always without one. The endpoints of a hidden manager are a `404`.
    fn is_visible(&self) -> bool;

    /// The table's header actions that `user` may run: `CreateAction` when the related resource lets
    /// them create, and `AttachAction` and `AssociateAction` when it lets them list its records.
    fn header_actions_for<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Vec<ActionItem>>;

    /// Runs the header action named `action`, `attach` or `associate`, on the records whose keys are
    /// `keys`: each must be one that [`linkable`](Self::linkable) offers. An action that the manager
    /// doesn't have is a `404`, one the user may not run a `403`, and a record it can't link a `422`.
    /// An attach writes each join row with the values of the manager's `join_row_form` in `input`,
    /// the modal's, once they pass its fields' rules.
    fn link<'a>(
        &'a self,
        user: &'a U,
        action: &'a str,
        keys: &'a [String],
        input: &'a Map<String, Value>,
    ) -> BoxFuture<'a, ()>;

    /// The records that the header action named `action` may link, at most
    /// [`OPTIONS_LIMIT`] of them: those of the related resource's query
    /// scope that the owner isn't related to yet, whose title contains `search`, labelled by it.
    fn linkable<'a>(
        &'a self,
        user: &'a U,
        action: &'a str,
        search: Option<&'a str>,
    ) -> BoxFuture<'a, Vec<SelectOption>>;

    /// Adds the columns of each record's join row that the table's
    /// [`join_row`](crate::table::TextColumn::join_row) columns show to `user` to `records`, a page
    /// of the manager's records as [`index`](crate::ResourceReads::index) gives them, rendered as
    /// the columns show them, with one query.
    fn add_join_rows<'a>(&'a self, user: &'a U, records: &'a mut Value) -> BoxFuture<'a, ()>;
}

/// The route keys of the records of `page`, a page of a list's records as
/// [`index`](crate::ResourceReads::index) gives them, whose route key is the attribute
/// `route_key`.
pub fn page_keys(page: &Value, route_key: &str) -> Vec<String> {
    page["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|record| crate::macro_support::option_text(&record[route_key]))
        .collect()
}

/// Adds the values of the join-row columns that `table` shows, from each record's join row in
/// `join_rows`, which holds them by route key, to the records of `page`, whose route key is the
/// attribute `route_key`, rendered as the columns show them. A record without a join row shows
/// none.
pub fn add_join_rows<M: 'static>(
    page: &mut Value,
    route_key: &str,
    table: &Table<M>,
    join_rows: &BTreeMap<String, Value>,
) {
    let Some(records) = page.get_mut("data").and_then(Value::as_array_mut) else {
        return;
    };
    let columns: Vec<_> = table
        .shown_columns()
        .filter(|column| column.column().join_row_type().is_some())
        .collect();
    for record in records {
        let join_row = crate::macro_support::option_text(&record[route_key]).and_then(|key| join_rows.get(&key));
        let Value::Object(record) = record else {
            continue;
        };
        for column in &columns {
            let name = column.column().name();
            let mut value = join_row.map_or(Value::Null, |join_row| join_row[name].clone());
            column.render_value(&mut value);
            record.insert(name.to_owned(), value);
        }
    }
}

/// Marks a relation manager of the model `M`'s relation, which `#[halogen::relation_manager]`
/// implements, so that a resource can only list managers of its own model.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't manage a relation of `{M}`",
    label = "a relation manager of another model",
    note = "a resource lists the managers of its own model's relations, as `#[halogen::relation_manager(relationship = {M}::posts)]`"
)]
pub trait OwnedBy<M> {
    /// The related model, whose records the manager's form writes.
    type Related: 'static;
}

/// The relation manager of work that runs off the request, such as a queued action's run or a queued
/// export: the relation, such as `posts`, of the owner record whose route key is `owner`, which the
/// work binds the manager to again, as the owner's edit page does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Managed {
    pub(crate) owner: String,
    pub(crate) relation: String,
}

impl Managed {
    /// The manager of `relation` of the owner record whose route key is `owner`.
    pub(crate) fn new(owner: &str, relation: &str) -> Self {
        Self {
            owner: owner.to_owned(),
            relation: relation.to_owned(),
        }
    }

    /// The path of the manager's routes under its owner's resource `slug`:
    /// `{slug}/{owner}/relations/{relation}`.
    pub(crate) fn path(&self, slug: &str) -> String {
        format!(
            "{slug}/{}/relations/{}",
            crate::resource::key_segment(&self.owner),
            self.relation
        )
    }
}

/// A resource, or a relation manager bound to its owner record, that work off the request reaches.
pub(crate) enum Reached<'a, U> {
    Resource(Arc<dyn Resource<U>>),
    Manager(Box<dyn BoundRelation<U> + 'a>),
}

impl<'a, U> std::ops::Deref for Reached<'a, U> {
    type Target = dyn Resource<U> + 'a;

    fn deref(&self) -> &Self::Target {
        match self {
            Self::Resource(resource) => &**resource,
            Self::Manager(manager) => &**manager,
        }
    }
}

/// The panel's resource whose whole slug is `slug`, a nested resource bound to its parent record
/// again, as its pages bind it for `user`, or with `manager`, that resource's relation manager bound
/// to its owner record as the owner's edit page binds it: the parent's or the owner's policy and the
/// related resource's authorize it again.
///
/// # Errors
///
/// A `404` for a resource, a manager or an owner that is gone, and a `403` when `user` may no longer
/// reach the owner or list the related records.
pub(crate) async fn reach<'a, U: PanelUser>(
    panel: &'a AnyPanel<U>,
    user: &U,
    slug: &str,
    manager: Option<&Managed>,
) -> laravel::Result<Reached<'a, U>> {
    Ok(match manager {
        Some(managed) => Reached::Manager(bind(panel, user, slug, &managed.owner, &managed.relation).await?),
        None => Reached::Resource(panel.resource_at(user, slug).await?),
    })
}

/// The manager of `relation` on the record of `slug` whose route key is `key`, bound to it as its
/// edit page authorizes it. An unknown resource, record or relation is a `404`, and a user whom the
/// owner's or the related resource's policy denies gets a `403`. A queued run's job binds it so too.
pub(crate) async fn bind<'a, U: PanelUser>(
    panel: &'a AnyPanel<U>,
    user: &U,
    slug: &str,
    key: &str,
    relation: &str,
) -> laravel::Result<Box<dyn BoundRelation<U> + 'a>> {
    bind_on(panel, user, slug, key, relation, Operation::Edit).await
}

/// The manager of `relation`, bound to its owner as `page` authorizes it: the View page's managers
/// only read. A relation page is a page of the owner's that the user may view, so its manager needs
/// the owner's `view` alone, and the related policy authorizes each of its writes, as every
/// manager's does.
pub(crate) async fn bind_on<'a, U: PanelUser>(
    panel: &'a AnyPanel<U>,
    user: &U,
    slug: &str,
    key: &str,
    relation: &str,
    page: Operation,
) -> laravel::Result<Box<dyn BoundRelation<U> + 'a>> {
    // A nested resource bound to its parent record finds the owner under that record, and shares
    // the managers of the resource as the panel registered it.
    let resource = panel.resource_at(user, slug).await?;
    let registered = panel
        .registered(slug)?
        .schema()
        .relation_managers()
        .iter()
        .find(|registered| registered.manager().relationship() == relation)
        .ok_or_else(|| laravel::abort(404))?;
    let manager = registered.manager();
    let page = match registered.is_page() {
        true => Operation::View,
        false => page,
    };
    let owner = resource
        .authorization()
        .owner(user, ResourcePage::of_record(page, key))
        .await?;
    let related = related_for(panel, user, manager.related_model()).await?;
    let bound = manager.bind(owner, related)?;
    if !bound.is_visible() {
        return Err(laravel::abort(404));
    }
    Ok(bound)
}

/// The panel's resource of a manager's related model, which must let `user` list its records.
pub(crate) async fn related_for<'a, U: PanelUser>(
    panel: &'a AnyPanel<U>,
    user: &U,
    model: std::any::TypeId,
) -> laravel::Result<&'a dyn Resource<U>> {
    let related = panel.resource_of(model).ok_or_else(|| laravel::abort(404))?;
    if !related.authorization().can_view_any(Some(user)).await? {
        return Err(laravel::abort(403));
    }
    Ok(&**related)
}

/// The built-in Export and Import that a relation manager with `fn export` and `fn import` shows in
/// its header, to the users whom `exports` and `imports` tell.
pub fn exchange_actions(exports: bool, imports: bool) -> Vec<ActionItem> {
    [
        (exports, BuiltinActionName::Export),
        (imports, BuiltinActionName::Import),
    ]
    .into_iter()
    .filter(|(shown, _)| *shown)
    .map(|(_, name)| ActionItem::from(RecordLessAction::<()>::builtin_schema(name)))
    .collect()
}

/// A query of a resource's model, with its type erased, which
/// [`ResourceAuthorization::scope`](crate::ResourceAuthorization::scope) narrows to the resource's
/// query scope.
pub struct ModelQuery(Box<dyn Any + Send>);

impl std::fmt::Debug for ModelQuery {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("ModelQuery").finish_non_exhaustive()
    }
}

impl ModelQuery {
    /// The query `query`.
    pub fn new<Q: Send + 'static>(query: Q) -> Self {
        Self(Box::new(query))
    }

    /// The query, as the type `Q`.
    ///
    /// # Panics
    ///
    /// When it is a query of another type. The panel checks at boot that a manager's related model is
    /// its related resource's, which only scopes queries of its own model.
    pub fn downcast<Q: 'static>(self) -> Q {
        match self.0.downcast() {
            Ok(query) => *query,
            Err(_) => panic!("a `{}` scopes no other query", type_name::<Q>()),
        }
    }
}

/// A relation manager's tab, as the edit and View pages list them in `relationManagers`: its
/// relation's name, its label and its icon, or a [`RelationGroup`]'s, with its managers.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RelationManagerTab {
    /// The relation's name, or the group's, which is also the tab's key.
    pub name: String,
    /// The tab's text.
    pub label: String,
    /// The icon before the tab's text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// A group's managers, one under the other in its tab.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub managers: Vec<RelationManagerTab>,
}

/// A relation manager as its owner's resource lists it, with whether its table loads with the page,
/// or as a page of its own in the record's sub-navigation.
pub struct RelationManager<U> {
    manager: Arc<dyn ManagesRelation<U>>,
    eager: bool,
    group: Option<Arc<Group>>,
    combined: bool,
    page: bool,
}

impl<U> std::fmt::Debug for RelationManager<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RelationManager")
            .field("eager", &self.eager)
            .field("combined", &self.combined)
            .field("page", &self.page)
            .finish_non_exhaustive()
    }
}

/// The tab of a [`RelationGroup`], which its managers share.
#[derive(Debug)]
pub(crate) struct Group {
    pub(crate) name: String,
    pub(crate) label: String,
    pub(crate) icon: Option<Icon>,
}

impl<U> RelationManager<U> {
    fn new<M: ManagesRelation<U> + Default>() -> Self {
        Self {
            manager: Arc::new(M::default()),
            eager: false,
            group: None,
            combined: false,
            page: false,
        }
    }

    /// The manager `M` as a page of its own, a relation page, which a record's
    /// [`SubNavigation`](crate::SubNavigation) lists rather than a tab.
    pub(crate) fn page<M: ManagesRelation<U> + Default>() -> Self {
        Self {
            page: true,
            ..Self::new::<M>()
        }
    }

    /// Whether the manager is a relation page, whose table shows on a page of its own rather than in
    /// a tab, and whose writes need the owner's `view` alone.
    pub fn is_page(&self) -> bool {
        self.page
    }

    /// Sends the manager's table with the page, rather than when its tab first shows.
    pub fn eager(mut self) -> Self {
        self.eager = true;
        self
    }

    /// Whether the manager's table comes with the page.
    pub fn is_eager(&self) -> bool {
        self.eager
    }

    /// The manager.
    pub fn manager(&self) -> &dyn ManagesRelation<U> {
        &*self.manager
    }

    /// The group whose tab holds the manager.
    pub(crate) fn group(&self) -> Option<&Arc<Group>> {
        self.group.as_ref()
    }

    /// Whether the managers' tabs follow the form's, in one row of tabs
    /// ([`RelationManagers::combine_with_form_tabs`]).
    pub fn is_combined_with_form_tabs(&self) -> bool {
        self.combined
    }
}

impl<U: 'static> RelationManager<U> {
    /// Adds the manager's tab to `tabs`, the tabs of the managers before it: in its group's tab, which
    /// its first manager adds, when it has one.
    pub(crate) fn add_tab(&self, tabs: &mut Vec<RelationManagerTab>) {
        let manager = self.manager();
        let tab = RelationManagerTab {
            name: manager.relationship().to_owned(),
            label: manager.title(),
            icon: manager.icon(),
            managers: Vec::new(),
        };
        match (&self.group, tabs.last_mut()) {
            (Some(group), Some(last)) if last.name == group.name && !last.managers.is_empty() => {
                last.managers.push(tab)
            }
            (Some(group), _) => tabs.push(RelationManagerTab {
                name: group.name.clone(),
                label: group.label.clone(),
                icon: group.icon,
                managers: vec![tab],
            }),
            (None, _) => tabs.push(tab),
        }
    }
}

impl<U> Clone for RelationManager<U> {
    fn clone(&self) -> Self {
        Self {
            manager: Arc::clone(&self.manager),
            eager: self.eager,
            group: self.group.clone(),
            combined: self.combined,
            page: self.page,
        }
    }
}

/// The relation managers of the resource `R`'s edit and View pages, in the order of their tabs,
/// which its `fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self>`
/// lists. A page with one manager shows it as a section under its heading rather than in a tab.
pub struct RelationManagers<R: ModelResource> {
    managers: Vec<RelationManager<R::User>>,
    combined: bool,
    resource: PhantomData<fn() -> R>,
}

impl<R: ModelResource> std::fmt::Debug for RelationManagers<R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RelationManagers")
            .field("combined", &self.combined)
            .finish_non_exhaustive()
    }
}

impl<R: ModelResource> RelationManagers<R> {
    /// No relation managers.
    pub fn new() -> Self {
        Self {
            managers: Vec::new(),
            combined: false,
            resource: PhantomData,
        }
    }

    /// Adds the manager `M`, whose table loads when its tab first shows.
    ///
    /// # Panics
    ///
    /// When the resource has a manager of the same relation.
    pub fn add<M>(self) -> Self
    where
        M: ManagesRelation<R::User> + OwnedBy<R::Model> + Default,
    {
        self.add_with::<M>(|manager| manager)
    }

    /// Adds the manager `M` as `configure` changes it: `managers.add_with::<PostsRelationManager>(RelationManager::eager)`.
    ///
    /// # Panics
    ///
    /// As [`add`](Self::add) does.
    pub fn add_with<M>(self, configure: impl FnOnce(RelationManager<R::User>) -> RelationManager<R::User>) -> Self
    where
        M: ManagesRelation<R::User> + OwnedBy<R::Model> + Default,
    {
        self.push(configure(RelationManager::new::<M>()))
    }

    /// Adds the managers of `group`, in one tab.
    ///
    /// # Panics
    ///
    /// As [`add`](Self::add) does, for each of them.
    pub fn group(self, group: RelationGroup<R>) -> Self {
        group.managers.into_iter().fold(self, Self::push)
    }

    /// Shows the managers' tabs after a first tab of the form, in one row, rather than under the
    /// form: for a record whose related records matter as much as its own fields.
    pub fn combine_with_form_tabs(mut self) -> Self {
        self.combined = true;
        self
    }

    fn push(mut self, manager: RelationManager<R::User>) -> Self {
        let name = manager.manager.relationship();
        assert!(
            self.managers.iter().all(|other| other.manager.relationship() != name),
            "the relation manager of `{name}` is added twice",
        );
        self.managers.push(manager);
        self
    }

    /// The managers, in the order of their tabs.
    pub fn into_vec(self) -> Vec<RelationManager<R::User>> {
        let combined = self.combined;
        self.managers
            .into_iter()
            .map(|manager| RelationManager { combined, ..manager })
            .collect()
    }
}

impl<R: ModelResource> Default for RelationManagers<R> {
    fn default() -> Self {
        Self::new()
    }
}

/// Relation managers that share one tab, one under the other, each under its heading, as
/// `managers.group(RelationGroup::new("Writing").add::<PostsRelationManager>().add::<ReviewsRelationManager>())`.
pub struct RelationGroup<R: ModelResource> {
    group: Arc<Group>,
    managers: Vec<RelationManager<R::User>>,
}

impl<R: ModelResource> std::fmt::Debug for RelationGroup<R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("RelationGroup").finish_non_exhaustive()
    }
}

impl<R: ModelResource> RelationGroup<R> {
    /// A group whose tab says `label`, and is named for it in kebab case by the contract's naming rule,
    /// as "Writing work" is `writing-work`.
    pub fn new(label: impl Into<String>) -> Self {
        let label = label.into();
        Self {
            group: Arc::new(Group {
                name: names::kebab(&label),
                label,
                icon: None,
            }),
            managers: Vec::new(),
        }
    }

    /// The icon before the tab's text.
    pub fn icon(mut self, icon: Icon) -> Self {
        Arc::get_mut(&mut self.group)
            .expect("the group is set up before its managers")
            .icon = Some(icon);
        self
    }

    /// Adds the manager `M` to the group.
    pub fn add<M>(self) -> Self
    where
        M: ManagesRelation<R::User> + OwnedBy<R::Model> + Default,
    {
        self.add_with::<M>(|manager| manager)
    }

    /// Adds the manager `M` to the group as `configure` changes it.
    pub fn add_with<M>(mut self, configure: impl FnOnce(RelationManager<R::User>) -> RelationManager<R::User>) -> Self
    where
        M: ManagesRelation<R::User> + OwnedBy<R::Model> + Default,
    {
        let manager = configure(RelationManager::new::<M>());
        self.managers.push(RelationManager {
            group: Some(Arc::clone(&self.group)),
            ..manager
        });
        self
    }
}

/// One of a relation manager's header actions, which its table shows in the panel's own words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManagerAction {
    /// Creates a related record in a modal of the manager's form, with the owner's key filled in.
    Create,
    /// Links existing records to the owner, through a `#[belongs_to_many]` relation's join table.
    Attach,
    /// Links existing records to the owner, by setting their foreign key.
    Associate,
}

impl ManagerAction {
    /// The action's name, as the schema writes it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Create => BuiltinActionName::Create.as_str(),
            Self::Attach => BuiltinActionName::Attach.as_str(),
            Self::Associate => BuiltinActionName::Associate.as_str(),
        }
    }

    /// The action's schema, whose create is "New {model_label}". The renderer labels a built-in
    /// action in the panel's own words; the label here is its English one.
    pub fn to_schema(self, model_label: &str) -> schema::Action {
        let (label, icon) = match self {
            Self::Create => (format!("New {model_label}"), Icon::Plus),
            Self::Attach => ("Attach".to_owned(), Icon::Link),
            Self::Associate => ("Associate".to_owned(), Icon::Link),
        };
        schema::Action {
            name: self.name().to_owned(),
            label,
            icon: Some(icon),
            ..schema::Action::default()
        }
    }
}

/// How the modal of a manager's header action shows, and what `AttachAction`'s and
/// `AssociateAction`'s pick from, which [`HeaderActions::add_with`] sets for the related model `N`,
/// as in `actions.add_with::<AttachAction>(|attach| attach.preload().search_columns([Tag::handle,
/// Tag::name]))`. A row's `EditAction` and `ViewAction` take their modal's options from their
/// definitions, as any action does. The create modal offers "Create & create another" unless the
/// manager's table turns it off
/// ([`Table::without_create_another`](crate::table::Table::without_create_another)).
pub struct ManagerModal<N> {
    modal: Modal,
    model: PhantomData<fn() -> N>,
}

impl<N> std::fmt::Debug for ManagerModal<N> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("ManagerModal").finish_non_exhaustive()
    }
}

/// What a [`ManagerModal`] sets, without its model.
#[derive(Clone, Default)]
struct Modal {
    slide_over: bool,
    width: Option<Width>,
    preload: bool,
    allow_duplicates: bool,
    search_columns: Vec<&'static str>,
    scope: Option<RecordOptions>,
    /// The create that [`CreateAction::create_with`] puts in place of the relation's insert.
    write: Option<Arc<dyn Any + Send + Sync>>,
}

impl fmt::Debug for Modal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Modal")
            .field("slide_over", &self.slide_over)
            .field("width", &self.width)
            .field("preload", &self.preload)
            .field("allow_duplicates", &self.allow_duplicates)
            .field("search_columns", &self.search_columns)
            .field("query_with", &self.scope.is_some())
            .field("has_replaced_write", &self.write.is_some())
            .finish()
    }
}

impl<N> ManagerModal<N> {
    /// Opens the modal as a panel that slides over from the side of the page.
    pub fn slide_over(mut self) -> Self {
        self.modal.slide_over = true;
        self
    }

    /// How wide the modal is at most, which defaults to [`Width::TwoExtraLarge`].
    pub fn modal_width(mut self, width: Width) -> Self {
        self.modal.width = Some(width);
        self
    }

    /// Loads the first records to pick as the modal opens, rather than once the user types.
    pub fn preload(mut self) -> Self {
        self.modal.preload = true;
        self
    }

    /// Searches the related model's `columns` as the user types, in place of the manager's
    /// `record_title_attribute`, as in `search_columns([Tag::handle, Tag::name])`. Call it again to
    /// add columns of another type.
    pub fn search_columns<C>(mut self, columns: impl IntoIterator<Item = C>) -> Self
    where
        C: ModelColumn<N>,
        C::Value: Searchable,
    {
        self.modal
            .search_columns
            .extend(columns.into_iter().map(|column| column.name()));
        self
    }

    /// Narrows the records to pick, and that a link may choose, with `scope`, which takes the query
    /// of the records the owner has none of yet, in the related resource's `query` scope, and the
    /// panel's user, as in `query_with(|query, _: &User| query.filter(Tag::archived.eq(false)))`.
    pub fn query_with<U, F>(mut self, scope: F) -> Self
    where
        N: HasQuery,
        U: Send + Sync + 'static,
        F: Fn(N::Query, &U) -> N::Query + Send + Sync + 'static,
    {
        let mut options = RecordOptions::new("", OPTIONS_LIMIT);
        options.set_modify_query(scope);
        self.modal.scope = Some(options);
        self
    }

    /// Offers the records the owner has already, whose join row an attach then adds again: for a
    /// join table without a unique index on the two keys, whose rows record each time.
    pub fn allow_duplicates(mut self) -> Self {
        self.modal.allow_duplicates = true;
        self
    }

    /// Puts `write`, a [`ReplacedCreate`](crate::ReplacedCreate), in place of the relation's insert.
    pub(crate) fn replace_write(mut self, write: Arc<dyn Any + Send + Sync>) -> Self {
        self.modal.write = Some(write);
        self
    }
}

/// A header action of a relation manager, with its modal.
#[derive(Debug, Clone)]
pub struct HeaderAction {
    action: ManagerAction,
    modal: Modal,
}

impl HeaderAction {
    /// The action.
    pub fn action(&self) -> ManagerAction {
        self.action
    }

    /// The create that [`CreateAction::create_with`] puts in place of the relation's insert: none without
    /// one, or when it takes another model than `M` or another user than `U`, which
    /// [`has_replaced_write`](Self::has_replaced_write) tells apart.
    pub fn replaced_create<M: 'static, U: 'static>(&self) -> Option<&crate::ReplacedCreate<M, U>> {
        self.modal.write.as_deref()?.downcast_ref()
    }

    /// Whether [`CreateAction::create_with`] replaces the action's write.
    pub fn has_replaced_write(&self) -> bool {
        self.modal.write.is_some()
    }

    /// Whether the action's picker offers the records the owner has already.
    pub fn allows_duplicates(&self) -> bool {
        self.modal.allow_duplicates
    }

    /// The records that the action's picker offers, labelled by and ordered by `title`, the manager's
    /// `record_title_attribute`, and whose search columns contain `search`.
    pub fn record_options(&self, title: &'static str, search: Option<&str>) -> RecordOptions {
        let mut options = self
            .modal
            .scope
            .clone()
            .unwrap_or_else(|| RecordOptions::new(title, OPTIONS_LIMIT));
        options.set_title(title);
        options.set_search_columns(self.modal.search_columns.iter().copied());
        options.set_search(search);
        options
    }

    /// The action's schema, with its modal: the create is "New {model_label}", and `AttachAction`'s
    /// and `AssociateAction`'s modal holds a select of the records to link, labelled `records` and
    /// searched by their `title` attribute, whose options the action's own endpoint gives
    /// (`.../actions/attach/fields/records/options`).
    pub fn to_schema(&self, model_label: &str, records: &str, title: Option<&str>) -> schema::Action {
        let mut action = self.action.to_schema(model_label);
        action.slide_over = self.modal.slide_over;
        action.modal_width = self.modal.width;
        if let (ManagerAction::Attach | ManagerAction::Associate, Some(title)) = (self.action, title) {
            let select = schema::Select {
                field: schema::FieldBase {
                    name: LINKED.to_owned(),
                    label: records.title(),
                    required: true,
                    ..schema::FieldBase::default()
                },
                multiple: true,
                relationship: Some(schema::Relationship {
                    title_attribute: title.to_owned(),
                    preload: self.modal.preload,
                    ..schema::Relationship::default()
                }),
                ..schema::Select::default()
            };
            action.schema = Some(vec![select.into()]);
        }
        action
    }
}

/// The field of `AttachAction`'s and `AssociateAction`'s modal that holds the keys of the records to
/// link.
pub const LINKED: &str = "records";

/// The input that `user` gave the fields of `form`, a manager's `join_row_form`, in `input`, the
/// attach modal's, once it passes the fields' rules, for the attach to take column by column.
pub async fn validate_join_row<J: 'static, U: Send + Sync + 'static>(
    form: &Form<J>,
    user: &U,
    input: &Map<String, Value>,
) -> laravel::Result<FormInput> {
    let unique = |_| -> Rule { unreachable!("the boot check refuses a join-row form's unique field") };
    FormInput::validate(
        form,
        Operation::Create,
        user,
        input.clone(),
        None,
        Rules::new(),
        &[],
        &[],
        unique,
    )
    .await
}

/// What keeps `form`, `manager`'s `join_row_form`, from filling the rows of the join row `row` that
/// the attach writes through `columns`, those that the form's body names: what [`Form::check`] and
/// an action's modal refuse, a field of another column, a `unique` field, which the join table's
/// index decides, a relationship select, whose records no resource of the join row scopes, and a
/// select that loads its options or a file field, which the attach modal doesn't serve.
pub fn join_row_problems<J: 'static>(manager: &str, row: &str, form: &Form<J>, columns: &[&str]) -> Vec<String> {
    let mut problems = Vec::new();
    if let Err(error) = form.check(&[]) {
        problems.push(format!("{manager}'s `join_row_form`: {error}"));
    }
    let modal = format!("{manager}'s attach modal");
    problems.extend(live_fields_problem(form, &modal));
    problems.extend(after_validation_problem(form, &modal));
    problems.extend(form_actions_problem(form, &modal));
    for field in form.fields() {
        let name = field.name();
        if !columns.contains(&name) {
            problems.push(format!(
                "{manager} can't save the join-row field `{name}`: write its column as `{row}::{name}` in \
                 `join_row_form()`"
            ));
        }
        if field.is_unique() || field.has_unique_in() {
            problems.push(format!(
                "{manager}'s `join_row_form` checks `{name}` with `unique`, which a join row can't take: \
                 give the join table a unique index"
            ));
        }
    }
    let fields = form
        .fields()
        .map(|field| (field.name().to_owned(), field))
        .chain(item_form_fields(form.fields()));
    for (path, field) in fields {
        if field.relationship().is_some() {
            problems.push(format!(
                "{manager}'s `join_row_form` has `{path}` as a relationship select, whose records no resource \
                 of the join row scopes: give it `options`"
            ));
        } else if field.options_from().is_some() || field.search_options().is_some() {
            problems.push(format!(
                "{manager}'s `join_row_form` has `{path}` load its options from the server, which the attach \
                 modal doesn't serve: give it `options`"
            ));
        }
    }
    if has_uploads(form) {
        problems.push(format!(
            "{manager}'s `join_row_form` has a file field, which a relation manager's modal doesn't upload"
        ));
    }
    problems
}

/// What keeps `manager`'s actions from linking and unlinking records: `#[halogen::relation_manager]`
/// compiles the writes of `compiled`, the actions that the manager's own functions name, and an
/// action that another function adds to their lists shows without its write.
pub fn link_problems<M: ModelResource>(
    manager: &str,
    header_actions: &HeaderActions<M>,
    record_actions: &Actions<M>,
    toolbar_actions: &BulkActions<M>,
    compiled: &[BuiltinActionName],
) -> Vec<String> {
    use BuiltinActionName::{Associate, Attach, Detach, Dissociate};
    [
        ("header_actions", Attach, "AttachAction"),
        ("header_actions", Associate, "AssociateAction"),
        ("record_actions", Detach, "DetachAction"),
        ("record_actions", Dissociate, "DissociateAction"),
        ("toolbar_actions", Detach, "DetachBulkAction"),
        ("toolbar_actions", Dissociate, "DissociateBulkAction"),
    ]
    .into_iter()
    .filter(|(_, name, _)| !compiled.contains(name))
    .filter(|(place, name, _)| match *place {
        "header_actions" => header_actions
            .iter()
            .any(|entry| entry.action().name() == name.as_str()),
        "record_actions" => record_actions.has_builtin(*name),
        _ => toolbar_actions.has_builtin(*name),
    })
    .map(|(place, _, action)| {
        format!(
            "{manager}'s `{place}` shows `{action}`, which it takes from another function, so the manager doesn't \
             compile its write: name `{action}` in `{place}` itself"
        )
    })
    .collect()
}

/// An action of a relation manager's table header: [`CreateAction`], [`AttachAction`] or
/// [`AssociateAction`].
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't an action of a relation manager's header",
    label = "not a header action",
    note = "a relation manager's header takes `CreateAction`, `AttachAction` and `AssociateAction`"
)]
pub trait ManagerHeaderAction {
    /// The header action it adds.
    const ACTION: ManagerAction;
}

/// Creates a related record from a relation manager's header, in a modal of the manager's form, with
/// the owner's key filled in, for the users whom the related policy's `create` allows. A record
/// created through a `#[belongs_to_many]` relation is attached to the owner.
#[derive(Debug)]
pub struct CreateAction;

/// Attaches existing records to the owner from a relation manager's header, through its
/// `#[belongs_to_many]` relation's join table, for the users whom the related policy's `update`
/// allows on each record. A modal picks them among the related resource's records that the owner has
/// none of yet, searched by the manager's `record_title_attribute` unless
/// [`ManagerModal::search_columns`] says otherwise.
#[derive(Debug)]
pub struct AttachAction;

/// Associates existing records with the owner from a relation manager's header, by setting their
/// foreign key, which the manager names as `foreign_key = Post::user_id`, for the users whom the
/// related policy's `update` allows on each record. A modal picks them among the related resource's
/// records that the owner has none of yet, as [`AttachAction`]'s does.
#[derive(Debug)]
pub struct AssociateAction;

/// Detaches a record from the owner, in a relation manager's rows, after the user confirms, by
/// deleting its row of the `#[belongs_to_many]` relation's join table, for the users whom the related
/// policy's `update` allows. The record itself stays.
#[derive(Debug)]
pub struct DetachAction;

/// Dissociates a record from the owner, in a relation manager's rows, after the user confirms, by
/// clearing its foreign key, which must be nullable, for the users whom the related policy's `update`
/// allows. The record itself stays.
#[derive(Debug)]
pub struct DissociateAction;

/// Detaches the selected records from the owner, as [`DetachAction`] detaches one, each under the
/// related policy's `update`. It is named `detach` among a relation manager's toolbar actions.
#[derive(Debug)]
pub struct DetachBulkAction;

/// Dissociates the selected records from the owner, as [`DissociateAction`] dissociates one, each
/// under the related policy's `update`. It is named `dissociate` among a relation manager's toolbar
/// actions.
#[derive(Debug)]
pub struct DissociateBulkAction;

impl ManagerHeaderAction for CreateAction {
    const ACTION: ManagerAction = ManagerAction::Create;
}

impl ManagerHeaderAction for AttachAction {
    const ACTION: ManagerAction = ManagerAction::Attach;
}

impl ManagerHeaderAction for AssociateAction {
    const ACTION: ManagerAction = ManagerAction::Associate;
}

/// The actions of the table header of the relation manager `M`, which its
/// `fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self>` lists, as
/// `actions.add::<CreateAction>().add::<AttachAction>()`, in the shape of every action list. Without
/// it, the header has `CreateAction`. The rows' actions are an [`Actions<M>`](crate::action::Actions)
/// and the toolbar's a [`BulkActions<M>`](crate::action::BulkActions), as a resource's are.
pub struct HeaderActions<M>(Vec<HeaderAction>, PhantomData<fn() -> M>);

impl<M> HeaderActions<M> {
    /// No header actions.
    pub fn new() -> Self {
        Self(Vec::new(), PhantomData)
    }

    /// Whether the header offers `action`.
    pub fn contains(&self, action: ManagerAction) -> bool {
        self.0.iter().any(|entry| entry.action == action)
    }

    /// The header's actions, in order.
    pub fn iter(&self) -> impl Iterator<Item = &HeaderAction> + '_ {
        self.0.iter()
    }
}

impl<M: ModelResource> HeaderActions<M> {
    /// Adds the action `A`.
    ///
    /// # Panics
    ///
    /// When the header has it already.
    pub fn add<A: ManagerHeaderAction>(self) -> Self {
        self.add_with::<A>(|modal| modal)
    }

    /// Adds the action `A`, whose modal `configure` shapes, as in
    /// `add_with::<CreateAction>(|modal| modal.slide_over())`.
    ///
    /// # Panics
    ///
    /// When the header has it already, when the modal of `CreateAction` sets what to pick, which only
    /// `AttachAction` and `AssociateAction` pick, and when the modal of an action other than
    /// `AttachAction` allows duplicates, which only a join table holds.
    pub fn add_with<A: ManagerHeaderAction>(
        mut self,
        configure: impl FnOnce(ManagerModal<M::Model>) -> ManagerModal<M::Model>,
    ) -> Self {
        let action = A::ACTION;
        assert!(
            self.0.iter().all(|other| other.action != action),
            "the action `{}` is added twice",
            action.name()
        );
        let ManagerModal { modal, .. } = configure(ManagerModal {
            modal: Modal::default(),
            model: PhantomData,
        });
        let picks =
            modal.preload || modal.allow_duplicates || !modal.search_columns.is_empty() || modal.scope.is_some();
        assert!(
            !picks || action != ManagerAction::Create,
            "the action `create` picks no records, so its modal has no `preload`, `search_columns`, \
             `query_with` or `allow_duplicates`"
        );
        assert!(
            modal.write.is_none() || action == ManagerAction::Create,
            "the action `{}` creates nothing, so it takes no `create_with`: only `CreateAction` does",
            action.name()
        );
        assert!(
            !modal.allow_duplicates || action == ManagerAction::Attach,
            "the action `{}` sets a foreign key, which holds one owner, so it can't allow duplicates",
            action.name()
        );
        self.0.push(HeaderAction { action, modal });
        self
    }
}

impl<M> Default for HeaderActions<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M> Clone for HeaderActions<M> {
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<M> fmt::Debug for HeaderActions<M> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("HeaderActions").field(&self.0).finish()
    }
}

/// The panel's resource of a manager's related model, whose `TypeId` is `model`: its scope and
/// policy bound the manager's records, and the static checks of the built-in actions in the manager's
/// rows and toolbar, such as `EditAction`'s, reach it here. A model without a resource in the panel
/// is a `404`, as the manager's tab is then absent.
pub async fn related_resource<U: PanelUser>(model: TypeId) -> laravel::Result<Arc<dyn Resource<U>>> {
    let panel = crate::panel::current::<U>().await?;
    panel.resource_of(model).cloned().ok_or_else(|| laravel::abort(404))
}

/// Whether the action named `name` in a manager's rows or toolbar needs the related policy's `update`
/// on its record beside its own `authorize`: every action that changes the record does, which is
/// all but `ViewAction` and the deletes, whose own abilities are `view` and `delete`.
pub fn needs_update(name: &str) -> bool {
    ![BuiltinActionName::View.as_str(), BuiltinActionName::Delete.as_str()].contains(&name)
}

/// The prop of the edit and View pages that holds the table of the manager of `relation`, such as
/// `relationManager:posts`. Each manager's table is a page prop of its own, so that a partial reload
/// of one replaces it whole rather than merging into the others.
pub fn prop_name(relation: &str) -> String {
    format!("relationManager:{relation}")
}

/// The query string of a table under `namespace` in `query`, as a table's own: a relation manager's
/// `posts[page]=2&posts[filter][status][]=draft` is `page=2&filter[status][]=draft` under `posts`.
/// Every other key is left out.
pub fn scoped_query(query: &str, namespace: &str) -> String {
    let prefix = format!("{namespace}[");
    let mut scoped = form_urlencoded::Serializer::new(String::new());
    for (key, value) in form_urlencoded::parse(query.as_bytes()) {
        let Some((name, rest)) = key.strip_prefix(&prefix).and_then(|key| key.split_once(']')) else {
            continue;
        };
        scoped.append_pair(&format!("{name}{rest}"), &value);
    }
    scoped.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource::TableQuery;
    use crate::table::FilterValue;

    #[test]
    fn a_namespaced_query_reads_as_the_table_s_own() {
        let query = "posts%5Bsearch%5D=ann&posts[sort]=-title&posts[page]=2&posts[filter][status][]=draft\
                     &posts[filter][status][]=review&posts[filter][mine]=1&search=other&tags[page]=3&posts=x";
        assert_eq!(
            scoped_query(query, "posts"),
            "search=ann&sort=-title&page=2&filter%5Bstatus%5D%5B%5D=draft&filter%5Bstatus%5D%5B%5D=review&filter%5Bmine%5D=1"
        );
        let table = TableQuery::parse_in(query, "posts");
        assert_eq!(table.search.as_deref(), Some("ann"));
        assert_eq!(crate::table::sort_param(&table.sort), "-title");
        assert_eq!(table.page, Some(2));
        assert_eq!(table.filters["status"], ["draft", "review"].into());
        assert_eq!(table.filters["mine"], FilterValue::One("1".into()));
        assert_eq!(TableQuery::parse_in(query, "tags").page, Some(3));
        assert_eq!(TableQuery::parse_in(query, "comments"), TableQuery::default());

        let cursors = "cursor=outer&posts[cursor]=inner";
        assert_eq!(TableQuery::parse_in(cursors, "posts").cursor.as_deref(), Some("inner"));
        assert_eq!(TableQuery::parse_in(cursors, "tags").cursor, None);
    }

    struct Tag;

    struct Name;

    impl ModelColumn<Tag> for Name {
        type Value = String;

        fn name(&self) -> &'static str {
            "name"
        }
    }

    struct Handle;

    impl ModelColumn<Tag> for Handle {
        type Value = String;

        fn name(&self) -> &'static str {
            "handle"
        }
    }

    struct Tags;

    impl ModelResource for Tags {
        type Model = Tag;
        type User = ();

        async fn check(_: &(), _: &Tag, _: crate::RecordAbility) -> laravel::Result<laravel::auth::Access> {
            Ok(laravel::auth::Access::allow())
        }

        async fn check_create(_: &()) -> laravel::Result<laravel::auth::Access> {
            Ok(laravel::auth::Access::allow())
        }

        fn page_url(page: crate::ResourcePage<'_, Tag>) -> laravel::Result<String> {
            Ok(match page {
                crate::ResourcePage::Index | crate::ResourcePage::Create => "/tags".into(),
                crate::ResourcePage::Edit(_) | crate::ResourcePage::View(_) => "/tags/1".into(),
            })
        }

        async fn delete(_: &(), _: &Tag) -> laravel::Result<()> {
            Ok(())
        }
    }

    /// A manager of the relation `name` of a `Tag`, which binds to no owner.
    #[derive(Default)]
    struct Manager<const N: usize>;

    impl<const N: usize> ManagesRelation<()> for Manager<N> {
        fn relationship(&self) -> &'static str {
            ["posts", "reviews", "tags"][N]
        }

        fn owner_model(&self) -> TypeId {
            TypeId::of::<Tag>()
        }

        fn related_model(&self) -> TypeId {
            TypeId::of::<Tag>()
        }

        fn problems(&self) -> &[String] {
            &[]
        }

        fn title(&self) -> String {
            ["Posts", "Reviews", "Tags"][N].to_owned()
        }

        fn icon(&self) -> Option<Icon> {
            None
        }

        fn has_badge(&self) -> bool {
            false
        }

        fn has_visibility(&self) -> bool {
            false
        }

        fn queued_actions(&self) -> Vec<String> {
            Vec::new()
        }

        fn has_imported_rows_table(&self) -> BoxFuture<'_, bool> {
            Box::pin(async { Ok(true) })
        }

        fn imported_rows_connection(&self) -> Option<&'static str> {
            None
        }

        fn prune_imported_rows<'a>(&'a self, _: &'a str) -> BoxFuture<'a, ()> {
            Box::pin(async { Ok(()) })
        }

        fn bind<'a>(
            &'a self,
            _: ErasedRecord<'static>,
            _: &'a dyn Resource<()>,
        ) -> laravel::Result<Box<dyn BoundRelation<()> + 'a>> {
            Err(laravel::abort(500))
        }
    }

    impl<const N: usize> OwnedBy<Tag> for Manager<N> {
        type Related = Tag;
    }

    #[test]
    fn a_group_shares_one_tab_and_combining_marks_every_manager() {
        let managers = RelationManagers::<Tags>::new()
            .group(
                RelationGroup::new("Writing work")
                    .icon(Icon::Newspaper)
                    .add::<Manager<0>>()
                    .add::<Manager<1>>(),
            )
            .add::<Manager<2>>()
            .combine_with_form_tabs()
            .into_vec();
        assert!(managers.iter().all(RelationManager::is_combined_with_form_tabs));
        let mut tabs = Vec::new();
        for manager in &managers {
            manager.add_tab(&mut tabs);
        }
        let tabs = serde_json::to_value(&tabs).unwrap();
        assert_eq!(
            tabs,
            serde_json::json!([
                {
                    "name": "writing-work",
                    "label": "Writing work",
                    "icon": "newspaper",
                    "managers": [{ "name": "posts", "label": "Posts" }, { "name": "reviews", "label": "Reviews" }],
                },
                { "name": "tags", "label": "Tags" },
            ])
        );
    }

    #[test]
    fn a_groups_name_is_its_label_by_the_contracts_naming_rule() {
        let group = RelationGroup::<Tags>::new("Writer's GitHub work");
        assert_eq!(group.group.name, "writer-s-git-hub-work");
    }

    #[test]
    #[should_panic(expected = "the relation manager of `posts` is added twice")]
    fn a_grouped_manager_is_added_once() {
        let _ = RelationManagers::<Tags>::new()
            .add::<Manager<0>>()
            .group(RelationGroup::new("Writing").add::<Manager<0>>());
    }

    #[test]
    fn a_manager_lists_each_header_action_once() {
        use crate::action::{AttachAction, CreateAction};

        let header = HeaderActions::<Tags>::new()
            .add_with::<CreateAction>(|modal| modal.slide_over().modal_width(Width::ThreeExtraLarge))
            .add_with::<AttachAction>(|attach| attach.preload().search_columns([Handle]).search_columns([Name]));
        let actions: Vec<ManagerAction> = header.iter().map(HeaderAction::action).collect();
        assert_eq!(actions, [ManagerAction::Create, ManagerAction::Attach]);
        let create = header.iter().next().unwrap().to_schema("tag", "tags", Some("name"));
        assert_eq!(create.label, "New tag");
        assert!(create.slide_over);
        assert_eq!(create.modal_width, Some(Width::ThreeExtraLarge));
        let attach = header.iter().nth(1).unwrap();
        let schema = attach.to_schema("tag", "tags", Some("name"));
        assert_eq!(schema.label, "Attach");
        let picker = serde_json::to_value(&schema.schema.as_ref().unwrap()[0]).unwrap();
        assert_eq!(picker["relationship"]["preload"], true);
        let options = attach.record_options("name", Some("rust"));
        assert_eq!(options.search_columns(), ["handle", "name"]);
        assert_eq!((options.title(), options.search()), ("name", Some("rust")));
        assert!(!attach.allows_duplicates());
    }

    #[test]
    fn a_picker_searches_its_title_unless_told_otherwise() {
        use crate::action::AssociateAction;

        let header = HeaderActions::<Tags>::new().add::<AssociateAction>();
        let options = header.iter().next().unwrap().record_options("name", None);
        assert_eq!(options.search_columns(), ["name"]);
    }

    #[test]
    #[should_panic(expected = "the action `attach` is added twice")]
    fn an_action_is_added_once() {
        use crate::action::AttachAction;

        HeaderActions::<Tags>::new().add::<AttachAction>().add::<AttachAction>();
    }

    #[test]
    #[should_panic(expected = "the action `create` picks no records")]
    fn a_create_picks_nothing() {
        use crate::action::CreateAction;

        HeaderActions::<Tags>::new().add_with::<CreateAction>(ManagerModal::preload);
    }

    #[test]
    #[should_panic(expected = "the action `associate` sets a foreign key")]
    fn only_an_attach_allows_duplicates() {
        use crate::action::AssociateAction;

        HeaderActions::<Tags>::new().add_with::<AssociateAction>(ManagerModal::allow_duplicates);
    }

    #[test]
    fn an_action_whose_write_the_manager_does_not_compile_keeps_the_panel_from_booting() {
        use crate::action::{AttachAction, DetachAction, DissociateBulkAction};

        let header = HeaderActions::<Tags>::new().add::<AttachAction>();
        let rows = Actions::<Tags>::new().add::<DetachAction>();
        let toolbar = BulkActions::<Tags>::new().add::<DissociateBulkAction>();
        let problems =
            |compiled: &[BuiltinActionName]| link_problems("TagsManager", &header, &rows, &toolbar, compiled);
        assert_eq!(
            problems(&[BuiltinActionName::Attach, BuiltinActionName::Detach]),
            [
                "TagsManager's `toolbar_actions` shows `DissociateBulkAction`, which it takes from another function, so \
                 the manager doesn't compile its write: name `DissociateBulkAction` in `toolbar_actions` itself"
            ]
        );
        assert_eq!(problems(&[]).len(), 3);
    }

    #[laravel::model::join_row(table = "category_tag")]
    struct Beat {
        lead_editor: bool,
        notes: Option<String>,
    }

    struct Editor {
        is_admin: bool,
    }

    fn read_notes(editor: &Editor) -> bool {
        editor.is_admin
    }

    fn ready<T>(future: impl Future<Output = T>) -> T {
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        match std::pin::pin!(future).poll(&mut context) {
            std::task::Poll::Ready(output) => output,
            std::task::Poll::Pending => panic!("the future isn't ready"),
        }
    }

    #[test]
    fn each_record_of_a_page_takes_the_rendered_columns_of_its_join_row_that_the_user_sees() {
        use crate::table::{IconColumn, TextColumn};

        let table = Table::<Tag>::new().columns((
            IconColumn::join_row(Beat::lead_editor).boolean(),
            TextColumn::join_row(Beat::notes).markdown().visible_for(read_notes),
        ));
        let page = || {
            serde_json::json!({
                "data": [{ "slug": "news", "name": "News" }, { "slug": "tutorials", "name": "Tutorials" }],
                "total": 2,
            })
        };
        let join_rows = BTreeMap::from([(
            "news".to_owned(),
            serde_json::json!({ "lead_editor": true, "notes": "**Lead** <script>alert(1)</script>", "since": "2024-03-01" }),
        )]);
        assert_eq!(page_keys(&page(), "slug"), ["news", "tutorials"]);

        let mut admins = page();
        let admin = ready(table.for_user(Some(&Editor { is_admin: true }))).unwrap();
        add_join_rows(&mut admins, "slug", &admin, &join_rows);
        assert_eq!(
            admins["data"],
            serde_json::json!([
                { "slug": "news", "name": "News", "lead_editor": true, "notes": "<strong>Lead</strong> " },
                { "slug": "tutorials", "name": "Tutorials", "lead_editor": null, "notes": null },
            ])
        );

        let mut writers = page();
        let writer = ready(table.for_user(Some(&Editor { is_admin: false }))).unwrap();
        add_join_rows(&mut writers, "slug", &writer, &join_rows);
        assert_eq!(
            writers["data"],
            serde_json::json!([
                { "slug": "news", "name": "News", "lead_editor": true },
                { "slug": "tutorials", "name": "Tutorials", "lead_editor": null },
            ])
        );
    }

    #[test]
    fn a_join_row_form_holds_only_what_the_attach_writes() {
        use crate::form::{Select, TextInput, Toggle};
        use crate::model_column::fixtures::Post;

        let problems =
            |form: &Form<Post>, columns: &[&str]| join_row_problems("BeatsRelationManager", "Beat", form, columns);
        let form = || Form::<Post>::new().components((Toggle::new(Post::PUBLISHED), TextInput::new(Post::TITLE)));
        assert!(problems(&form(), &["published", "title"]).is_empty());
        // A field that a helper adds is no column of the body's, whose value the attach would drop.
        assert_eq!(
            problems(&form(), &["published"]),
            [
                "BeatsRelationManager can't save the join-row field `title`: write its column as `Beat::title` in \
              `join_row_form()`"
            ]
        );

        let invalid = Form::<Post>::new().components((TextInput::new(Post::TITLE).regex("("),));
        let found = problems(&invalid, &["title"]);
        assert!(
            found[0].starts_with("BeatsRelationManager's `join_row_form`: `title` has an invalid regex `(`: "),
            "{found:?}"
        );

        let loaded = Form::<Post>::new().components((
            Toggle::new(Post::PUBLISHED),
            Select::new(Post::TITLE).options_with(Post::PUBLISHED, |_: bool| async { Ok([("a", "A")]) }),
        ));
        assert_eq!(
            problems(&loaded, &["published", "title"]),
            [
                "BeatsRelationManager's `join_row_form` has `title` load its options from the server, which the \
              attach modal doesn't serve: give it `options`"
            ]
        );
    }
}
