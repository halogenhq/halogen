//! Relation managers: tables of a record's related records under its edit and View pages, each in
//! a tab, as Filament's are.
//!
//! A relation manager is an `impl` block under `#[halogen::relation_manager]`, with `form` and
//! `table` functions typed by the related model, as a resource's are:
//!
//! ```ignore
//! #[halogen::relation_manager(relationship = User::posts, record_title_attribute = Post::title)]
//! impl PostsRelationManager {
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
use std::fmt;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::str::Str;
use serde::Serialize;

use crate::action::{DeleteAction, EditAction};
use crate::resource::{BoxFuture, ModelResource, Resource};
use crate::schema::{self, ActionItem, BuiltinActionName, Color, Icon, SelectOption};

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

    /// The tab's label, which defaults to the relation's name in title case, such as "Posts".
    fn label(&self) -> &str;

    /// The tab's icon.
    fn icon(&self) -> Option<Icon>;

    /// The manager of `owner`'s related records, which `related`, the related model's resource,
    /// scopes and authorizes. `owner` is the owner's record, which its resource found and authorized
    /// (see [`Resource::owner`]). A record of another model is a `500`.
    fn bind<'a>(
        &'a self,
        owner: Owner,
        related: &'a dyn Resource<U>,
    ) -> laravel::Result<Box<dyn BoundRelation<U> + 'a>>;
}

/// A relation manager bound to its owner record: a [`Resource`] of the owner's related records,
/// whose writes keep them related, and which links records to the owner and unlinks them.
pub trait BoundRelation<U>: Resource<U> {
    /// The table's header actions that `user` may run: `CreateAction` when the related resource lets
    /// them create, and `AttachAction` and `AssociateAction` when it lets them list its records.
    fn header_actions_for<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Vec<ActionItem>>;

    /// Runs the header action named `action`, `attach` or `associate`, on the records whose keys are
    /// `keys`: each must be one that [`linkable`](Self::linkable) offers. An action that the manager
    /// doesn't have is a `404`, one the user may not run a `403`, and a record it can't link a `422`.
    fn link<'a>(
        &'a self,
        user: &'a U,
        action: &'a str,
        keys: &'a [String],
        database_transactions: bool,
    ) -> BoxFuture<'a, ()>;

    /// The records that the header action named `action` may link, at most
    /// [`OPTIONS_LIMIT`](crate::form::OPTIONS_LIMIT) of them: those of the related resource's query
    /// scope that the owner isn't related to yet, whose title contains `search`, labelled by it.
    fn linkable<'a>(
        &'a self,
        user: &'a U,
        action: &'a str,
        search: Option<&'a str>,
    ) -> BoxFuture<'a, Vec<SelectOption>>;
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

/// An owner record, with its type erased, which [`Resource::owner`] finds and
/// [`ManagesRelation::bind`] binds a manager to.
pub struct Owner(Box<dyn Any + Send + Sync>);

impl Owner {
    /// The owner record `record`.
    pub fn new<M: Send + Sync + 'static>(record: M) -> Self {
        Self(Box::new(record))
    }

    /// The record, with its type erased.
    pub(crate) fn record(&self) -> &(dyn Any + Send + Sync) {
        &*self.0
    }

    /// The record, as the model `M`. A record of another model is a `500`.
    pub fn downcast<M: 'static>(self) -> laravel::Result<M> {
        self.0.downcast().map(|record| *record).map_err(|_| laravel::abort(500))
    }
}

/// A query of a resource's model, with its type erased, which [`Resource::scope`] narrows to the
/// resource's query scope.
pub struct ModelQuery(Box<dyn Any + Send>);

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
/// relation's name, its label and its icon.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RelationManagerTab {
    /// The relation's name, which is also the tab's key.
    pub name: String,
    /// The tab's text.
    pub label: String,
    /// The icon before the tab's text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
}

/// A relation manager as its owner's resource lists it, with whether its table loads with the page.
pub struct RelationManager<U> {
    manager: Arc<dyn ManagesRelation<U>>,
    eager: bool,
}

impl<U> RelationManager<U> {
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
}

impl<U> Clone for RelationManager<U> {
    fn clone(&self) -> Self {
        Self {
            manager: Arc::clone(&self.manager),
            eager: self.eager,
        }
    }
}

/// The relation managers of the resource `R`'s edit and View pages, in the order of their tabs,
/// which its `fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self>`
/// lists.
pub struct RelationManagers<R: ModelResource> {
    managers: Vec<RelationManager<R::User>>,
    resource: PhantomData<fn() -> R>,
}

impl<R: ModelResource> RelationManagers<R> {
    /// No relation managers.
    pub fn new() -> Self {
        Self {
            managers: Vec::new(),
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
    pub fn add_with<M>(mut self, configure: impl FnOnce(RelationManager<R::User>) -> RelationManager<R::User>) -> Self
    where
        M: ManagesRelation<R::User> + OwnedBy<R::Model> + Default,
    {
        let manager = configure(RelationManager {
            manager: Arc::new(M::default()),
            eager: false,
        });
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
        self.managers
    }
}

impl<R: ModelResource> Default for RelationManagers<R> {
    fn default() -> Self {
        Self::new()
    }
}

/// One of a relation manager's built-in actions, which its table shows in the panel's own words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManagerAction {
    /// Creates a related record in a modal of the manager's form, with the owner's key filled in.
    Create,
    /// Links existing records to the owner, through a `#[belongs_to_many]` relation's join table.
    Attach,
    /// Links existing records to the owner, by setting their foreign key.
    Associate,
    /// Edits the record in a modal of the manager's form, under the related policy's `update`.
    Edit,
    /// Deletes the record, under the related policy's `delete`.
    Delete,
    /// Unlinks the record from the owner, deleting its row of the join table.
    Detach,
    /// Unlinks the record from the owner, by clearing its foreign key.
    Dissociate,
}

impl ManagerAction {
    /// The action's name, as the schema writes it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Create => BuiltinActionName::Create.as_str(),
            Self::Attach => BuiltinActionName::Attach.as_str(),
            Self::Associate => BuiltinActionName::Associate.as_str(),
            Self::Edit => BuiltinActionName::Edit.as_str(),
            Self::Delete => BuiltinActionName::Delete.as_str(),
            Self::Detach => BuiltinActionName::Detach.as_str(),
            Self::Dissociate => BuiltinActionName::Dissociate.as_str(),
        }
    }

    /// The action's schema. The renderer labels a built-in action in the panel's own words; the label
    /// here is its English one.
    pub fn to_schema(self) -> schema::Action {
        let (label, icon, color, requires_confirmation) = match self {
            Self::Create => ("New", Icon::Plus, None, false),
            Self::Attach => ("Attach", Icon::Link, None, false),
            Self::Associate => ("Associate", Icon::Link, None, false),
            Self::Edit => ("Edit", Icon::Pencil, None, false),
            Self::Delete => ("Delete", Icon::Trash, Some(Color::Danger), true),
            Self::Detach => ("Detach", Icon::LinkOff, Some(Color::Danger), true),
            Self::Dissociate => ("Dissociate", Icon::LinkOff, Some(Color::Danger), true),
        };
        schema::Action {
            name: self.name().to_owned(),
            label: label.to_owned(),
            icon: Some(icon),
            color,
            requires_confirmation,
            ..schema::Action::default()
        }
    }

    /// A header action's schema, with the modal that `AttachAction` and `AssociateAction` open: a
    /// select of the records to link, labelled `records` and searched by their `title` attribute,
    /// whose options the action's own endpoint gives (`.../actions/attach/fields/records/options`).
    pub fn to_header_schema(self, records: &str, title: Option<&str>) -> schema::Action {
        let mut action = self.to_schema();
        if let (Self::Attach | Self::Associate, Some(title)) = (self, title) {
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

/// An action of a relation manager's table header: [`CreateAction`],
/// [`AttachAction`] or [`AssociateAction`].
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't an action of a relation manager's header",
    label = "not a header action",
    note = "a relation manager's header takes `CreateAction`, `AttachAction` and `AssociateAction`"
)]
pub trait ManagerHeaderAction {
    /// The header action it adds.
    const ACTION: ManagerAction;
}

/// An action of a relation manager's rows: [`EditAction`],
/// [`DeleteAction`], [`DetachAction`] or
/// [`DissociateAction`].
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't an action of a relation manager's rows",
    label = "not a row action",
    note = "a relation manager's rows take `EditAction`, `DeleteAction`, `DetachAction` and `DissociateAction`"
)]
pub trait ManagerRecordAction {
    /// The row action it adds.
    const ACTION: ManagerAction;
}

/// Creates a related record from a relation manager's header, in a modal of the manager's form, with
/// the owner's key filled in, for the users whom the related policy's `create` allows. A record
/// created through a `#[belongs_to_many]` relation is attached to the owner.
pub struct CreateAction;

/// Attaches existing records to the owner from a relation manager's header, through its
/// `#[belongs_to_many]` relation's join table, for the users whom the related policy's `update`
/// allows on each record. A modal searches the related resource's records that the owner has none of
/// yet, by the manager's `record_title_attribute`.
pub struct AttachAction;

/// Detaches a record from the owner, after the user confirms, by deleting its row of the
/// `#[belongs_to_many]` relation's join table, for the users whom the related policy's `update`
/// allows. The record itself stays.
pub struct DetachAction;

/// Associates existing records with the owner from a relation manager's header, by setting their
/// foreign key, which the manager names as `foreign_key = Post::user_id`, for the users whom the
/// related policy's `update` allows on each record. A modal searches the related resource's records
/// that the owner has none of yet, by the manager's `record_title_attribute`.
pub struct AssociateAction;

/// Dissociates a record from the owner, after the user confirms, by clearing its foreign key, which
/// must be nullable, for the users whom the related policy's `update` allows. The record itself stays.
pub struct DissociateAction;

macro_rules! manager_actions {
    ($($trait:ident for $action:ty => $variant:ident;)*) => {
        $(impl $trait for $action {
            const ACTION: ManagerAction = ManagerAction::$variant;
        })*
    };
}

manager_actions! {
    ManagerHeaderAction for CreateAction => Create;
    ManagerHeaderAction for AttachAction => Attach;
    ManagerHeaderAction for AssociateAction => Associate;
    ManagerRecordAction for EditAction => Edit;
    ManagerRecordAction for DeleteAction => Delete;
    ManagerRecordAction for DetachAction => Detach;
    ManagerRecordAction for DissociateAction => Dissociate;
}

/// The actions of the table header of the relation manager `M`, which its
/// `fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self>` lists, as
/// `actions.add::<CreateAction>().add::<AttachAction>()`, in the shape of every action list. Without
/// it, the header has `CreateAction`.
pub struct HeaderActions<M>(Vec<ManagerAction>, PhantomData<fn() -> M>);

impl<M> HeaderActions<M> {
    /// No header actions.
    pub fn new() -> Self {
        Self(Vec::new(), PhantomData)
    }

    /// Adds the action `A`.
    ///
    /// # Panics
    ///
    /// When the header has it already.
    pub fn add<A: ManagerHeaderAction>(mut self) -> Self {
        add(&mut self.0, A::ACTION);
        self
    }

    /// Whether the header offers `action`.
    pub fn contains(&self, action: ManagerAction) -> bool {
        self.0.contains(&action)
    }

    /// The header's actions, in order.
    pub fn iter(&self) -> impl Iterator<Item = ManagerAction> + '_ {
        self.0.iter().copied()
    }
}

/// The actions of the rows of the relation manager `M`, which its
/// `fn record_actions(actions: RecordActions<Self>) -> RecordActions<Self>` lists, as
/// `actions.add::<EditAction>().add::<DetachAction>()`. Without it, the rows have `EditAction` and
/// `DeleteAction`.
pub struct RecordActions<M>(Vec<ManagerAction>, PhantomData<fn() -> M>);

impl<M> RecordActions<M> {
    /// No row actions.
    pub fn new() -> Self {
        Self(Vec::new(), PhantomData)
    }

    /// Adds the action `A`.
    ///
    /// # Panics
    ///
    /// When the rows have it already.
    pub fn add<A: ManagerRecordAction>(mut self) -> Self {
        add(&mut self.0, A::ACTION);
        self
    }

    /// Whether each row offers `action`.
    pub fn contains(&self, action: ManagerAction) -> bool {
        self.0.contains(&action)
    }

    /// The rows' actions, in order.
    pub fn iter(&self) -> impl Iterator<Item = ManagerAction> + '_ {
        self.0.iter().copied()
    }

    /// The actions as the table's `recordActions`.
    pub fn to_schema(&self) -> Vec<ActionItem> {
        self.0.iter().map(|action| action.to_schema().into()).collect()
    }

    /// The action named `name`. Any other name is a `404`.
    pub fn find(&self, name: &str) -> laravel::Result<ManagerAction> {
        self.iter()
            .find(|action| action.name() == name)
            .ok_or_else(|| laravel::abort(404))
    }
}

macro_rules! action_list {
    ($($list:ident),*) => {
        $(
            impl<M> Default for $list<M> {
                fn default() -> Self {
                    Self::new()
                }
            }

            impl<M> Clone for $list<M> {
                fn clone(&self) -> Self {
                    Self(self.0.clone(), PhantomData)
                }
            }

            impl<M> fmt::Debug for $list<M> {
                fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                    formatter.debug_tuple(stringify!($list)).field(&self.0).finish()
                }
            }
        )*
    };
}

action_list!(HeaderActions, RecordActions);

fn add(actions: &mut Vec<ManagerAction>, action: ManagerAction) {
    assert!(
        !actions.contains(&action),
        "the action `{}` is added twice",
        action.name()
    );
    actions.push(action);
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
        assert_eq!(table.sort.as_deref(), Some("title"));
        assert!(table.descending);
        assert_eq!(table.page, Some(2));
        assert_eq!(table.filters["status"], ["draft", "review"].into());
        assert_eq!(table.filters["mine"], FilterValue::One("1".into()));
        assert_eq!(TableQuery::parse_in(query, "tags").page, Some(3));
        assert_eq!(TableQuery::parse_in(query, "comments"), TableQuery::default());

        let cursors = "cursor=outer&posts[cursor]=inner";
        assert_eq!(TableQuery::parse_in(cursors, "posts").cursor.as_deref(), Some("inner"));
        assert_eq!(TableQuery::parse_in(cursors, "tags").cursor, None);
    }

    #[test]
    fn a_manager_lists_each_action_once() {
        use crate::action::{AttachAction, CreateAction, DetachAction, EditAction};

        let header = HeaderActions::<()>::new().add::<CreateAction>().add::<AttachAction>();
        assert_eq!(
            header.iter().collect::<Vec<_>>(),
            [ManagerAction::Create, ManagerAction::Attach]
        );
        let rows = RecordActions::<()>::new().add::<EditAction>().add::<DetachAction>();
        assert_eq!(rows.find("detach").unwrap(), ManagerAction::Detach);
        assert_eq!(rows.find("delete").unwrap_err().status(), 404);
        let names: Vec<String> = rows
            .to_schema()
            .into_iter()
            .map(|item| match item {
                ActionItem::Action(action) => action.name,
                ActionItem::Group(_) => unreachable!(),
            })
            .collect();
        assert_eq!(names, ["edit", "detach"]);
    }

    #[test]
    #[should_panic(expected = "the action `attach` is added twice")]
    fn an_action_is_added_once() {
        use crate::action::AttachAction;

        HeaderActions::<()>::new().add::<AttachAction>().add::<AttachAction>();
    }
}
