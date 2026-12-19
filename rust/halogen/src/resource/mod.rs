mod additions;
mod answer;
pub(crate) mod attributes;
mod capabilities;
mod configuration;
pub(crate) mod decisions;
mod declared;
pub(crate) mod engine;
mod exposure;
mod lens;
pub(crate) mod pages;
mod record;
pub(crate) mod select_table;
pub(crate) mod withheld;
mod write;
pub(crate) mod writes;

use crate::events::FieldChange;
use std::any::{TypeId, type_name};
use std::collections::BTreeMap;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use laravel::auth::{Ability, Access};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub(crate) use self::additions::{BoxResourcesWith, add as add_to_resources};
pub use self::additions::{ColumnValues, PanelColumn, PanelFilter, PanelFilters, ResourceAdditions};
pub(crate) use self::answer::{Asker, DeclarationId, PageAnswer, PageForm};
pub use self::answer::{Revisions, SchemaAnswer, TableActionsAccess, TableAnswer, UserTable};
#[cfg(feature = "dev-mcp")]
pub use self::capabilities::ResourceDevelopment;
pub(crate) use self::capabilities::Sealed;
pub use self::capabilities::{
    Resource, ResourceActions, ResourceActivityLog, ResourceAuthorization, ResourceCapabilities, ResourceDiscussions,
    ResourceExports, ResourceGlobalSearch, ResourceIdentity, ResourceImports, ResourceNavigation, ResourceReads,
    ResourceSchema, ResourceTenancy, ResourceWrites, RunsOn,
};
pub(crate) use self::configuration::bind_registration;
pub use self::configuration::{ResourceConfiguration, configured_labels, registration_slug};
use self::decisions::ReadRecord;
pub use self::declared::{
    Declared, DeclaredResource, Missing, NavigationFacts, OptionalMethod, OptionalMethods, Policy, RecordMethod,
    RecordPages, Related, ResourceFacts, ResourceParts, TypedResource, UserMethod,
};
pub use self::engine::finders::reaches_nothing;
use self::engine::query::AnyQuery;
pub use self::engine::query::ModelQuery;
use self::engine::viewer::ErasedUser;
pub use self::exposure::Exposure;
pub(crate) use self::exposure::{ActionInput, ActionToolSpec, InputMapping, Representation};
pub(crate) use self::lens::{LENSES, lens_items, lens_path};
pub use self::lens::{Lens, LensSpec, build_lenses};
pub use self::record::{ErasedRecord, RecordFn};
pub use self::write::Write;
pub(crate) use self::write::WriteKind;
use crate::Notification;
use crate::ResourcePage;
use crate::action::ActionBadges;
use crate::entries::InfolistAccess;
use crate::form::{FieldAccess, FormData, FormSpec};
use crate::hash::content_hash;
use crate::i18n::Label;
use crate::relation_manager::scoped_query;
use crate::schema;
use crate::schema::names;
use crate::schema::props::{ColumnSummaries, RecordGroup, SortLevel};
use crate::table::{FilterValue, LazyStates, MAX_FILTER_VALUES, read_filter_key};

/// The boxed future that the methods of a resource's capabilities return, of a `laravel::Result<T>`.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = laravel::Result<T>> + Send + 'a>>;

/// A nested resource's parent record, which [`ResourceCapabilities::nest`] binds the resource to.
pub struct ParentRecord {
    /// The parent record, which its resource found in the user's query scope and authorized.
    pub record: ErasedRecord<'static>,
    /// The path of the parent record's pages under the panel, such as `meetups/12`.
    pub path: String,
    /// The breadcrumbs above the nested resource's pages: the parent's list and the parent record.
    pub breadcrumbs: Vec<schema::Breadcrumb>,
}

impl std::fmt::Debug for ParentRecord {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ParentRecord")
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}

const NESTED_PARENT: &str = "halogen.nested_parent.";

const NESTED_PATH: &str = "halogen.nested_path.";

// The URLs of its records' pages name that record, and its writes are heard where its list listens.
pub(crate) fn bind_parent(slug: &str, key: &str, path: &str) {
    laravel::context::add_hidden(&format!("{NESTED_PARENT}{slug}"), key);
    laravel::context::add_hidden(&format!("{NESTED_PATH}{slug}"), path);
}

/// The path of the resource at `slug` in the current request, which its write events name: a nested
/// resource's under the parent record that binds it, as `meetups/12/agenda-items`, and `slug` itself
/// otherwise.
pub fn bound_slug(slug: &str) -> String {
    laravel::context::Context::current()
        .and_then(|_| laravel::context::get_hidden(&format!("{NESTED_PATH}{slug}")))
        .unwrap_or_else(|| slug.to_owned())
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

// A relationship's `modify_query`, with the types that it takes.
#[derive(Clone)]
struct ModifyQuery {
    query_type: &'static str,
    user_type: &'static str,
    run: Arc<ModifyFn>,
}

type ModifyFn = dyn Fn(AnyQuery, ErasedUser<'_>) -> Option<AnyQuery> + Send + Sync;

// A narrowing's closure over the query of its resource's model.
pub(crate) type Narrow = Box<dyn Fn(ModelQuery) -> ModelQuery + Send + Sync>;

/// Which records of a related model a relationship offers as its options, and how it labels them,
/// which [`ResourceReads::record_options`] reads from the related model's resource: the records of its
/// query scope, narrowed by the relationship's `modify_query`, whose search columns contain the
/// search, without the record being edited when the relationship ignores it, ordered by the title
/// column and then the key, a page of `limit` at a time, and labelled by the title or by the
/// relationship's `option_label`.
#[derive(Clone)]
pub struct RecordOptions {
    title: &'static str,
    search_columns: Vec<&'static str>,
    modify_query: Option<ModifyQuery>,
    option_label: Option<RecordFn<String>>,
    option_description: Option<RecordFn<Option<String>>>,
    option_image: Option<RecordFn<Option<String>>>,
    parent: Option<&'static str>,
    create_option_form: bool,
    create_form: Option<Arc<FormSpec>>,
    edit_option_form: bool,
    table_select: bool,
    ignore_record: bool,
    search: Option<String>,
    except: Option<String>,
    limit: u64,
    page: u64,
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
            create_form: None,
            edit_option_form: false,
            table_select: false,
            ignore_record: false,
            search: None,
            except: None,
            limit,
            page: 1,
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
        if self.search_columns.is_empty() {
            std::slice::from_ref(&self.title)
        } else {
            &self.search_columns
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

    /// The most records to read, which is a page's size.
    pub fn limit(&self) -> u64 {
        self.limit
    }

    /// The page of records to read, from 1.
    pub fn page(&self) -> u64 {
        self.page
    }

    // `query`, a query of the related model, as the relationship's `modify_query` narrows it for `user`.
    pub(crate) fn modify_query(&self, query: ModelQuery, user: ErasedUser<'_>) -> laravel::Result<ModelQuery> {
        let Some(modify) = &self.modify_query else {
            return Ok(query);
        };
        let given = query.type_name();
        query.through(&|query| (modify.run)(query, user)).ok_or_else(|| {
            laravel::Error::msg(format!(
                "a relationship's `modify_query` takes a `{}` and a `{}`, its related model's query and the panel's \
                 user, not a `{given}` and a `{}`",
                modify.query_type,
                modify.user_type,
                user.type_name(),
            ))
        })
    }

    pub(crate) fn modifies_query(&self) -> bool {
        self.modify_query.is_some()
    }

    // The option of `record`, a related record, whose JSON is `json` and whose key column is `key`: its key, as text,
    // its label, the description and the image that the relationship gives it, and, in a tree, the key of its parent.
    pub(crate) fn option(&self, record: &ErasedRecord<'_>, json: &Value, key: &str) -> schema::SelectOption {
        let mut option = crate::form::option_of(json, key, self.title);
        if let Some(label) = &self.option_label {
            option.label = label.call(record);
        }
        option.description = self
            .option_description
            .as_ref()
            .and_then(|describe| describe.call(record));
        option.image = self.option_image.as_ref().and_then(|image| image.call(record));
        option.parent = self.parent.and_then(|parent| crate::table::option_text(&json[parent]));
        option
    }

    pub(crate) fn set_search_columns(&mut self, columns: impl IntoIterator<Item = &'static str>) {
        self.search_columns.extend(columns);
    }

    pub(crate) fn set_modify_query<Q, U, F>(&mut self, modify: F)
    where
        Q: Send + 'static,
        U: Send + Sync + 'static,
        F: Fn(Q, &U) -> Q + Send + Sync + 'static,
    {
        self.modify_query = Some(ModifyQuery {
            query_type: type_name::<Q>(),
            user_type: type_name::<U>(),
            run: Arc::new(move |query, user| {
                let user = user.downcast_ref::<U>()?;
                Some(Box::new(modify(*query.downcast::<Q>().ok()?, user)))
            }),
        });
    }

    pub(crate) fn set_option_label<R: 'static>(&mut self, label: impl Fn(&R) -> String + Send + Sync + 'static) {
        self.option_label = Some(RecordFn::new(label));
    }

    pub(crate) fn set_option_description<R: 'static>(
        &mut self,
        describe: impl Fn(&R) -> Option<String> + Send + Sync + 'static,
    ) {
        self.option_description = Some(RecordFn::new(describe));
    }

    pub(crate) fn set_option_image<R: 'static>(
        &mut self,
        image: impl Fn(&R) -> Option<String> + Send + Sync + 'static,
    ) {
        self.option_image = Some(RecordFn::new(image));
    }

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

    pub(crate) fn create_form(&self) -> Option<Arc<FormSpec>> {
        self.create_form.clone()
    }

    pub(crate) fn set_create_form(&mut self, form: FormSpec) {
        self.create_option_form = true;
        self.create_form = Some(Arc::new(form));
    }

    pub(crate) fn set_edit_option_form(&mut self) {
        self.edit_option_form = true;
    }

    /// Whether the relationship's select lets the user choose from the table of the related model's
    /// resource in a modal.
    pub fn has_table_select(&self) -> bool {
        self.table_select
    }

    pub(crate) fn set_table_select(&mut self) {
        self.table_select = true;
    }

    pub(crate) fn opens_option_form(&self) -> bool {
        self.create_option_form || self.edit_option_form
    }

    pub(crate) fn opens_modals(&self) -> bool {
        self.opens_option_form() || self.table_select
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

    pub(crate) fn set_page(&mut self, page: u64) {
        self.page = page.max(1);
    }

    pub(crate) fn of_model<R: 'static>(mut self) -> Self {
        self.model = Some(TypeId::of::<R>());
        self
    }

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
            .field("create_form", &self.create_form.is_some())
            .field("edit_option_form", &self.edit_option_form)
            .field("table_select", &self.table_select)
            .field("ignore_record", &self.ignore_record)
            .field("search", &self.search)
            .field("except", &self.except)
            .field("limit", &self.limit)
            .field("page", &self.page)
            .finish_non_exhaustive()
    }
}

/// The table's actions as one user sees them, which [`ResourceSchema::table_actions_for`] returns.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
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

/// A page's header as one user sees it: the list's or the create page's, which
/// [`ResourceSchema::page_header_for`] returns, or a schema, custom or dashboard page's.
#[derive(Debug, Clone, Default)]
pub struct PageHeader {
    /// The actions in the header, with their modals as the user may see them.
    pub actions: Vec<schema::ActionItem>,
    /// What each action that the page shows is for the user, by name. The page doesn't show one
    /// without a state.
    pub states: BTreeMap<String, schema::RecordActionState>,
    /// The badges that those actions read for the user, which the page loads after it shows.
    pub badges: ActionBadges,
}

/// The actions in the header of each page of a resource as declared, which
/// [`ResourceSchema::page_headers`] returns.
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

    /// The URL of `page` in the request's panel, where the built-in actions redirect: the list, the
    /// create page, or a record's edit or View page.
    fn page_url(page: ResourcePage<'_, Self::Model>) -> laravel::Result<String>;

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

/// What a policy lets a user do with a resource's records as a whole, which [`ResourceAuthorization::can`] asks:
/// the policy's `view_any` and `create`, and its optional `export` and `import`, `pub fn export(user: &User)`
/// and `pub fn import(user: &User)`, which return what `view_any` returns; without one of those, the ability
/// takes its default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceAbility {
    /// List the records: the policy's `view_any`.
    ViewAny,
    /// Create a record: the policy's `create`.
    Create,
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
            `pub fn update(user: &User, record: &Post)` and `pub fn delete(user: &User, record: &Post)`, and for its \
            View page `pub fn view(user: &User, record: &Post)`, which `update` stands for when it lacks one",
    note = "a resource with `soft_deletes` also has `pub fn restore(user: &User, record: &Post)` and \
            `pub fn force_delete(user: &User, record: &Post)`",
    note = "a resource whose table is `reorderable` also has `pub fn reorder(user: &User)`",
    note = "each returns `bool`, `Access`, or a `laravel::Result` of either, and may be `async`"
)]
pub trait ResourcePolicy: sealed::Sealed {}

mod sealed {
    pub trait Sealed {}
}

/// What the policy lets a user do to a record, among the abilities that a page shows.
pub type Abilities = Vec<schema::props::RecordAbility>;

// The fixtures' queries are the clauses that the closures add to them.
#[cfg(test)]
impl RecordOptions {
    pub(crate) fn modified<U: std::any::Any + Send + Sync>(&self, user: &U) -> Option<Vec<String>> {
        let modify = self.modify_query.as_ref().expect("the relationship modifies its query");
        let query = (modify.run)(Box::<Vec<String>>::default(), ErasedUser::new(user))?;
        Some(*query.downcast().expect("the closure's query"))
    }
}

/// What a table widget keeps of its resource's list: the records that its query narrows the list's
/// to, within the resource's query scope, and at most how many it reads, on one page without a pager.
/// The list itself narrows nothing, but to reload the rows of some of its records. A relationship
/// select's table keeps the records that the select offers. A client outside the panel's pages reads
/// the list without the columns that its interface keeps out.
#[derive(Default)]
pub struct Narrowing {
    query: Option<Narrow>,
    limit: Option<u64>,
    of_widget: bool,
    lazy_states: LazyStates,
    keys: Option<Vec<String>>,
    withheld: Vec<&'static str>,
    max_per_page: Option<u64>,
    interface: Option<crate::records::Interface>,
    client_summaries: bool,
    choices: Option<Choices>,
}

pub(crate) struct Choices {
    pub(crate) options: RecordOptions,
    // The records that a relation manager may link, as `options` narrow them.
    pub(crate) linkable: Option<ModelQuery>,
}

impl Narrowing {
    pub(crate) fn new(query: Option<Narrow>, limit: Option<u64>) -> Self {
        Self {
            query,
            limit,
            of_widget: true,
            lazy_states: LazyStates::Inline,
            keys: None,
            withheld: Vec::new(),
            max_per_page: None,
            interface: None,
            client_summaries: false,
            choices: None,
        }
    }

    /// Keeps the records that a relationship select offers, as `options` narrow them, whose options the
    /// list then gives beside them.
    pub fn of_choices(options: RecordOptions) -> Self {
        Self {
            lazy_states: LazyStates::Inline,
            choices: Some(Choices {
                options,
                linkable: None,
            }),
            ..Self::default()
        }
    }

    /// Keeps the records of `linkable`, those that a relation manager's Attach or Associate may link,
    /// whose options, as `options` label them, the list then gives beside them.
    pub fn of_linkable(options: RecordOptions, linkable: ModelQuery) -> Self {
        Self {
            lazy_states: LazyStates::Inline,
            choices: Some(Choices {
                options,
                linkable: Some(linkable),
            }),
            ..Self::default()
        }
    }

    pub(crate) fn choices(&self) -> Option<&Choices> {
        self.choices.as_ref()
    }

    pub(crate) fn of_list(lazy_states: LazyStates) -> Self {
        Self {
            lazy_states,
            ..Self::default()
        }
    }

    // Within the resource's query scope and the trash filter's choice, whatever the list's search, other filters and
    // tab.
    pub(crate) fn of_rows(keys: Vec<String>, lazy_states: LazyStates) -> Self {
        Self {
            lazy_states,
            keys: Some(keys),
            ..Self::default()
        }
    }

    pub(crate) fn of_client(
        interface: crate::records::Interface,
        withheld: Vec<&'static str>,
        max_per_page: u64,
    ) -> Self {
        Self {
            withheld,
            max_per_page: Some(max_per_page),
            interface: Some(interface),
            ..Self::default()
        }
    }

    /// Whether page links carry the request's query. HTTP API clients follow the links, while
    /// the panel keeps its own query and MCP carries it in an encrypted cursor.
    pub fn should_keep_query_string(&self) -> bool {
        self.interface == Some(crate::records::Interface::Api)
    }

    /// The page size that the list reads of the table's `size`: at most the client's most.
    pub fn per_page(&self, size: u64) -> u64 {
        self.max_per_page.map_or(size, |most| size.min(most))
    }

    /// The model columns that the list withholds whoever reads it, as
    /// [`Table::withholding`](crate::table::Table::withholding) leaves them out.
    pub fn withheld(&self) -> &[&'static str] {
        &self.withheld
    }

    // `query`, a query of the resource's model, narrowed.
    pub(crate) fn narrow(&self, query: ModelQuery) -> ModelQuery {
        match &self.query {
            Some(narrow) => narrow(query),
            None => query,
        }
    }

    /// At most how many records the list reads, on one page without a pager.
    pub fn limit(&self) -> Option<u64> {
        self.limit
    }

    /// The route keys of the records whose rows the list reads alone, if it reads only those.
    pub fn keys(&self) -> Option<&[String]> {
        self.keys.as_deref()
    }

    pub(crate) fn summarizing(mut self) -> Self {
        self.client_summaries = true;
        self
    }

    /// Whether the list reads the summaries of its page and groups, or for a table widget, of its page and all
    /// its records: a select's table shows none, a client only when it asks for them, a page that asks for the
    /// lazy columns' values alone reads nothing else, and neither does a reload of some rows.
    pub fn should_summarize(&self) -> bool {
        self.choices.is_none()
            && (self.interface.is_none() || self.client_summaries)
            && self.lazy_states != LazyStates::Loaded
            && self.keys.is_none()
    }

    /// Where the list's rows find the values of the table's lazy columns.
    pub fn lazy_states(&self) -> LazyStates {
        self.lazy_states
    }

    /// Whether the list is a table widget's, whose summaries cover all its records with its page's, and
    /// which shows no groups.
    pub fn is_of_widget(&self) -> bool {
        self.of_widget
    }
}

impl fmt::Debug for Narrowing {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Narrowing")
            .field("query", &self.query.is_some())
            .field("limit", &self.limit)
            .field("of_widget", &self.of_widget)
            .field("lazy_states", &self.lazy_states)
            .field("keys", &self.keys)
            .field("withheld", &self.withheld)
            .field("max_per_page", &self.max_per_page)
            .field("interface", &self.interface)
            .field("client_summaries", &self.client_summaries)
            .field("choices", &self.choices.as_ref().map(|choices| &choices.options))
            .finish()
    }
}

/// A page of the list, which [`ResourceReads::index`] returns.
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
    /// The drawings of the icons that the records' cells and record actions name.
    pub record_icon_nodes: schema::IconNodes,
    /// The names of the bulk actions that each record of the page allows, by route key. Only a
    /// record that allows one can be selected.
    pub bulk_actions: BTreeMap<String, Vec<String>>,
    /// The version of each record that a bulk action requiring versions may select, by route key,
    /// which the run of that action sends back.
    pub record_versions: BTreeMap<String, Value>,
    /// The groups of the page's records, in order, when the query groups them, with their
    /// summaries when the table's columns have any.
    pub groups: Option<Vec<RecordGroup>>,
    /// The summaries of the table's columns over the page's records, when they have any and the page is one of
    /// several.
    pub page_summaries: Option<ColumnSummaries>,
    /// The summaries of the table's columns over every record that a table widget's query keeps, when they have
    /// any. A list's page reads them after the page instead.
    pub all_summaries: Option<ColumnSummaries>,
    /// The values of the table's lazy columns, by route key and then by column name, when the list's
    /// page asked for them and the table has lazy columns.
    pub lazy_states: Option<BTreeMap<String, Map<String, Value>>>,
    /// The chips of the custom filters that the query sets, by filter name, as their `indicators`
    /// give them.
    pub filter_indicators: BTreeMap<String, Vec<schema::FilterIndicator>>,
    /// The cursors of the page before and after this one, for a table that loads its pages as the
    /// list scrolls, whose records the list page sends as an infinite scroll prop.
    pub scroll: Option<laravel::inertia::ScrollMetadata>,
    /// Whether the search engine found more records than the list reads of it.
    pub search_capped: bool,
    /// The option of each record of the page, in the page's order, when a relationship select's table
    /// reads the list.
    pub options: Vec<schema::SelectOption>,
}

/// Records with what the View page loads for one, which [`ResourceReads::viewed_records`] returns.
#[derive(Debug)]
pub struct ViewedRecords {
    /// The records, by route key.
    pub records: BTreeMap<String, ErasedRecord<'static>>,
    /// Whether the user may view the records of each relation that the View page's entries show. A
    /// closure that reads another has no answer.
    pub is_complete: bool,
}

/// The record of the edit or View page, which [`ResourceReads::edit_record`] and
/// [`ResourceReads::view_record`] return.
#[derive(Debug, Clone)]
pub struct FormRecord {
    /// The record that `record` projects, with what the policies said of it as it was read, which the
    /// page's relation managers, sub-navigation and heading read too.
    pub model: ReadRecord,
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
    /// The badges that those of them that run on no record read for the user, which the page loads
    /// after it shows.
    pub action_badges: ActionBadges,
    /// Whether the policy lets the user `view` the record, which the previews of its private files
    /// require.
    pub can_view: bool,
    /// The page's form where the record has one of its own, and what the user may do with its fields:
    /// with every field read-only when the resource's `form_locked` or the form's `disabled_when`
    /// locks the edit page's, or with the layouts of its related records as their policies let the
    /// user see them.
    pub locked_form: Option<(schema::Form, FieldAccess)>,
    /// What the user may see of the View page's infolist on the record: the entries that their
    /// `visible_for` or `visible_with` hide, and the states of the entries' suffix actions.
    pub infolist: Option<InfolistAccess>,
    /// The keys of the infolist's lazy sections, which the View page loads as they show.
    pub lazy_sections: Vec<String>,
}

/// The record that [`ResourceWrites::store`] or [`ResourceWrites::update`] saved, which the pages redirect to.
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

/// What [`ResourceWrites::update`] did.
#[derive(Debug, Clone, PartialEq)]
#[expect(
    clippy::large_enum_variant,
    reason = "an update's result lives only until the handler that asked for it answers"
)]
pub enum Update {
    /// It saved the record.
    Saved(SavedRecord),
    /// It wrote nothing, because another save changed the record since the version that the input
    /// carries. The conflict holds the record's current values of the fields the edit page shows,
    /// and its current version.
    Conflict(schema::Conflict),
}

/// What [`ResourceWrites::preview`] found that a write would do.
#[derive(Debug, Clone, PartialEq)]
pub enum Preview {
    /// The fields that it would change, as its event would carry them.
    Changes(Vec<FieldChange>),
    /// Nothing, because another save changed the record since the version that the input carries, as
    /// [`Update::Conflict`] holds it.
    Conflict(schema::Conflict),
}

/// What [`ResourceWrites::reorder`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reordering {
    /// It wrote each record's new position.
    Reordered,
    /// It wrote nothing, because the keys weren't those of every record of the user's scope, as
    /// when a record was added or deleted since the list loaded.
    Changed,
}

/// The version token of a record (D24), which its edit and View pages receive as `version` and a
/// save sends back: the value of its version column or of its `updated_at`, when the model has one
/// and it holds a value, or else a hash of `projected`, the record as the edit page receives it.
///
/// The hash changes only when a column of the form's fields does, so a save can't tell that another
/// save changed a column the form doesn't show.
pub(crate) fn version_token(column: Option<Value>, projected: &Value) -> Value {
    column.unwrap_or_else(|| Value::String(content_hash(projected.to_string())))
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
/// values to it. The View page of a
/// resource with an infolist receives only its route key, its title and the infolist's entries.
pub fn edit_attributes(schema: &schema::Resource) -> Vec<String> {
    let mut fields = Vec::new();
    for component in &schema.form.components {
        form_attributes(&component.component, &component.props, &mut fields);
    }
    unique(record_keys(schema).chain(fields))
}

/// The attributes that a client reads of one record, as the View page shows it: its route key, its
/// title and the infolist's entries but those of a lazy section, or the form's fields without an
/// infolist.
pub(crate) fn view_attributes(schema: &schema::Resource) -> Vec<String> {
    let Some(infolist) = &schema.infolist else {
        return edit_attributes(schema);
    };
    let mut entries = Vec::new();
    for component in &infolist.components {
        entry_names(&component.component, &component.props, &mut entries);
    }
    unique(record_keys(schema).chain(entries))
}

// A repeatable entry's children show its items rather than the record.
fn entry_names(component: &str, props: &Map<String, Value>, names: &mut Vec<String>) {
    if let Some(Value::String(name)) = props.get("name") {
        names.push(name.clone());
        return;
    }
    if component == "Section" && props.get("lazy").is_some_and(Value::is_string) {
        return;
    }
    for child in props.get("children").and_then(Value::as_array).into_iter().flatten() {
        if let (Some(Value::String(component)), Some(props)) = (child.get("component"), child.as_object()) {
            entry_names(component, props, names);
        }
    }
}

fn record_keys(schema: &schema::Resource) -> impl Iterator<Item = String> {
    [
        Some(schema.record_route_key_name.clone()),
        schema.record_title_attribute.clone(),
    ]
    .into_iter()
    .flatten()
}

/// The name of the field that a form's component draws from `props`: its own, or the relation's whose
/// record a layout edits, whose fields are that record's.
pub(crate) fn field_name(props: &Map<String, Value>) -> Option<&str> {
    let related = || props.get("relationship")?.get("name")?.as_str();
    props.get("name").and_then(Value::as_str).or_else(related)
}

// A repeater's children fill its items rather than the record.
fn form_attributes(component: &str, props: &Map<String, Value>, names: &mut Vec<String>) {
    let is_entry = component == "TextEntry";
    let is_password = component == "TextInput" && props.get("type") == Some(&"password".into());
    if let Some(name) = field_name(props) {
        if !is_entry && !is_password {
            names.push(name.to_owned());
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

/// The names a resource shows for its model, derived from the model's declared name by the contract's
/// naming rule (`halogen_schema::names`): the records of `BlogPost` are listed at `blog-posts` under
/// "Blog Posts", and each is a "blog post". A run of capitals is one word, so `HttpLog` and `HTTPLog`
/// both list at `http-logs` as "http log": a name with an acronym declares its labels.
///
/// A label may be a key of a [`Catalog`](crate::i18n::Catalog), which resolves in the request's
/// locale. Halogen derives no plural or navigation label from a key, since a translation is
/// never pluralized or recased: they follow the key unless they are set too.
#[derive(Debug, Clone)]
pub struct Labels {
    /// The URL segment, as in `blog-posts`.
    pub slug: String,
    /// The name of one record, as in "blog post".
    pub model_label: Label,
    /// The name of many records, as in "blog posts".
    pub plural_model_label: Label,
    /// The label of the sidebar item, as in "Blog Posts".
    pub navigation_label: Label,
}

impl Labels {
    /// The names derived from the model's declared name, such as `BlogPost`.
    pub fn new(model: &str) -> Self {
        let words = names::words(model);
        Self::derived(names::plural(&words.join("-")), &words.join(" "))
    }

    fn derived(slug: String, model_label: &str) -> Self {
        let plural_model_label = names::plural(model_label);
        Self {
            slug,
            model_label: model_label.into(),
            navigation_label: names::title(&plural_model_label).into(),
            plural_model_label: plural_model_label.into(),
        }
    }

    /// Sets the URL segment, which defaults to the model's name in plural kebab case.
    pub fn slug(mut self, slug: &str) -> Self {
        self.slug = slug.to_owned();
        self
    }

    /// Sets the name of one record. The plural and the navigation label follow from it.
    pub fn model_label(self, label: impl Into<Label>) -> Self {
        let label = label.into();
        match label.words() {
            Some(words) => Self::derived(self.slug, words),
            None => Self {
                plural_model_label: label.clone(),
                navigation_label: label.clone(),
                model_label: label,
                ..self
            },
        }
    }

    /// Sets the name of many records. The navigation label follows from it.
    pub fn plural_model_label(mut self, label: impl Into<Label>) -> Self {
        let label = label.into();
        self.navigation_label = label
            .words()
            .map_or_else(|| label.clone(), |words| names::title(words).into());
        self.plural_model_label = label;
        self
    }

    /// Sets the label of the sidebar item, which defaults to the plural model label in title case.
    pub fn navigation_label(mut self, label: impl Into<Label>) -> Self {
        self.navigation_label = label.into();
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

// RFC 3986's unreserved characters.
const UNRESERVED: &AsciiSet = &NON_ALPHANUMERIC.remove(b'-').remove(b'.').remove(b'_').remove(b'~');

// A key such as `a/b?c` stays one segment rather than adding a path, a query or a fragment.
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
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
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
    /// [`MAX_FILTER_VALUES`](crate::table::MAX_FILTER_VALUES) values.
    pub filters: BTreeMap<String, FilterValue>,
    /// The open [`Tab`](crate::table::Tab), `?tab=..`.
    pub tab: Option<String>,
    /// The content locale that the table's translatable columns show: the page's `?locale=..`, which
    /// every table and infolist of the page shares, as [`apply_defaults`](Self::apply_defaults) reads
    /// it for a table with translatable columns.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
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
                "tab" => table.tab = Some(value.to_owned()),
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
    /// the state of several tables on one page apart.
    pub fn parse_in(query: &str, namespace: &str) -> Self {
        Self::parse(&scoped_query(query, namespace))
    }
}

/// A create that one action makes in place of the model's insert, as `CreateAction::create_with(..)` gives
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

/// An update that one action makes in place of the model's, as `EditAction::save_with(..)` gives it: an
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

/// A delete that one action makes in place of the model's, as `DeleteAction::delete_with(..)` gives it:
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

type CreateFn<U> =
    dyn for<'a> Fn(&str, Map<String, Value>, &'a U) -> BoxFuture<'a, ErasedRecord<'static>> + Send + Sync;
type SaveFn<U> = dyn for<'a> Fn(ErasedRecord<'static>, Map<String, Value>, &'a U) -> BoxFuture<'a, ErasedRecord<'static>>
    + Send
    + Sync;
type DeleteFn<U> = dyn for<'a> Fn(ErasedRecord<'static>, &'a U) -> BoxFuture<'a, ()> + Send + Sync;

/// The create by a `U` that replaces the model's insert for one action (S-AC-27). The write path still
/// authorizes, validates, runs `mutate_before_create`, opens the transaction, then calls it in place of
/// the insert, and runs the after hooks, the write events and the log as for the insert.
pub struct ReplacedCreate<U>(Arc<CreateFn<U>>);

/// The update by a `U` that replaces the model's for one action, inside the write path, as
/// [`ReplacedCreate`] replaces an insert.
pub struct ReplacedSave<U>(Arc<SaveFn<U>>);

/// The delete by a `U` that replaces the model's for one action, between the `before_delete` and
/// `after_delete` hooks and before `RecordDeleted`, as [`ReplacedCreate`] replaces an insert.
pub struct ReplacedDelete<U>(Arc<DeleteFn<U>>);

impl<U: Sync + 'static> ReplacedCreate<U> {
    /// The create that `write` makes.
    pub fn new<M, F>(write: F) -> Self
    where
        M: Send + Sync + 'static,
        F: for<'a> CreateWrite<'a, M, U> + Send + Sync + 'static,
    {
        Self(Arc::new(move |resource, values, user| {
            let resource = resource.to_owned();
            let created = write(FormData::from_values(values), user);
            Box::pin(async move { Ok(ErasedRecord::owned(resource, created.await?)) })
        }))
    }

    /// Creates the record of the resource whose slug is `resource` from the form's `values` for
    /// `user`.
    pub fn call<'a>(
        &self,
        resource: &str,
        values: Map<String, Value>,
        user: &'a U,
    ) -> BoxFuture<'a, ErasedRecord<'static>> {
        (self.0)(resource, values, user)
    }
}

impl<U: Sync + 'static> ReplacedSave<U> {
    /// The update that `write` makes.
    pub fn new<M, F>(write: F) -> Self
    where
        M: Send + Sync + 'static,
        F: for<'a> SaveWrite<'a, M, U> + Send + Sync + 'static,
    {
        Self(Arc::new(move |record, values, user| {
            let resource = record.resource().to_owned();
            let saved = record
                .downcast()
                .map(|record| write(record, FormData::from_values(values), user));
            Box::pin(async move { Ok(ErasedRecord::owned(resource, saved?.await?)) })
        }))
    }

    /// Saves `record` with the form's `values` for `user`.
    pub fn call<'a>(
        &self,
        record: ErasedRecord<'static>,
        values: Map<String, Value>,
        user: &'a U,
    ) -> BoxFuture<'a, ErasedRecord<'static>> {
        (self.0)(record, values, user)
    }
}

impl<U: Sync + 'static> ReplacedDelete<U> {
    /// The delete that `write` makes.
    pub fn new<M, F>(write: F) -> Self
    where
        M: Send + Sync + 'static,
        F: for<'a> DeleteWrite<'a, M, U> + Send + Sync + 'static,
    {
        Self(Arc::new(move |record, user| {
            let deleted = record.downcast().map(|record| write(record, user));
            Box::pin(async move { deleted?.await })
        }))
    }

    /// Deletes `record` for `user`.
    pub fn call<'a>(&self, record: ErasedRecord<'static>, user: &'a U) -> BoxFuture<'a, ()> {
        (self.0)(record, user)
    }
}

macro_rules! clone_replaced {
    ($($using:ident),*) => {
        $(
            impl<U> Clone for $using<U> {
                fn clone(&self) -> Self {
                    Self(Arc::clone(&self.0))
                }
            }

            impl<U> fmt::Debug for $using<U> {
                fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                    formatter.write_str(stringify!($using))
                }
            }
        )*
    };
}

clone_replaced!(ReplacedCreate, ReplacedSave, ReplacedDelete);

type CheckFn<U> = dyn for<'a> Fn(Option<&'a U>) -> BoxFuture<'a, Access> + Send + Sync;

// A method that takes `&User` denies a guest without running, and one that takes `Option<&User>` runs for a guest with
// `None`, as laravel-rust's `Ability` does. A named method runs after the panel's hooks.
pub(crate) struct BoxAbility<U> {
    check: Arc<CheckFn<U>>,
    named: Option<(crate::PolicyAbility, TypeId)>,
}

impl<U: Send + Sync + 'static> BoxAbility<U> {
    pub(crate) fn new<F, M>(ability: F) -> Self
    where
        F: crate::IntoAbility<U, (), M>,
    {
        let (function, named) = ability.into_named();
        Self {
            check: Arc::new(move |user| Box::pin(function.check(user, ()))),
            named,
        }
    }

    /// `ability`, whose `true` restricts the user, such as a second factor's requirement: its policy's alone, under no
    /// name, since a hook that denies what a role lacks would lift it.
    pub(crate) fn restriction<F, M>(ability: F) -> Self
    where
        F: crate::IntoAbility<U, (), M>,
    {
        let (function, _) = ability.into_named();
        Self {
            check: Arc::new(move |user| Box::pin(function.check(user, ()))),
            named: None,
        }
    }

    pub(crate) fn ability(&self) -> Option<crate::PolicyAbility> {
        self.named.map(|(ability, _)| ability)
    }

    pub(crate) fn decider(&self) -> Option<crate::panel::Decider> {
        self.named
            .map(|(_, function)| crate::panel::Decider::Function(function))
    }

    pub(crate) fn check<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Access> {
        self.check_viewer(Some(user))
    }

    pub(crate) fn check_viewer<'a>(&'a self, user: Option<&'a U>) -> BoxFuture<'a, Access> {
        Box::pin(crate::panel::checked(self.ability(), user, (self.check)(user)))
    }
}

impl<U> Clone for BoxAbility<U> {
    fn clone(&self) -> Self {
        Self {
            check: Arc::clone(&self.check),
            named: self.named,
        }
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
    fn names_derive_by_the_contracts_rule() {
        let vectors: Value = serde_json::from_str(include_str!("../../../../conformance/vectors/names.json"))
            .expect("the naming vectors are JSON");
        let cases = vectors["cases"].as_array().expect("the naming cases");
        assert!(!cases.is_empty());
        for case in cases {
            let name = case["name"].as_str().expect("a case's name");
            let labels = Labels::new(name);
            let derived = serde_json::json!({
                "name": name,
                "id": names::kebab(name),
                "title": names::headline(name),
                "slug": labels.slug,
                "modelLabel": labels.model_label.text(),
                "pluralModelLabel": labels.plural_model_label.text(),
                "navigationLabel": labels.navigation_label.text(),
            });
            assert_eq!(&derived, case, "`{name}`");
        }
    }

    #[test]
    fn label_keys_derive_by_the_contracts_rule() {
        let vectors: Value = serde_json::from_str(include_str!("../../../../conformance/vectors/names.json"))
            .expect("the naming vectors are JSON");
        let cases = vectors["labels"].as_array().expect("the label cases");
        assert!(!cases.is_empty());
        for case in cases {
            let label = case["label"].as_str().expect("a case's label");
            assert_eq!(
                names::kebab(label),
                case["key"].as_str().expect("a case's key"),
                "{label:?}"
            );
        }
    }

    #[test]
    fn labels_follow_their_overrides() {
        let labels = Labels::new("Post").model_label("article");
        assert_eq!(labels.slug, "posts");
        assert_eq!(labels.plural_model_label.text(), "articles");
        assert_eq!(labels.navigation_label.text(), "Articles");

        let labels = Labels::new("Person")
            .slug("staff")
            .plural_model_label("staff")
            .navigation_label("Team");
        assert_eq!(labels.slug, "staff");
        assert_eq!(labels.model_label.text(), "person");
        assert_eq!(labels.plural_model_label.text(), "staff");
        assert_eq!(labels.navigation_label.text(), "Team");
    }

    #[derive(Clone, Copy)]
    enum Words {
        Draft,
        Drafts,
    }

    impl crate::i18n::Catalog for Words {
        const KEYS: &'static [Self] = &[Self::Draft, Self::Drafts];
        const LOCALES: &'static [(&'static str, &'static str)] =
            &[("en", r#"{ "draft": "draft", "drafts": "drafts" }"#)];

        fn key(self) -> &'static str {
            match self {
                Self::Draft => "draft",
                Self::Drafts => "drafts",
            }
        }

        fn messages() -> &'static crate::i18n::Messages {
            static MESSAGES: std::sync::LazyLock<crate::i18n::Messages> =
                std::sync::LazyLock::new(|| crate::i18n::Messages::new(Words::LOCALES));
            &MESSAGES
        }
    }

    #[test]
    fn labels_from_a_catalog_derive_nothing_from_its_messages() {
        let labels = Labels::new("Post").model_label(Words::Draft);
        assert_eq!(labels.slug, "posts");
        assert_eq!(labels.model_label.text(), "draft");
        assert_eq!(labels.plural_model_label.text(), "draft");
        assert_eq!(labels.navigation_label.text(), "draft");

        let labels = Labels::new("Post")
            .model_label(Words::Draft)
            .plural_model_label(Words::Drafts);
        assert_eq!(labels.plural_model_label.text(), "drafts");
        assert_eq!(labels.navigation_label.text(), "drafts");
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
            TextEntry::computed("notice", |_| "Shown as it is."),
        ));
        let table = Table::<Post>::new().columns((
            TextColumn::new(Post::TITLE).description(Post::BODY),
            TextColumn::new(Post::ID),
        ));
        schema::Resource {
            v: schema::Version,
            slug: "posts".into(),
            lens: None,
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
            icon_nodes: schema::IconNodes::new(),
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
        assert_eq!(
            version, "6401beeb5f6f50e6",
            "the same on every build, since an edit page sends it back after a deploy"
        );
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
        assert_eq!(query.tab, None);
    }

    #[test]
    fn the_tab_is_its_own_key_and_filter_tab_a_filter() {
        let query = TableQuery::parse("tab=pending&filter%5Btab%5D=1");
        assert_eq!(query.tab.as_deref(), Some("pending"));
        assert_eq!(query.filters["tab"], "1".into());
        assert_eq!(
            serde_json::to_value(&query).unwrap()["tab"],
            serde_json::json!("pending")
        );
        assert_eq!(
            serde_json::to_value(TableQuery::default()).unwrap()["tab"],
            serde_json::Value::Null
        );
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
