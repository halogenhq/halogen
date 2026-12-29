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
//!         form.components([TextInput::new(Post::title).required()])
//!     }
//!
//!     fn table(table: Table<Post>) -> Table<Post> {
//!         table.columns([TextColumn::new(Post::title).searchable()])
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
//! page, whose managers leave out the built-in actions that write unless the resource gives them
//! ([`RelationManager::without_read_only`]). A create through a manager fills the owner's key in.
//!
//! A manager's table loads when its tab first shows (D33): the page sends it as an optional prop,
//! which the tab's `<WhenVisible>` asks for. [`RelationManager::eager`] sends it with the page, and
//! so does a link to the page that opens the manager's tab.
//!
//! A relationship whose records a nested resource lists takes that resource as its manager, with
//! [`RelationManagers::resource`]: its table, actions and policy are the nested list's, under the
//! owner record.

mod nested;

use std::any::Any;
use std::fmt;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::str::Str;
use serde::{Deserialize, Serialize};

use crate::action::{ActionName, RecordLessAction, ReplicateAction};
use crate::form::{OPTIONS_LIMIT, Operation};
use crate::i18n::Label;
use crate::model_column::{HasQuery, ModelColumn, Searchable};
use crate::model_type::ModelType;
use crate::page::NestedResource;
use crate::panel::AnyPanel;
use crate::resource::engine::managers::{BoundRelation, LINKED, ManagesRelation, RelatedResource};
use crate::resource::{ModelResource, RecordOptions, Resource};
use crate::schema::{self, BuiltinActionName, Icon, names};
use crate::{PanelUser, ResourcePage, Width};

/// The query string key that names the open manager tab, such as `?relation=posts`.
pub(crate) const RELATION: &str = "relation";

/// Marks a relation manager of the model `M`'s relation, which `#[halogen::relation_manager]`
/// implements, so that a resource can only list managers of its own model.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't manage a relation of `{M}`",
    label = "a relation manager of another model",
    note = "a resource lists the managers of its own model's relations, as `#[halogen::relation_manager(relationship \
            = {M}::posts)]`"
)]
pub trait OwnedBy<M> {
    /// The related model, whose records the manager's form writes.
    type Related: 'static;

    /// The relation's name, such as `posts` for `User::posts`.
    const RELATIONSHIP: &'static str;
}

/// The relation manager of work that runs off the request, such as a queued action's run or a queued
/// export: the relation, such as `posts`, of the owner record whose route key is `owner`, which the
/// work binds the manager to again, as the owner's page that offered it does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Managed {
    pub(crate) owner: String,
    pub(crate) relation: String,
}

impl Managed {
    pub(crate) fn new(owner: &str, relation: &str) -> Self {
        Self {
            owner: owner.to_owned(),
            relation: relation.to_owned(),
        }
    }

    pub(crate) fn path(&self, slug: &str) -> String {
        format!(
            "{slug}/{}/relations/{}",
            crate::resource::key_segment(&self.owner),
            self.relation
        )
    }
}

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

pub(crate) async fn reach<'a, U: PanelUser>(
    panel: &'a AnyPanel<U>,
    user: &U,
    slug: &str,
    manager: Option<&Managed>,
    action: &str,
) -> laravel::Result<Reached<'a, U>> {
    Ok(match manager {
        Some(managed) => {
            Reached::Manager(bind_for(panel, user, slug, (&managed.owner, &managed.relation), action).await?)
        }
        None => Reached::Resource(panel.list_at(user, slug).await?),
    })
}

pub(crate) async fn bind<'a, U: PanelUser>(
    panel: &'a AnyPanel<U>,
    user: &U,
    slug: &str,
    key: &str,
    relation: &str,
) -> laravel::Result<Box<dyn BoundRelation<U> + 'a>> {
    bind_on(panel, user, slug, key, relation, Operation::Edit).await
}

// The manager as the owner's edit page has it, or as its View page does where that page alone offers the user `action`.
pub(crate) async fn bind_for<'a, U: PanelUser>(
    panel: &'a AnyPanel<U>,
    user: &U,
    slug: &str,
    (key, relation): (&str, &str),
    action: &str,
) -> laravel::Result<Box<dyn BoundRelation<U> + 'a>> {
    let refusal = match bind_on(panel, user, slug, key, relation, Operation::Edit).await {
        Ok(manager) => return Ok(manager),
        Err(refusal) => refusal,
    };
    let owner = panel.registered(slug)?;
    let is_offered = owner.authorization().has_view_page()
        && owner.schema().relation_managers().iter().any(|registered| {
            registered.manager().relationship() == relation
                && !(registered.is_read_only_on(Operation::View) && is_write(action))
        });
    if !is_offered {
        return Err(refusal);
    }
    bind_on(panel, user, slug, key, relation, Operation::View)
        .await
        .map_err(|_| refusal)
}

// The built-in actions that a read-only manager leaves out.
pub(crate) fn is_write(action: &str) -> bool {
    action == <ReplicateAction as ActionName>::NAME
        || BuiltinActionName::ALL.iter().any(|builtin| {
            builtin.as_str() == action && !matches!(builtin, BuiltinActionName::View | BuiltinActionName::Export)
        })
}

pub(crate) fn without_writes(items: Vec<schema::ActionItem>) -> Vec<schema::ActionItem> {
    items
        .into_iter()
        .filter_map(|item| match item {
            schema::ActionItem::Action(action) => {
                (!is_write(&action.name)).then_some(schema::ActionItem::Action(action))
            }
            schema::ActionItem::Group(mut group) => {
                group.group = without_writes(group.group);
                (!group.group.is_empty()).then_some(schema::ActionItem::Group(group))
            }
        })
        .collect()
}

// A relation page needs the owner's `view` alone, since the related policy authorizes each of its writes.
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
    let page = if registered.is_page() { Operation::View } else { page };
    if !registered.is_shown_on(page) {
        return Err(laravel::abort(404));
    }
    let owner = resource
        .authorization()
        .owner(user, ResourcePage::of_record(page, key))
        .await?;
    let related = related_for(panel, user, manager.related_model()).await?;
    let bound = manager.bind(&owner, related)?;
    if !bound.is_visible() {
        return Err(laravel::abort(404));
    }
    Ok(bound)
}

pub(crate) async fn related_for<'a, U: PanelUser>(
    panel: &'a AnyPanel<U>,
    user: &U,
    model: ModelType,
) -> laravel::Result<RelatedResource<'a, U>> {
    let related = panel.managed_resource_of(model).ok_or_else(|| laravel::abort(404))?;
    if !related.resource.authorization().can_view_any(Some(user)).await? {
        return Err(laravel::abort(403));
    }
    Ok(related)
}

/// A relation manager's tab, as the edit and View pages list them in `relationManagers`: its
/// relation's name, its label and its icon, or a [`RelationGroup`]'s, with its managers.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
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
    hidden_on: Option<Operation>,
    without_read_only: bool,
}

impl<U> std::fmt::Debug for RelationManager<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RelationManager")
            .field("eager", &self.eager)
            .field("combined", &self.combined)
            .field("page", &self.page)
            .field("hidden_on", &self.hidden_on)
            .field("without_read_only", &self.without_read_only)
            .finish_non_exhaustive()
    }
}

#[derive(Debug)]
pub(crate) struct Group {
    pub(crate) name: String,
    pub(crate) label: Label,
    pub(crate) icon: Option<Icon>,
}

impl<U> RelationManager<U> {
    fn new<M: ManagesRelation<U> + Default>() -> Self {
        Self::of(Arc::new(M::default()))
    }

    fn of(manager: Arc<dyn ManagesRelation<U>>) -> Self {
        Self {
            manager,
            eager: false,
            group: None,
            combined: false,
            page: false,
            hidden_on: None,
            without_read_only: false,
        }
    }

    pub(crate) fn page<M: ManagesRelation<U> + Default>() -> Self {
        Self {
            page: true,
            ..Self::new::<M>()
        }
    }

    /// Whether the manager is a relation page, whose table shows on a page of its own rather than in
    /// a tab, and whose writes need the owner's `view` alone.
    pub(crate) fn is_page(&self) -> bool {
        self.page
    }

    /// Sends the manager's table with the page, rather than when its tab first shows.
    pub fn eager(mut self) -> Self {
        self.eager = true;
        self
    }

    /// Whether the manager's table comes with the page.
    pub(crate) fn is_eager(&self) -> bool {
        self.eager
    }

    /// Leaves the manager off the record's `operation` page, [`Operation::Edit`] or [`Operation::View`], as for a
    /// relationship whose records the edit form already holds: its endpoints answer that page with a `404`.
    ///
    /// # Panics
    ///
    /// On [`Operation::Create`], which no manager shows on.
    #[track_caller]
    pub fn hidden_on(mut self, operation: Operation) -> Self {
        assert!(
            operation != Operation::Create,
            "a relation manager shows on a record's edit and View pages alone, so `hidden_on(Operation::Create)` hides \
             nothing: hide it on `Operation::Edit` or `Operation::View`",
        );
        self.hidden_on = Some(operation);
        self
    }

    /// Gives the owner's View page every action of the manager, as its edit page has them. Without it, that page leaves
    /// out the built-in actions that write, such as Create, Edit, Delete and Attach, and Import. The application's own
    /// actions, View and Export show there either way, and each asks for its own ability.
    pub fn without_read_only(mut self) -> Self {
        self.without_read_only = true;
        self
    }

    pub(crate) fn is_read_only_on(&self, page: Operation) -> bool {
        page == Operation::View && !self.page && !self.without_read_only
    }

    /// Whether the manager shows on the record's `page`, [`Operation::Edit`] or [`Operation::View`].
    pub(crate) fn is_shown_on(&self, page: Operation) -> bool {
        self.hidden_on != Some(page)
    }

    /// The manager.
    pub fn manager(&self) -> &dyn ManagesRelation<U> {
        &*self.manager
    }

    pub(crate) fn group(&self) -> Option<&Arc<Group>> {
        self.group.as_ref()
    }

    /// Whether the managers' tabs follow the form's, in one row of tabs
    /// ([`RelationManagers::combine_with_form_tabs`]).
    pub(crate) fn is_combined_with_form_tabs(&self) -> bool {
        self.combined
    }
}

impl<U: 'static> RelationManager<U> {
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
                label: group.label.text(),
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
            hidden_on: self.hidden_on,
            without_read_only: self.without_read_only,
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

    /// Adds the manager over the records of `N`, a resource nested under `R`, whose table, actions and policy are
    /// its nested list's under the owner record, as `managers.resource::<AgendaItemResource>()`. It is named for the
    /// nested resource's slug in snake case, as `agenda_items`.
    ///
    /// # Panics
    ///
    /// As [`add`](Self::add) does.
    pub fn resource<N>(self) -> Self
    where
        N: NestedResource<Parent = R, User = R::User> + Resource<R::User>,
        R::Model: laravel::model::Model + Serialize + Clone,
        R::User: PanelUser,
    {
        self.resource_with::<N>(|manager| manager)
    }

    /// Adds the manager over the records of `N` as `configure` changes it, as in
    /// `managers.resource_with::<AgendaItemResource>(|agenda| agenda.hidden_on(Operation::Edit))`.
    ///
    /// # Panics
    ///
    /// As [`add`](Self::add) does.
    pub fn resource_with<N>(self, configure: impl FnOnce(RelationManager<R::User>) -> RelationManager<R::User>) -> Self
    where
        N: NestedResource<Parent = R, User = R::User> + Resource<R::User>,
        R::Model: laravel::model::Model + Serialize + Clone,
        R::User: PanelUser,
    {
        self.push(configure(RelationManager::of(Arc::new(
            nested::NestedManager::<N>::new(),
        ))))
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
    /// A group whose tab says `label`, and is named for its `en` words in kebab case by the contract's naming rule, as "Writing work" is `writing-work`.
    pub fn new(label: impl Into<Label>) -> Self {
        let label = label.into();
        Self {
            group: Arc::new(Group {
                name: names::kebab(&label.english()),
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
#[non_exhaustive]
pub enum ManagerAction {
    /// Creates a related record in a modal of the manager's form, with the owner's key filled in.
    Create,
    /// Links existing records to the owner, through the join table of a `#[belongs_to_many]`,
    /// `#[morph_to_many]` or `#[morphed_by_many]` relation.
    Attach,
    /// Links existing records to the owner, by setting their foreign key, or the type and the key of
    /// their `#[morph_to]` relation.
    Associate,
    /// Writes the owner's related records to a file, as the manager's `fn export` configures.
    Export,
    /// Writes related records from a CSV file, as the manager's `fn import` configures.
    Import,
}

impl ManagerAction {
    /// The action's name, as the schema writes it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Create => BuiltinActionName::Create.as_str(),
            Self::Attach => BuiltinActionName::Attach.as_str(),
            Self::Associate => BuiltinActionName::Associate.as_str(),
            Self::Export => BuiltinActionName::Export.as_str(),
            Self::Import => BuiltinActionName::Import.as_str(),
        }
    }

    /// The action's schema, whose create is "New {model_label}". The renderer labels a built-in
    /// action in the panel's own words; the label here is its English one.
    pub fn to_schema(self, model_label: &str) -> schema::Action {
        let (label, icon) = match self {
            Self::Create => (format!("New {model_label}"), Icon::Plus),
            Self::Attach => ("Add existing".to_owned(), Icon::Link),
            Self::Associate => ("Add existing".to_owned(), Icon::Link),
            Self::Export => return RecordLessAction::<()>::builtin_schema(BuiltinActionName::Export),
            Self::Import => return RecordLessAction::<()>::builtin_schema(BuiltinActionName::Import),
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
/// definitions, as any action does. The create modal offers "Create and add another" unless the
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

#[derive(Clone, Default)]
struct Modal {
    slide_over: bool,
    width: Option<Width>,
    preload: bool,
    pick_from_table: bool,
    allow_duplicates: bool,
    search_columns: Vec<&'static str>,
    scope: Option<RecordOptions>,
    write: Option<Arc<dyn Any + Send + Sync>>,
}

impl fmt::Debug for Modal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Modal")
            .field("slide_over", &self.slide_over)
            .field("width", &self.width)
            .field("preload", &self.preload)
            .field("pick_from_table", &self.pick_from_table)
            .field("allow_duplicates", &self.allow_duplicates)
            .field("search_columns", &self.search_columns)
            .field("scope", &self.scope.is_some())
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

    /// Lets the user pick the records from the related resource's table too, in a modal over this one:
    /// its columns, search, sort, filters and tabs, over the records that the action offers, without
    /// its actions.
    pub fn pick_from_table(mut self) -> Self {
        self.modal.pick_from_table = true;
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
    /// of the records the owner has none of yet, in the related resource's `query` scope, as in
    /// `scope(|query| query.filter(Tag::archived.eq(false)))`.
    /// Beside [`query_with`](Self::query_with), both apply, in the order of the calls.
    pub fn scope<F>(mut self, scope: F) -> Self
    where
        N: HasQuery,
        F: Fn(N::Query) -> N::Query + Send + Sync + 'static,
    {
        let mut options = RecordOptions::new("", OPTIONS_LIMIT);
        options.set_scope(scope);
        self.modal.scope = Some(options);
        self
    }

    /// Narrows the records to pick for the panel's user, as [`scope`](Self::scope) does for everyone,
    /// as in `query_with(|query, user: &User| query.filter(Tag::user_id.eq(user.id)))`.
    /// Beside [`scope`](Self::scope), both apply, in the order of the calls.
    pub fn query_with<U, F>(mut self, modify: F) -> Self
    where
        N: HasQuery,
        U: Send + Sync + 'static,
        F: Fn(N::Query, &U) -> N::Query + Send + Sync + 'static,
    {
        let mut options = RecordOptions::new("", OPTIONS_LIMIT);
        options.set_modify_query(modify);
        self.modal.scope = Some(options);
        self
    }

    /// Offers the records the owner has already, whose join row an attach then adds again: for a
    /// join table without a unique index on the two keys, whose rows record each time.
    pub fn allow_duplicates(mut self) -> Self {
        self.modal.allow_duplicates = true;
        self
    }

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
    /// one, or when it takes another user than `U`, which [`has_replaced_write`](Self::has_replaced_write)
    /// tells apart.
    pub fn replaced_create<U: 'static>(&self) -> Option<&crate::ReplacedCreate<U>> {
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

    /// Whether the action's picker opens the related resource's table.
    pub fn picks_from_table(&self) -> bool {
        self.modal.pick_from_table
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
    /// (`.../actions/attach/fields/records/options`), as another gives its table's page
    /// (`.../actions/attach/fields/records/table`).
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
                table_select: self.modal.pick_from_table,
                ..schema::Select::default()
            };
            action.schema = Some(vec![select.into()]);
        }
        action
    }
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
/// created through a relation with a join table is attached to the owner. A `#[has_many_through]`
/// relation only reads, so its manager takes this action with a replaced create alone.
#[derive(Debug)]
pub struct CreateAction;

/// Attaches existing records to the owner from a relation manager's header, through the join table of
/// its `#[belongs_to_many]`, `#[morph_to_many]` or `#[morphed_by_many]` relation, for the users whom
/// the related policy's `update` allows on each record. A modal picks them among the related
/// resource's records that the owner has none of yet, searched by the manager's
/// `record_title_attribute` unless [`ManagerModal::search_columns`] says otherwise.
#[derive(Debug)]
pub struct AttachAction;

/// Associates existing records with the owner from a relation manager's header, by setting their
/// foreign key, which the manager names as `foreign_key = Post::user_id`, or the type and the key of
/// their `#[morph_to]` relation, which it names as `morph_to = Comment::commentable`, for the users
/// whom the related policy's `update` allows on each record. A modal picks them among the related
/// resource's records that the owner has none of yet, as [`AttachAction`]'s does.
#[derive(Debug)]
pub struct AssociateAction;

/// Detaches a record from the owner, in a relation manager's rows, after the user confirms, by
/// deleting its row of the relation's join table, for the users whom the related
/// policy's `update` allows. The record itself stays.
#[derive(Debug)]
pub struct DetachAction;

/// Dissociates a record from the owner, in a relation manager's rows, after the user confirms, by
/// clearing its foreign key, or the type and the key of its `#[morph_to]` relation, which must be
/// nullable, for the users whom the related policy's `update` allows. The record itself stays.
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
/// it, the header has `CreateAction`, and the export and the import that the manager configures. The rows'
/// actions are an [`Actions<M>`](crate::action::Actions) and the toolbar's a
/// [`BulkActions<M>`](crate::action::BulkActions), as a resource's are.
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
        self,
        configure: impl FnOnce(ManagerModal<M::Model>) -> ManagerModal<M::Model>,
    ) -> Self {
        let action = A::ACTION;
        let ManagerModal { modal, .. } = configure(ManagerModal {
            modal: Modal::default(),
            model: PhantomData,
        });
        let picks = modal.preload
            || modal.pick_from_table
            || modal.allow_duplicates
            || !modal.search_columns.is_empty()
            || modal.scope.is_some();
        assert!(
            !picks || action != ManagerAction::Create,
            "the action `create` picks no records, so its modal has no `preload`, `pick_from_table`, \
             `search_columns`, `scope`, `query_with` or `allow_duplicates`"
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
        self.push(action, modal)
    }

    /// Adds the export that the manager's `fn export` configures, whose dialog writes the owner's related records to a
    /// file.
    ///
    /// # Panics
    ///
    /// When the header shows the export already.
    pub fn add_export(self) -> Self {
        self.push(ManagerAction::Export, Modal::default())
    }

    /// Adds the import that the manager's `fn import` configures, whose dialog writes the owner's related records from a
    /// CSV file.
    ///
    /// # Panics
    ///
    /// When the header shows the import already.
    pub fn add_import(self) -> Self {
        self.push(ManagerAction::Import, Modal::default())
    }

    fn push(mut self, action: ManagerAction, modal: Modal) -> Self {
        assert!(!self.contains(action), "the action `{}` is added twice", action.name());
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

/// The prop of the edit and View pages that holds the table of the manager of `relation`, such as
/// `relationManager:posts`. Each manager's table is a page prop of its own, so that a partial reload
/// of one replaces it whole rather than merging into the others.
pub(crate) fn prop_name(relation: &str) -> String {
    format!("relationManager:{relation}")
}

/// The query string of a table under `namespace` in `query`, as a table's own: a relation manager's
/// `posts[page]=2&posts[filter][status][]=draft` is `page=2&filter[status][]=draft` under `posts`.
/// Every other key is left out.
pub(crate) fn scoped_query(query: &str, namespace: &str) -> String {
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
    use std::any::TypeId;

    use super::*;
    use crate::resource::{BoxFuture, ErasedRecord, TableQuery};
    use crate::table::FilterValue;

    #[test]
    fn a_namespaced_query_reads_as_the_table_s_own() {
        let query = "posts%5Bsearch%5D=ann&posts[sort]=-title&posts[page]=2&posts[filter][status][]=draft\
                     &posts[filter][status][]=review&posts[filter][mine]=1&search=other&tags[page]=3&posts=x";
        assert_eq!(
            scoped_query(query, "posts"),
            "search=ann&sort=-title&page=2&filter%5Bstatus%5D%5B%5D=draft&filter%5Bstatus%5D%5B%5D=review&filter%5Bmine%5D=1"
        );
        let table = TableQuery::parse(&scoped_query(query, "posts"));
        assert_eq!(table.search.as_deref(), Some("ann"));
        assert_eq!(crate::table::sort_param(&table.sort), "-title");
        assert_eq!(table.page, Some(2));
        assert_eq!(table.filters["status"], ["draft", "review"].into());
        assert_eq!(table.filters["mine"], FilterValue::One("1".into()));
        assert_eq!(TableQuery::parse(&scoped_query(query, "tags")).page, Some(3));
        assert_eq!(
            TableQuery::parse(&scoped_query(query, "comments")),
            TableQuery::default()
        );

        let cursors = "cursor=outer&posts[cursor]=inner";
        assert_eq!(
            TableQuery::parse(&scoped_query(cursors, "posts")).cursor.as_deref(),
            Some("inner")
        );
        assert_eq!(TableQuery::parse(&scoped_query(cursors, "tags")).cursor, None);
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

    struct ExportTag;

    impl crate::action::ActionName for ExportTag {
        const NAME: &'static str = "export-tag";
    }

    impl crate::action::Action for ExportTag {
        type Model = Tag;
        type User = ();
        type Input = ();

        fn definition(definition: crate::action::ActionDefinition<Tag>) -> crate::action::ActionDefinition<Tag> {
            definition.downloads()
        }

        async fn authorize(_: &(), _: &Tag) -> laravel::Result<laravel::auth::Access> {
            Ok(laravel::auth::Access::allow())
        }

        async fn handle(_: &mut Tag, _: &(), _: ()) -> laravel::Result<crate::ActionResult> {
            Ok(crate::ActionResult::none())
        }
    }

    #[derive(Default)]
    struct Manager<const N: usize>;

    impl<const N: usize> ManagesRelation<()> for Manager<N> {
        fn relationship(&self) -> &'static str {
            ["posts", "reviews", "tags"][N]
        }

        fn owner_model(&self) -> TypeId {
            TypeId::of::<Tag>()
        }

        fn related_model(&self) -> ModelType {
            ModelType::of::<Tag>()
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

        fn prune_imported_rows<'a>(&'a self, _: &'a [String]) -> BoxFuture<'a, ()> {
            Box::pin(async { Ok(()) })
        }

        fn bind<'a>(
            &'a self,
            _: &ErasedRecord<'_>,
            _: RelatedResource<'a, ()>,
        ) -> laravel::Result<Box<dyn BoundRelation<()> + 'a>> {
            Err(laravel::abort(500))
        }
    }

    impl<const N: usize> OwnedBy<Tag> for Manager<N> {
        type Related = Tag;
        const RELATIONSHIP: &'static str = ["posts", "reviews", "tags"][N];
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
    fn a_manager_hidden_on_one_page_shows_on_the_other() {
        let managers = RelationManagers::<Tags>::new()
            .add_with::<Manager<0>>(|manager| manager.hidden_on(Operation::Edit))
            .add::<Manager<1>>()
            .into_vec();
        assert!(!managers[0].is_shown_on(Operation::Edit) && managers[0].is_shown_on(Operation::View));
        assert!(managers[1].is_shown_on(Operation::Edit) && managers[1].is_shown_on(Operation::View));
    }

    #[test]
    fn a_manager_leaves_the_built_in_writes_out_of_the_view_page_until_it_is_told_not_to() {
        let managers = RelationManagers::<Tags>::new()
            .add::<Manager<0>>()
            .add_with::<Manager<1>>(RelationManager::without_read_only)
            .into_vec();
        assert!(managers[0].is_read_only_on(Operation::View) && !managers[0].is_read_only_on(Operation::Edit));
        assert!(!managers[1].is_read_only_on(Operation::View));
        let action = |name: &str| {
            schema::ActionItem::from(schema::Action {
                name: name.into(),
                ..Default::default()
            })
        };
        let group = |names: &[&str]| {
            schema::ActionItem::Group(schema::ActionGroup {
                group: names.iter().map(|name| action(name)).collect(),
                ..Default::default()
            })
        };
        assert_eq!(
            without_writes(vec![
                group(&["view", "publish", "delete"]),
                group(&["edit", "replicate"]),
                action("restore")
            ]),
            [group(&["view", "publish"])]
        );
    }

    #[test]
    #[should_panic(expected = "a relation manager shows on a record's edit and View pages alone")]
    fn a_manager_hidden_on_the_create_page_hides_nothing() {
        let _ = RelationManagers::<Tags>::new().add_with::<Manager<0>>(|manager| manager.hidden_on(Operation::Create));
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
            .add_with::<AttachAction>(|attach| {
                attach
                    .preload()
                    .pick_from_table()
                    .search_columns([Handle])
                    .search_columns([Name])
            });
        let actions: Vec<ManagerAction> = header.iter().map(HeaderAction::action).collect();
        assert_eq!(actions, [ManagerAction::Create, ManagerAction::Attach]);
        let create = header.iter().next().unwrap().to_schema("tag", "tags", Some("name"));
        assert_eq!(create.label, "New tag");
        assert!(create.slide_over);
        assert_eq!(create.modal_width, Some(Width::ThreeExtraLarge));
        let attach = header.iter().nth(1).unwrap();
        let schema = attach.to_schema("tag", "tags", Some("name"));
        assert_eq!(schema.label, "Add existing");
        let picker = serde_json::to_value(&schema.schema.as_ref().unwrap()[0]).unwrap();
        assert_eq!(picker["relationship"]["preload"], true);
        assert_eq!(picker["tableSelect"], true);
        let options = attach.record_options("name", Some("rust"));
        assert_eq!(options.search_columns(), ["handle", "name"]);
        assert_eq!((options.title(), options.search()), ("name", Some("rust")));
        assert!(!attach.allows_duplicates());
        let transfers = HeaderActions::<Tags>::new().add_import().add_export();
        let names: Vec<_> = transfers
            .iter()
            .map(|entry| entry.to_schema("tag", "tags", None).name)
            .collect();
        assert_eq!(names, ["import", "export"]);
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
        use crate::action::{Actions, AttachAction, BulkActions, DetachAction, DissociateBulkAction};
        use crate::resource::engine::managers::link_problems;

        let header = HeaderActions::<Tags>::new().add::<AttachAction>();
        let rows = Actions::<Tags>::new().add::<DetachAction>().into();
        let toolbar = BulkActions::<Tags>::new().add::<DissociateBulkAction>().into();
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

    #[test]
    fn a_copy_in_a_managers_rows_keeps_the_panel_from_booting() {
        use crate::action::{ActionGroup, Actions, BulkActions, ReplicateAction};
        use crate::resource::engine::managers::link_problems;

        let rows = Actions::<Tags>::new()
            .group(ActionGroup::new().add::<ReplicateAction>())
            .into();
        assert_eq!(
            link_problems(
                "TagsManager",
                &HeaderActions::<Tags>::new(),
                &rows,
                &BulkActions::<Tags>::new().into(),
                &[]
            ),
            [
                "TagsManager's `record_actions` shows `ReplicateAction`, which copies a record through its resource's \
                 create: show it on the related resource's own pages"
            ]
        );
    }

    #[test]
    fn a_download_in_a_managers_rows_keeps_the_panel_from_booting() {
        use crate::action::{Actions, BulkActions};
        use crate::resource::engine::managers::link_problems;

        let rows = Actions::<Tags>::new().add::<ExportTag>().into();
        assert_eq!(
            link_problems(
                "TagsManager",
                &HeaderActions::<Tags>::new(),
                &rows,
                &BulkActions::<Tags>::new().into(),
                &[]
            ),
            [
                "TagsManager's action `export-tag` downloads a file, which a relation manager's can't: show it on the \
                 related resource's own pages"
            ]
        );
    }
}
