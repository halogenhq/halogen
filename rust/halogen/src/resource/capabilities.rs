use std::any::TypeId;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::sync::Arc;

use laravel::auth::Access;
use laravel::pagination::Paginator;
use laravel::queue::BatchId;
use laravel::workflow::RunId;
use schemars::Schema;
use serde_json::{Map, Value};

use super::engine::aggregates::{Aggregated, Aggregation};
use super::engine::relations::RelatedPeek;
use super::engine::writes::EditForm;
use super::{
    BoxFuture, ErasedRecord, Exposure, IndexRecords, LensSpec, ModelQuery, Narrowing, PageHeader, PageHeaders,
    PageReader, ParentRecord, Preview, RecordAbility, RecordLessPage, RecordOptions, Reordering, ResourceAbility,
    ResourceAdditions, SavedRecord, SchemaAnswer, Seen, TableActions, TableAnswer, TableQuery, Update, ViewedRecords,
};
use crate::NotificationAction;
use crate::PolicyAbility;
use crate::RecordLink;
use crate::ResourcePage;
use crate::action::run::RunInput;
use crate::action::{ActionResult, ActionsSpec, BulkCheck, BulkOutcome, QueuedRun};
use crate::activity_log::ActivityReach;
use crate::ai::Scope;
use crate::broadcast::LiveEvent;
use crate::cluster::ClusterInfo;
use crate::console::doctor::Inspection;
#[cfg(feature = "dev-mcp")]
use crate::dev_mcp::ResourceDeclaration;
use crate::dialog_options::OptionsForm;
use crate::discussions::{DiscussionKey, RecordDiscussion};
use crate::entries::infolist::InfolistSpec;
use crate::events::FieldChange;
use crate::export::{Export, ExportRequest, QueuedExport};
use crate::form::{Field, FieldAccess, FormSpec, TranslationDriver};
use crate::global_search::SearchText;
use crate::i18n::Label;
use crate::import::{ImportedRow, Importer, QueuedImport};
use crate::macro_support::FormActionEntry;
use crate::model_type::ModelType;
use crate::navigation::{Badge, NavigationParent};
use crate::page::SubNavigationPage;
use crate::panel::AbilityList;
use crate::records::ExposedSchema;
use crate::records::search::FoundRecord;
use crate::relation_manager::RelationManager;
use crate::resource::Write;
use crate::schema::props::{ColumnSummaries, RecordNavigation};
use crate::schema::{self, Icon, Operation};
use crate::site::Site;
use crate::table::columns::image_column::ListedImages;
use crate::table::spec::TableSpec;
use crate::tenancy::TenantOwnership;
use crate::version::ExpectedVersion;
use crate::widgets::WidgetConfiguration;

/// A resource of a panel: what `#[halogen::resource]` declares over a model or over the records of a
/// [`RecordStore`](crate::store::RecordStore). [`Panel::resource`](crate::Panel::resource) registers one, and
/// [`AnyPanel::resources`](crate::AnyPanel::resources) gives the identity of each.
///
/// The macros implement it. What a hand-written implementation would need isn't part of Halogen's API.
pub trait Resource<U>: ResourceCapabilities<U> {
    /// Who the resource is and how it is built: its slug, labels, model and place in the panel.
    fn identity(&self) -> &dyn ResourceIdentity<U>;
}

/// What the panel reads, writes and draws of a resource, each an erased object of its own.
///
/// Every capability that reads or writes records checks the policy: `view_any` for
/// [`ResourceReads::index`] and [`ResourceReads::matching_keys`], `view_any` and the optional
/// `export` for [`ResourceExports::export`], `create` for [`ResourceWrites::store`], `view` (or
/// `update` when the policy has no `view`) for [`ResourceReads::view_record`], `update` for
/// [`ResourceReads::edit_record`] and [`ResourceWrites::update`], and the action's own `authorize`
/// for each of [`ResourceActions`]' runs, such as `delete` for the built-in `DeleteAction` and
/// `DeleteBulkAction`. The relationship methods read the related models' records through those
/// models' resources, which the panel authorizes.
///
/// Every capability that reads records reads only those of the resource's query scope, its
/// optional `query` function: a key outside it is a `404`, as a key that no record has. A write's
/// relationship select may only choose a record of the related model's resource's scope (see
/// [`ResourceWrites::update`]).
///
/// The writes run in a database transaction when the request's or the job's panel wraps them in
/// one, as [`Panel::database_transactions`](crate::Panel::database_transactions) sets it, unless
/// `#[halogen::resource(.., database_transactions = false)]` overrides it for the resource.
///
/// The pages receive a projection of each record rather than the whole model: the list its route
/// key, its title and its columns, and the edit and View pages its route key, its title and the
/// form's fields, or the infolist's entries. `#[halogen::resource(.., without_projection)]` sends
/// them whole records, and the clients of the HTTP API and the MCP server whole rows, without what
/// their access keeps out.
///
/// A relation manager bound to its owner record is a resource of the related records too (see
/// [`BoundRelation`](crate::resource::engine::managers::BoundRelation)): its reads keep to the owner's related
/// records, and its policy checks are the related resource's.
pub trait ResourceCapabilities<U>: Send + Sync {
    /// Its item in the sidebar and the headings of its pages.
    fn navigation(&self) -> &dyn ResourceNavigation<U>;
    /// Its schema, its form and the actions and widgets of its pages.
    fn schema(&self) -> &dyn ResourceSchema<U>;
    /// Its reads of records.
    fn reads(&self) -> &dyn ResourceReads<U>;
    /// What its policy lets a user do.
    fn authorization(&self) -> &dyn ResourceAuthorization<U>;
    /// The runs of its actions.
    fn actions(&self) -> &dyn ResourceActions<U>;

    /// Its writes of records, when it has them: a store-backed resource has them when its store
    /// creates, updates or deletes records. None by default.
    fn writes(&self) -> Option<&dyn ResourceWrites<U>> {
        None
    }

    /// Its export, when it has one. None by default.
    fn exports(&self) -> Option<&dyn ResourceExports<U>> {
        None
    }

    /// Its import, when it has one. None by default.
    fn imports(&self) -> Option<&dyn ResourceImports<U>> {
        None
    }

    /// Its global search, when `globally_searchable_attributes` opts it in. None by default.
    fn global_search(&self) -> Option<&dyn ResourceGlobalSearch<U>> {
        None
    }

    /// Whose its records are in a panel with tenants. None by default, as a relation manager's
    /// records keep to their own resource's: undeclared, and following the panel's subscription.
    fn tenancy(&self) -> Option<&dyn ResourceTenancy> {
        None
    }

    /// Its records' timelines in the panel's activity log, unless
    /// `#[halogen::resource(.., without_activity_log)]` leaves the resource out. None by default.
    fn activity_log(&self) -> Option<&dyn ResourceActivityLog<U>> {
        None
    }

    /// Its records' discussions, as `#[halogen::resource(.., discussions)]` gives them. None by
    /// default.
    fn discussions(&self) -> Option<&dyn ResourceDiscussions<U>> {
        None
    }

    /// What `halogen:mcp` tells a coding agent of it. None for a type that implements the capabilities
    /// without Halogen's macros, which the server leaves out.
    #[cfg(feature = "dev-mcp")]
    fn development(&self) -> Option<&dyn ResourceDevelopment<U>> {
        None
    }

    /// The resource with its lens `name` in place of its list: the same records, pages and policy, read
    /// through the lens's table. None for a name that no lens of it has.
    fn lens(&self, name: &str) -> Option<Arc<dyn Resource<U>>> {
        let _ = name;
        None
    }

    /// The nested resource bound to `parent`, whose records it reads and writes alone: its slug is
    /// its path under the panel, below the parent record's. A resource that isn't nested is a `404`.
    fn nest(&self, parent: ParentRecord) -> laravel::Result<Arc<dyn Resource<U>>> {
        let _ = parent;
        Err(laravel::abort(404))
    }

    /// The resource with what [`Panel::resources_with`](crate::Panel::resources_with) adds to it: its filters after its
    /// list's own and each of its lenses', its actions and its columns. None for a resource that can't take them, as a
    /// record store's can't take a filter, which is the default.
    fn add(&self, additions: ResourceAdditions<U>) -> Option<Arc<dyn Resource<U>>> {
        let _ = additions;
        None
    }
}

/// Who a resource is and how it is built, the same for every user: the public, model-agnostic view
/// of a resource.
pub trait ResourceIdentity<U>: Send + Sync + Sealed {
    /// The resource's URL segment, as in `/admin/blog-posts`.
    fn slug(&self) -> &str;

    /// The path of the list under the panel: the [`slug`](Self::slug), or
    /// `{slug}/lenses/{name}` for a lens, which what the list asks for goes under.
    fn list_path(&self) -> Cow<'_, str> {
        Cow::Borrowed(self.slug())
    }

    /// The name of one record, as in "blog post", in the request's locale.
    fn model_label(&self) -> String;

    /// The name of many records, as in "blog posts", in the request's locale.
    fn plural_model_label(&self) -> String;

    /// The model's `TypeId`, by which the panel finds the resource of a relationship's related model.
    fn model(&self) -> TypeId;

    /// What a polymorphic relation's type column holds for the model, such as `post`. None for the rows of a store.
    fn morph_name(&self) -> Option<&'static str> {
        None
    }

    /// The attribute that holds a record's route key, which the URLs of its pages carry.
    fn record_route_key_name(&self) -> &'static str;

    /// The column of the model's key.
    fn record_key_name(&self) -> &'static str;

    /// The attribute that titles a record, the resource's `record_title_attribute`, if it has one.
    fn record_title_attribute(&self) -> Option<&'static str>;

    /// The title of `record`, a record of the resource's model: what the resource's `record_title`
    /// hook gives it, which the pages' records carry under
    /// [`RECORD_TITLE`](crate::schema::RECORD_TITLE), or else the value of its
    /// `record_title_attribute`, or its route key. A record of another model is a `500`.
    fn record_title(&self, record: &ErasedRecord<'_>) -> laravel::Result<String> {
        Err(laravel::Error::msg(format!(
            "the resource gives no title of the records of `{}`",
            record.resource()
        )))
    }

    /// `record`'s value of `column` in the content locale that the request shows, as text, with the fallback of the
    /// panel's translation driver, or an empty text when neither holds one. None for a column that the driver doesn't
    /// translate.
    fn translated(&self, record: &ErasedRecord<'_>, column: &str) -> laravel::Result<Option<String>> {
        let _ = (record, column);
        Ok(None)
    }

    /// The panel's translation driver, once the panel has booted with one.
    fn translation_driver(&self) -> Option<Arc<dyn TranslationDriver>> {
        None
    }

    /// Takes the panel's translation driver, which the boot gives to each of its resources.
    fn translate_with(&self, driver: &Arc<dyn TranslationDriver>) {
        let _ = driver;
    }

    /// Takes the resource that this one nests under, which the boot gives to each nested resource, so that those which
    /// relate its records, and name no parent, read the ones under every parent that the user reaches.
    fn reach_through(&self, parents: &Arc<dyn Resource<U>>) {
        let _ = parents;
    }

    /// Whether the resource's `record_title` hook titles its records, which may read any of their attributes.
    fn has_own_title(&self) -> bool {
        false
    }

    /// Whether a user may reach fewer records than the resource's tenant holds: those that its `query` hook keeps, or
    /// those of a nested resource's parent.
    fn narrows_query(&self) -> bool {
        true
    }

    /// The key of `record`, a record of the resource's model, as the write events carry it, such as
    /// `42`. A record of another model is a `500`.
    fn record_key(&self, record: &ErasedRecord<'_>) -> laravel::Result<Value> {
        Err(laravel::Error::msg(format!(
            "the resource gives no key of the records of `{}`",
            record.resource()
        )))
    }

    /// The model of a nested resource's parent records, or none for a resource that isn't nested.
    fn parent_model(&self) -> Option<TypeId> {
        None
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

    /// Whether the resource has pages. One that declares no form and no table has none: its page URLs are a `404`,
    /// the sidebar and the global search leave it out, and it reaches its users through the HTTP API, the MCP server
    /// and the application's code alone.
    fn has_pages(&self) -> bool {
        true
    }

    /// The slug of a configurable resource's registration with its configuration's `Default`, which
    /// the type's URLs name where no request reaches it through another registration, or none for a
    /// resource without a configuration.
    fn default_registration_slug(&self) -> Option<String> {
        None
    }
}

/// A resource's item in the sidebar and the headings of its pages.
pub trait ResourceNavigation<U>: Send + Sync + Sealed {
    /// The slug that the resource declares, which the path of a nested resource ends with.
    fn declared_slug(&self) -> &str;

    /// The lens that the resource shows in place of its list (see [`ResourceCapabilities::lens`]), if any.
    fn lens(&self) -> Option<&LensSpec> {
        None
    }

    /// The label of the resource's sidebar item.
    fn navigation_label(&self) -> String;
    /// The icon of the resource's sidebar item, if any.
    fn navigation_icon(&self) -> Option<Icon>;
    /// The sidebar group the resource's item is in, if any, matched by its key.
    fn navigation_group(&self) -> Option<Label>;
    /// The item's place in its group, lowest first.
    fn navigation_sort(&self) -> Option<i32>;
    /// Whether the sidebar has an item for the resource, which `navigation = false` leaves out.
    fn should_register_navigation(&self) -> bool;
    /// The badge of the resource's item for `user`, when the resource has a `navigation_badge`. A
    /// nested resource's counts under the parent record that binds it, and shows on its list's item
    /// in that record's sub-navigation; while no record binds it, it shows nothing.
    fn navigation_badge<'a>(&'a self, user: &'a U) -> Option<BoxFuture<'a, Option<Badge>>>;
    /// Whether the resource has a `navigation_badge`, whoever the user, whose writes the panel's navigation
    /// channel tells of.
    fn has_navigation_badge(&self) -> bool;

    /// The resource or the page whose item the resource's item nests under, as
    /// `navigation_parent_item = PostResource` sets it. None by default.
    fn navigation_parent_item(&self) -> Option<NavigationParent> {
        None
    }

    /// The icon in place of the resource's item's icon while one of its pages is open, as
    /// `navigation_active_icon = Icon::FolderOpen` sets it. None by default.
    fn navigation_active_icon(&self) -> Option<Icon> {
        None
    }

    /// Whether a record's pages lead to the previous and the next record of the list that they were opened from,
    /// unless `#[halogen::resource(.., without_record_navigation)]` says not. Never for a record store's, whose
    /// records no query finds the neighbours of, which is the default.
    fn has_record_navigation(&self) -> bool {
        false
    }

    /// The resource's lenses, which its list's sub-navigation links to, in order. None by default.
    fn lenses(&self) -> &[LensSpec] {
        &[]
    }

    /// The pages of the sub-navigation of the resource's records, in order. None by default.
    fn sub_navigation(&self) -> &[SubNavigationPage<U>] {
        &[]
    }

    /// What the page `page` of the resource shows above its content for `user` in place of its
    /// defaults: its title, heading, subheading and last breadcrumb. None by default.
    fn page_heading<'a>(
        &'a self,
        user: &'a U,
        page: ResourcePage<'a, ErasedRecord<'a>>,
    ) -> BoxFuture<'a, schema::PageHeading> {
        let _ = (user, page);
        Box::pin(async { Ok(schema::PageHeading::default()) })
    }

    /// Whether [`page_heading`](Self::page_heading) reads the record on the edit and View pages,
    /// which those pages then find for it. None does by default.
    fn has_record_headings(&self) -> bool {
        false
    }
}

/// A resource's schema, its form, and the actions and widgets of its pages.
pub trait ResourceSchema<U>: Send + Sync + Sealed {
    /// What keeps the resource from booting, such as a form field it can't save or a cursor-paginated
    /// table sorted by a nullable column, each naming the resource: the panel reports them at boot.
    fn problems(&self) -> &[String];

    /// The line that declares the resource, which the report names in front of a problem.
    fn site(&self) -> Site;

    /// Lists in `list` what the resource's parts check beside its policy, which
    /// [`AnyPanel::abilities`](crate::AnyPanel::abilities) lists under it: its record pages'
    /// `policy`, its actions' own `authorize`, and the abilities of its form, table, infolist,
    /// widgets and relation managers. None by default.
    fn list_abilities<'p>(&'p self, list: &mut AbilityList<'p, U>) {
        let _ = list;
    }

    /// What `halogen:doctor` checks of the resource: its model's table as the database has it, with
    /// how the resource pages, projects and authorizes. None for a relation manager's records, which
    /// their own resource covers.
    fn doctor<'a>(&'a self) -> Option<BoxFuture<'a, Inspection>>;

    /// Whether the model's table holds `rows` rows or more, which counts no more of them.
    fn holds_rows(&self, rows: u64) -> BoxFuture<'_, bool>;

    /// Whether the list's search calls PostgreSQL's `unaccent`, which the connection lacks, as
    /// `halogen:doctor` reports it.
    fn lacks_unaccent(&self) -> BoxFuture<'_, bool>;

    /// The relationships of the form's selects, of its has-many repeaters and of the table's filters,
    /// with their related models' `TypeId`s: a select's by its foreign key column, and a repeater's
    /// and a filter's by its relation.
    fn relationships(&self) -> Vec<(&'static str, ModelType)>;

    /// The form's fields that write no column, which the resource's hooks read.
    fn extra_inputs(&self) -> Vec<&'static str> {
        Vec::new()
    }

    /// The relations of the infolist's relationship entries, by name, with their related models'
    /// `TypeId`s, through whose resources the View page loads them.
    fn entry_relations(&self) -> Vec<(&'static str, ModelType)> {
        Vec::new()
    }

    /// The model's `#[belongs_to]` relations, by name, each with its foreign key's column, which says
    /// whom the relation relates.
    fn foreign_keys(&self) -> Vec<(&'static str, &'static str)> {
        Vec::new()
    }

    /// The table's columns that link their related record, by name, with their related models'
    /// `TypeId`s, through whose resources the list links them.
    fn related_links(&self) -> Vec<(&'static str, ModelType)> {
        Vec::new()
    }

    /// The columns of the list and the entries of the infolist that peek at their one related record, by
    /// name, with their related models' `TypeId`s.
    fn peeks(&self) -> Vec<RelatedPeek<'_>> {
        Vec::new()
    }

    /// The resource's schema as declared, the same for every user.
    fn declared(&self) -> schema::Resource;

    /// Whether a save compares the version that it carries with the record's, as every resource does but
    /// one declared `without_version_check`.
    fn has_version_check(&self) -> bool;

    /// The JSON Schema of what a client reads under `name` in a row of the list or in a record, for the
    /// API's document: that of the column's type, any value where the type has none, and `None` for a
    /// value that the resource computes.
    fn attribute_schema(&self, name: &str) -> Option<Schema> {
        let _ = name;
        None
    }

    /// The columns of the list that show images from a disk. None by default.
    fn images(&self) -> Vec<ListedImages<'_>> {
        Vec::new()
    }

    /// Whether the form shows the record's value under `name` as a hook of its field makes it, rather
    /// than as the column holds it.
    fn formats_state(&self, name: &str) -> bool {
        let _ = name;
        false
    }

    /// The names that the entries of the View page and of a row's expansion compute, which may mask the
    /// attributes of those names: each behind the repeatable entries that hold it, as in
    /// `["speakers", "email"]`.
    fn computed_entries(&self) -> Vec<Vec<&'static str>> {
        let tables = self.other_tables();
        let expansions = self
            .expansion()
            .into_iter()
            .chain(tables.into_iter().filter_map(TableSpec::expansion));
        let infolists = self.infolist().into_iter().chain(expansions);
        infolists.flat_map(InfolistSpec::computed_paths).collect()
    }

    /// The View page's infolist. None for a resource whose View page shows the form.
    fn infolist(&self) -> Option<&InfolistSpec> {
        None
    }

    /// The names of the translatable columns and entries of the resource's tables, rows' expansions
    /// and infolist, each once, which the boot checks against the panel's translation driver.
    fn translatable_names(&self) -> Vec<&'static str> {
        Vec::new()
    }

    /// The columns of related records that the resource's cursor-paginated tables sort by and that hold
    /// no NULL, each by the name that the table gives it, with the related model and its column, which
    /// the boot checks against the panel's translation driver.
    fn related_cursor_sorts(&self) -> Vec<(&'static str, TypeId, &'static str)> {
        Vec::new()
    }

    /// The JSON columns of related records that the resource's tables and its global search look in, each by its
    /// relation and column, as `track__title`, with the related model and its column, which the boot checks against the
    /// panel's translation driver.
    fn searched_related_translations(&self) -> Vec<(String, TypeId, &'static str)> {
        Vec::new()
    }

    /// What a row of the resource's list expands to, if anything.
    fn expansion(&self) -> Option<&InfolistSpec> {
        None
    }

    /// The tables that list the resource's records beside the one that it shows: its lenses', and for a
    /// lens its resource's own. None by default.
    fn other_tables(&self) -> Vec<&TableSpec> {
        Vec::new()
    }

    /// The revision of what the resource declares, in the request's panel and locale: a hash of its
    /// schema with every field, column and action.
    ///
    /// # Errors
    ///
    /// When the schema can't be written as JSON.
    fn revision(&self) -> laravel::Result<Arc<str>>;

    /// What the request shows `user`, or a guest, of the resource's table: the policies' answers that
    /// the table's schema depends on.
    fn table_answer<'a>(&'a self, user: Option<&'a U>) -> BoxFuture<'a, TableAnswer>;

    /// What the request shows `user`, or a guest, of the resource's schema: the policies' answers that
    /// it depends on, and what depends on the request, as the schema shows it.
    fn schema_answer<'a>(&'a self, user: Option<&'a U>) -> BoxFuture<'a, SchemaAnswer>;

    /// The table's schema as `answer` says, without its actions. A relationship filter offers no
    /// record yet (see [`offer_related`](Self::offer_related)).
    fn table_schema_for(&self, answer: &TableAnswer) -> schema::Table;

    /// The names of the filters of `query` whose value the table that `answer` shows doesn't read, as far as the
    /// value alone tells.
    fn unread_filters(&self, answer: &TableAnswer, query: &TableQuery) -> Vec<String>;

    /// Each filter of a relationship that the table declares, by name, with the model of the records that it offers.
    fn filter_models(&self) -> Vec<(&'static str, ModelType)>;

    /// The schema of the resource's pages as `answer` says, the same for the same answer in one panel
    /// and locale, whoever asks for it. Its form is empty, since each page shows its own (see
    /// [`form_schema_for`](Self::form_schema_for)), and a relationship filter offers no record yet.
    fn schema_for(&self, answer: &SchemaAnswer) -> schema::Resource;

    /// Whether a filter of the table reads its options as each visit of the list asks, with
    /// [`SelectFilter::options_with`](crate::table::SelectFilter::options_with), which
    /// [`offer_related`](Self::offer_related) gives it. None by default.
    fn loads_filter_options(&self) -> bool {
        false
    }

    /// The forms of the table's filters that collect their value with one, by filter name. None by
    /// default.
    fn filter_forms(&self) -> Vec<(&str, &FormSpec)> {
        Vec::new()
    }

    /// Offers the records that `user` may see in the relationship filters of `table`, the schema of
    /// the resource's table: for a filter whose relation is in `related`, those of the related
    /// model's resource, and the options that a select filter's `options_with` gives `user`. A guest
    /// is offered none. Does nothing by default, as for a table without such a filter.
    fn offer_related<'a>(
        &'a self,
        user: Option<&'a U>,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
        table: &'a mut schema::Table,
    ) -> BoxFuture<'a, ()> {
        let _ = (user, related, table);
        Box::pin(async { Ok(()) })
    }

    /// What `user` may do with the fields of the form: without those that `visible_for` hides from
    /// them, and with those that `editable_for` keeps them from changing read-only. A request asks the
    /// policies once.
    fn form_access<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Arc<FieldAccess>>;

    /// [`form_access`](Self::form_access) without the values that the create page starts with, for a request that
    /// neither shows the form nor creates a record, such as a search of a select's options: a field's `default_with`
    /// may ask the database.
    fn field_access<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Arc<FieldAccess>>;

    /// [`form_access`](Self::form_access) on `record`, as its View page has it: without the layouts of the
    /// related records that their resources' policies keep from `user` there.
    fn record_form_access<'a>(&'a self, user: &'a U, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, FieldAccess>;

    /// What a guest may see of the form on a View page without an infolist: the fields whose `visible_for` lets a guest
    /// see them, without the layouts of related records whose resources refuse guests the list.
    fn guest_form_access(&self) -> BoxFuture<'_, FieldAccess>;

    /// What `user` may do with the fields of the create page's form, as
    /// [`form_access`](Self::form_access) gives it, starting with the values of `fill`, by field, which
    /// the page's URL sets as `?fill[post_id]=12`. A value is kept when it is one of its column's, for
    /// a field that a create writes and that `user` may see and change, and the create validates it as
    /// any other input.
    fn create_form_access<'a>(&'a self, user: &'a U, fill: Map<String, Value>) -> BoxFuture<'a, FieldAccess> {
        let _ = fill;
        let access = self.form_access(user);
        Box::pin(async move { Ok(FieldAccess::clone(&*access.await?)) })
    }

    /// The form of the pages as one user may see it, by their `access`.
    fn form_schema_for(&self, access: &FieldAccess) -> schema::Form;

    /// The create option form's `form`, a `Form` of the resource's model that a relationship select
    /// shows in place of the resource's own (see
    /// [`Select::create_option_form_with`](crate::form::Select::create_option_form_with)), as `user`
    /// may see it, and what they may do with its fields.
    fn create_option_form_for<'a>(
        &'a self,
        user: &'a U,
        form: &'a FormSpec,
    ) -> BoxFuture<'a, (schema::Form, FieldAccess)> {
        let _ = (user, form);
        Box::pin(async { Err(laravel::abort_with(500, "the resource saves no form but its own")) })
    }

    /// What keeps the resource from saving `form` as a create option form: a field that the
    /// resource's own form hasn't, or a column that a create needs and that the form leaves out.
    fn create_option_form_problems(&self, form: &FormSpec) -> Vec<String> {
        let _ = form;
        vec!["the resource saves no form but its own".to_owned()]
    }

    /// The fields of the form, which the uploads of its file fields and the previews of their files
    /// read.
    fn form_fields(&self) -> Vec<&Field>;

    /// The form's actions, on its fields and in its rows of [`FormActions`](crate::form::FormActions),
    /// which its pages show and run (see [`FormAction`](crate::action::FormAction)).
    fn form_actions(&self) -> Vec<&FormActionEntry>;

    /// The table's record and bulk actions as `user` sees them, which the schema of every page
    /// carries: their modals without the fields that `visible_for` hides from the user, and with
    /// those that `editable_for` keeps them from changing read-only (see `ActionsSpec::schema_for`).
    fn table_actions_for<'a>(&'a self, user: &'a U) -> BoxFuture<'a, TableActions>;

    /// Whether the table is read-only for `user` (see
    /// [`Table::read_only_for`](crate::table::Table::read_only_for)).
    fn is_table_read_only<'a>(&'a self, user: &'a U) -> BoxFuture<'a, bool>;

    /// The actions in the header of the list or the create page, `page`, as `user` sees them, with
    /// what each is for them. The list's states also hold those of its table's toolbar actions that
    /// run on no record. None by default, as a relation manager has none.
    fn page_header_for<'a>(&'a self, user: &'a U, page: RecordLessPage) -> BoxFuture<'a, PageHeader> {
        let _ = (user, page);
        Box::pin(async { Ok(PageHeader::default()) })
    }

    /// Whether an action in the header of the list or the create page, `page`, or in the list's
    /// toolbar reads a badge for the user (see
    /// [`ActionDefinition::count_badge_with`](crate::action::ActionDefinition::count_badge_with)).
    /// Only then does a reload of the page's counts ask for
    /// [`page_header_for`](Self::page_header_for). False by default, as a relation manager has no
    /// header.
    fn has_count_badges(&self, page: RecordLessPage) -> bool {
        let _ = page;
        false
    }

    /// The actions in the header of each of the resource's pages as declared, the same for every
    /// user, whose key bindings the boot checks. None by default, as a relation manager has none.
    fn page_headers(&self) -> PageHeaders {
        PageHeaders::default()
    }

    /// Whether the resource shows [`ImpersonateAction`](crate::action::ImpersonateAction) in its rows
    /// or its record pages' headers, whose run needs the panel's impersonation, which the boot
    /// checks. False by default, as a relation manager's rows run on another resource's records.
    fn offers_impersonation(&self) -> bool {
        false
    }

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

    /// The column that the table's board groups its records by, as the select column whose write a move of a
    /// card is. None for a table without a board.
    fn board_column(&self) -> Option<schema::SelectColumn> {
        None
    }

    /// The host's broadcast events that refresh the list beside the panel's own writes (see
    /// [`Table::live_on_channel`](crate::table::Table::live_on_channel)). None by default.
    fn live_events(&self) -> &[LiveEvent] {
        &[]
    }

    /// What the resource opens to AI, such as the clients of the panel's MCP server, which a
    /// resource's `fn ai` declares with [`AiAccess`](crate::ai::AiAccess). Nothing by default, as a
    /// relation manager's records are reached through its owner's.
    fn ai_access(&self) -> &Exposure {
        static CLOSED: Exposure = Exposure::none();
        &CLOSED
    }

    /// What the resource opens to scripts through the panel's HTTP API, which a resource's `fn api`
    /// declares with [`ApiAccess`](crate::api::ApiAccess). Nothing by default.
    fn api_access(&self) -> &Exposure {
        static CLOSED: Exposure = Exposure::none();
        &CLOSED
    }

    /// What the application's own code reaches: everything the resource has, with the representation and the input of
    /// a resource without pages.
    fn program_access(&self) -> &Exposure {
        static WHOLE: Exposure = Exposure::whole();
        &WHOLE
    }

    /// The resource as a client outside the panel's pages reads and writes it for `user`, through
    /// an interface that opens `exposure`: its fields, filters, sorts, search and pages, the JSON
    /// Schemas of what a create and an update take, and the actions that `exposure` opens with
    /// theirs, from the typed form, table and actions, without the fields that `user` may not see
    /// and those that `exposure` keeps out. A `404` by default, as for a relation manager, whose
    /// records are reached through its owner's resource.
    fn exposed_schema<'a>(&'a self, user: &'a U, exposure: &'a Exposure) -> BoxFuture<'a, ExposedSchema> {
        let _ = (user, exposure);
        Box::pin(async { Err(laravel::abort(404)) })
    }
}

/// A resource's reads of its records, and of the options that it offers to relationships.
pub trait ResourceReads<U>: Send + Sync + Sealed {
    /// The route key of the record of `user`'s query scope whose key is `key`, the model's key as
    /// text, as a relationship select holds it. None when no record of the scope has it, or the key
    /// isn't one of the model's.
    fn route_key_of<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, Option<String>>;

    /// The page of the records that the query's search, filters and tab match, in its sort, within
    /// what `narrowing` keeps of them, which only a table widget narrows, for `user` or a guest, to
    /// whom no record offers an action.
    fn index<'a>(&'a self, user: Option<&'a U>, query: TableQuery, narrowing: Narrowing)
    -> BoxFuture<'a, IndexRecords>;

    /// How many records each of `tabs` keeps, by the tab's name, as its badge shows them, however the
    /// table pages, for `user` or a guest, and without listing any: up to one past the table's
    /// [`count_limit`](crate::table::Table::count_limit), which tells that more match. One query reads
    /// every count.
    fn tab_counts<'a>(&'a self, user: Option<&'a U>, tabs: Vec<String>)
    -> BoxFuture<'a, Option<BTreeMap<String, u64>>>;

    /// The summaries of the table's columns over every record that the query's search, filters and tab match,
    /// for `user` or a guest, in one query: `None` when no column that they see summarizes its values, with
    /// the columns of `withheld`, and their searches, left out.
    fn summaries<'a>(
        &'a self,
        user: Option<&'a U>,
        query: TableQuery,
        withheld: Vec<&'static str>,
    ) -> BoxFuture<'a, Option<ColumnSummaries>>;

    /// What `aggregation` computes over the records that the query's search, filters and tab match, for
    /// `user`, by the names of the columns that the table shows them, those of `withheld` left out, in
    /// the query that a typed [`Stat`](crate::widgets::Stat), [`Trend`](crate::widgets::Trend) or
    /// [`Partition`](crate::widgets::Partition) runs. A name that they don't see, or of a type that the
    /// aggregate doesn't read, is an `InvalidInput` under `column`, `date` or `by`.
    fn aggregate<'a>(
        &'a self,
        user: &'a U,
        query: TableQuery,
        aggregation: Aggregation,
        withheld: Vec<&'static str>,
    ) -> BoxFuture<'a, Aggregated>;

    /// The route keys of the records that the query's search, filters and tab match, but those that
    /// `except` names, at most `limit` of them, in key order. The sort and page are ignored, and so
    /// is a key of `except` that isn't one of the model's. A [`Selection`](crate::action::Selection)
    /// of every matching record resolves through it.
    ///
    /// # Errors
    ///
    /// A `422` when the query narrows the list by what the table doesn't read.
    fn matching_keys<'a>(
        &'a self,
        user: &'a U,
        query: TableQuery,
        except: Vec<String>,
        limit: u64,
    ) -> BoxFuture<'a, Vec<String>>;

    /// The names of the filters of `query` whose value the list of `user` doesn't read, which a page ignores.
    fn unread_filters<'a>(&'a self, user: &'a U, query: &'a TableQuery) -> BoxFuture<'a, Vec<String>>;

    /// The neighbours of the record whose key is `key`, the model's, in the list that `query` selects, for `user`
    /// or a guest: the nearest before and after it in the list's order whose View page, or edit page for an
    /// [`Operation::Edit`], the policy lets them open, and its place in the list, counted up to the table's
    /// [`count_limit`](crate::table::Table::count_limit) and 10,000 at most. Fails as the list does for who may
    /// not `view_any`.
    fn record_navigation<'a>(
        &'a self,
        user: Option<&'a U>,
        key: Value,
        query: TableQuery,
        operation: Operation,
    ) -> BoxFuture<'a, RecordNavigation>;

    /// The record of the View page as it shows it to `user`, or a guest, through the infolist, or else the form
    /// read-only, and which the HTTP API and the MCP server read too, with or without the page. `related`
    /// holds the resources of the [`entry_relations`](ResourceSchema::entry_relations)' related
    /// models, by relation: an entry shows only the related records of that resource's `query` scope,
    /// and none to a user whom its policy doesn't allow to `view_any`. A relation without a resource
    /// there loads all of its records. A guest's record offers no action.
    fn view_record<'a>(
        &'a self,
        user: Option<&'a U>,
        key: &'a str,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, Seen<PageReader>>;

    /// The records of `keys`, each with the relations and the aggregates that the View page's entries
    /// show, as [`view_record`](Self::view_record) reads one. It doesn't ask the policy about them. None
    /// when one of the relations can't be loaded, such as a required one whose record is gone.
    fn viewed_records<'a>(
        &'a self,
        user: &'a U,
        keys: &'a [String],
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, Option<ViewedRecords>>;

    /// The record of the edit page as it shows it to `user`.
    fn edit_record<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, Seen<PageReader>>;

    /// The states of the entries of the infolist's lazy section whose key is `section`, of the record
    /// whose key is `key`, which the View page loads once the section shows. The record is found and
    /// authorized, and its relations loaded through `related`, as for
    /// [`view_record`](Self::view_record).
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

    /// The version token (D24) of `record`, a record of the resource's model, which a record page
    /// sends with its form and compares as it saves: none for a resource that checks no versions, or
    /// isn't a resource of its own, as a relation manager isn't. A record of another model is a `500`.
    fn record_version<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Option<Value>> {
        let _ = record;
        Box::pin(async { Ok(None) })
    }

    /// The version token of `record` as its edit page and the API give it, and as a save compares it:
    /// its [`record_version`](Self::record_version), which the records of the form's has-many
    /// repeaters change too.
    fn page_version<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Option<Value>> {
        self.record_version(record)
    }

    /// The names among `shown`, what the form shows of `record`, whose values the resource's
    /// `mutate_before_fill` changed, such as one that it masks. None by default.
    fn changed_by_fill<'a>(
        &'a self,
        record: &'a ErasedRecord<'a>,
        shown: &'a Map<String, Value>,
    ) -> BoxFuture<'a, Vec<String>> {
        let _ = (record, shown);
        Box::pin(async { Ok(Vec::new()) })
    }

    /// The attributes `names` of `record`, a record of the resource's model, as the model serializes
    /// them, such as the foreign keys through which a client outside the panel's pages follows a
    /// record to its related ones. None by default. A record of another model is a `500`.
    fn record_attributes(&self, record: &ErasedRecord<'_>, names: &[&str]) -> laravel::Result<Map<String, Value>> {
        let _ = (record, names);
        Ok(Map::new())
    }

    /// The key of the record of `user`'s query scope whose column `column` holds `value`, which an
    /// import's relationship column writes. None when no record matches, when `value` isn't one the
    /// column holds, and when the model has no column `column`. Several matches are an error, and the
    /// row fails.
    fn find_key<'a>(&'a self, user: &'a U, column: &'a str, value: Value) -> BoxFuture<'a, Option<Value>> {
        let _ = (user, column, value);
        Box::pin(async { Ok(None) })
    }

    /// The keys among `keys`, primary keys as the discussions keep them, of the records that still
    /// exist, which `halogen:prune` keeps the messages of.
    fn existing_keys<'a>(&'a self, keys: &'a [String]) -> BoxFuture<'a, Vec<String>> {
        Box::pin(async move { Ok(keys.to_vec()) })
    }

    /// The related records that the table's relationship filter of the relation `relation` offers,
    /// at most [`OPTIONS_LIMIT`](crate::form::OPTIONS_LIMIT) of them, as the filter narrows and
    /// labels them. None by default, when the filter offers the related records by their title.
    fn relationship_filter_options(&self, _relation: &str) -> Option<RecordOptions> {
        None
    }

    /// The options that the table's filter `filter` finds on the server: those of `values` with
    /// their labels, when there are some, or else those that it finds for `search`. None by default,
    /// when the table has no such filter.
    fn filter_search_results<'a>(
        &'a self,
        filter: &'a str,
        search: &'a str,
        values: Vec<String>,
    ) -> BoxFuture<'a, Option<Vec<schema::SelectOption>>> {
        let _ = (filter, search, values);
        Box::pin(async { Ok(None) })
    }

    /// The related records that the table's relationship select column `column` offers, at most
    /// [`OPTIONS_LIMIT`](crate::form::OPTIONS_LIMIT) a page. None by default, when the table has no
    /// such column.
    fn relationship_column_options(&self, _column: &str) -> Option<RecordOptions> {
        None
    }

    /// The options that the related value of the field `field` offers `user` for the record whose route key is
    /// `record`, or for a new record without one, as a [`CheckboxList::related`](crate::form::CheckboxList::related)
    /// loads them. None when the form keeps no related value that offers options under `field`. A record outside
    /// the user's scope is a `404`, and one whose View and edit pages the policy keeps from them a `403`.
    fn related_options<'a>(
        &'a self,
        user: &'a U,
        field: &'a str,
        record: Option<&'a str>,
    ) -> BoxFuture<'a, Option<schema::CheckboxListOptions>> {
        let _ = (user, field, record);
        Box::pin(async { Ok(None) })
    }

    /// This resource's records as the options of another resource's relationship: the page of
    /// `options` among those of the user's query scope that it finds, ordered by their title, with
    /// their total (see [`RecordOptions`]).
    fn record_options<'a>(
        &'a self,
        user: &'a U,
        options: &'a RecordOptions,
    ) -> BoxFuture<'a, Paginator<schema::SelectOption>>;

    /// The options of the records whose keys are `keys` among those that `options` finds, without its
    /// search and its limit, for `user` or a guest, which one `in (..)` query reads: for each key, in order, its record's
    /// option, or none when there is no such record or the key isn't one of the model's.
    fn record_options_for<'a>(
        &'a self,
        user: Option<&'a U>,
        options: &'a RecordOptions,
        keys: &'a [Value],
    ) -> BoxFuture<'a, Vec<Option<schema::SelectOption>>>;

    /// The titles that the resource's write events give the records whose keys are `keys`, JSON values of the model's
    /// key, by key: of those in the scope of `user` alone, and of none that has no title. None by default.
    fn reported_titles<'a>(&'a self, user: &'a U, keys: &'a [Value]) -> BoxFuture<'a, Vec<schema::SelectOption>> {
        let _ = (user, keys);
        Box::pin(async { Ok(Vec::new()) })
    }

    /// Those of `keys`, JSON values of the model's key, that no record has, whoever may reach it, as text: none by
    /// default.
    fn missing_keys<'a>(&'a self, keys: &'a [Value]) -> BoxFuture<'a, Vec<String>> {
        let _ = keys;
        Box::pin(async { Ok(Vec::new()) })
    }

    /// Whether each record whose key is in `keys`, the model's keys as text, is among those that
    /// `options` finds, without its search and its limit, which one `in (..)` query counts. A key
    /// that isn't one of the model's is none.
    fn can_choose<'a>(&'a self, user: &'a U, options: &'a RecordOptions, keys: &'a [String]) -> BoxFuture<'a, bool>;

    /// For each of `keys`, JSON values of the model's key, the URL of the page of its record that
    /// `user` may open, as a [`url_to_related`](crate::table::TextColumn::url_to_related) cell links
    /// it: its edit page when the policy's `update` allows the record, or else its View page when
    /// `view` does, which one `in (..)` query reads. None for a record outside the user's scope,
    /// and by default.
    fn record_links<'a>(&'a self, user: &'a U, keys: &'a [Value]) -> BoxFuture<'a, Vec<Option<String>>> {
        let _ = user;
        Box::pin(async move { Ok(vec![None; keys.len()]) })
    }

    /// For each of `keys`, JSON values of the model's key, what names its record to `user` with the
    /// URL of the page that they may open, as [`record_links`](crate::record_links) gives it. None
    /// for a record that [`viewable_records`](Self::viewable_records) doesn't give, and by default.
    fn viewable_links<'a>(&'a self, user: &'a U, keys: &'a [Value]) -> BoxFuture<'a, Vec<Option<RecordLink>>> {
        let _ = user;
        Box::pin(async move { Ok(vec![None; keys.len()]) })
    }

    /// [`record_links`](Self::record_links) of the records whose route keys are `keys`.
    fn page_links<'a>(&'a self, user: &'a U, keys: &'a [String]) -> BoxFuture<'a, Vec<Option<String>>>;

    /// For each of `keys`, JSON values of the model's key, the URL that answers a peek at its record,
    /// which [`viewable_records`](Self::viewable_records) gives `user`. None for any other, and by
    /// default.
    fn peek_links<'a>(&'a self, user: &'a U, keys: &'a [Value]) -> BoxFuture<'a, Vec<Option<String>>> {
        let _ = user;
        Box::pin(async move { Ok(vec![None; keys.len()]) })
    }

    /// For each of `keys`, JSON values of the model's key, its record of `user`'s query scope when
    /// the policy's `view` allows it, or `update` for a policy without `view`, which one `in (..)`
    /// query reads. None for a record that they may not view, and by default.
    fn viewable_records<'a>(
        &'a self,
        user: &'a U,
        keys: &'a [Value],
    ) -> BoxFuture<'a, Vec<Option<ErasedRecord<'static>>>> {
        let _ = user;
        Box::pin(async move { Ok(keys.iter().map(|_| None).collect()) })
    }

    /// Whether a record may sit under the one whose key is `above`, a JSON value of the model's key, in a
    /// tree whose records nest under the one whose key their column `parent` holds: the record whose
    /// route key is `record`, or for none, one that isn't created yet. It may not sit under itself or a
    /// record of its own, nor make more levels than the `max_depth` of the table's
    /// [`tree`](crate::table::Table::tree). Every record of the model counts, whatever the query scope,
    /// with the rows locked until the write's transaction ends, so that no other save moves one while
    /// a write checks the tree.
    fn tree_takes<'a>(&'a self, parent: &'static str, record: Option<&'a str>, above: &'a Value)
    -> BoxFuture<'a, bool>;
}

/// A resource's writes of its records.
pub trait ResourceWrites<U>: Send + Sync + Sealed {
    /// Creates a record from `write`. `related` holds the resources of the relationships' related
    /// models, by foreign key column, as for [`update`](Self::update).
    fn store<'a>(
        &'a self,
        user: &'a U,
        write: Write,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, SavedRecord>;

    /// Creates a record from `write` as [`store`](Self::store) does, through `form`, a `Form` of the
    /// resource's model that a relationship select's create option form shows in place of the
    /// resource's own.
    fn store_with_form<'a>(
        &'a self,
        user: &'a U,
        form: &'a FormSpec,
        write: Write,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, SavedRecord> {
        let _ = (user, form, write, related);
        Box::pin(async { Err(laravel::abort_with(500, "the resource saves no form but its own")) })
    }

    /// Updates the record from `write`. When it names the version that the edit page's
    /// record had, and the record's version has changed since, another save overtook it: nothing is
    /// written, and the result is the [`Update::Conflict`] to merge (D24). One that names none is a `428`.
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
        write: Write,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, Update>;

    /// What [`store`](Self::store) would write from `write`, or [`update`](Self::update) when `key`
    /// names the record, as its event would carry it: it fails where the write would, by the policy,
    /// the form's lock and the rules, finds a version that another save overtook, and writes nothing.
    /// It runs the model's write in a transaction that it rolls back, with the resource's
    /// `mutate_before_*` hook alone of its hooks. A resource whose writes no transaction holds
    /// previews nothing, a `404`.
    fn preview<'a>(
        &'a self,
        user: &'a U,
        key: Option<&'a str>,
        write: Write,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, Preview> {
        let _ = (user, key, write, related);
        Box::pin(async { Err(laravel::abort(404)) })
    }

    /// Deletes `record`, a record of the resource's model, for `user`, as the resource deletes its
    /// records: through its `delete_record`, the model, or into the trash when it
    /// [soft-deletes](super::SoftDeletes) them, as a relation manager of the model deletes its rows.
    /// The caller runs the hooks and dispatches the events. A record of another model is a `500`.
    fn delete_model<'a>(&'a self, user: &'a U, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, ()> {
        let _ = user;
        Box::pin(async move {
            Err(laravel::Error::msg(format!(
                "the resource deletes none of the records of `{}`",
                record.resource()
            )))
        })
    }

    /// The form that the resource's saves write its records with, whose file fields tell the files that
    /// go with a deleted record. None for a resource that tells none.
    fn edit_form(&self) -> Option<EditForm<'_>> {
        None
    }

    /// Whether the resource [soft-deletes](super::SoftDeletes) its records.
    fn has_soft_deletes(&self) -> bool {
        false
    }

    /// The condition that keeps a record out of the trash, qualified by the model's table, which
    /// another resource's relationship aggregates filter the related records by: none for a resource
    /// that doesn't [soft-delete](super::SoftDeletes) its records.
    fn untrashed(&self) -> Option<laravel::db::Condition> {
        None
    }

    /// What a write changed in the columns of the resource's form, from `before` to `after`, two
    /// records of the resource's model, as its write events carry it (D25), for a relation manager's
    /// run on the related records. None for a resource that reports no changes. A record of another
    /// model is a `500`.
    fn changes(&self, before: &ErasedRecord<'_>, after: &ErasedRecord<'_>) -> laravel::Result<Vec<FieldChange>> {
        let _ = (before, after);
        Ok(Vec::new())
    }

    /// The title of `record`, a record of the resource's model, as its write events carry it, for a relation manager's
    /// run on the related records. None for a resource that reports none. A record of another model is a `500`.
    fn title(&self, record: &ErasedRecord<'_>) -> laravel::Result<Option<String>> {
        let _ = record;
        Ok(None)
    }

    /// The route keys among `keys` of the records in the trash that the policy's `restore` lets
    /// `user` restore, within the user's query scope. None for a resource that doesn't soft-delete
    /// its records.
    fn restorable<'a>(&'a self, user: &'a U, keys: &'a [String]) -> BoxFuture<'a, Vec<String>> {
        let _ = (user, keys);
        Box::pin(async { Ok(Vec::new()) })
    }

    /// Whether the policy's `restore` lets `user` take each record of `keys`, within the user's query
    /// scope, out of the trash that a delete would put it in. False for a resource that doesn't
    /// soft-delete its records.
    fn may_restore<'a>(&'a self, user: &'a U, keys: &'a [String]) -> BoxFuture<'a, bool> {
        let _ = (user, keys);
        Box::pin(async { Ok(false) })
    }

    /// Restores the record in the trash whose route key is `key`, as
    /// [`RestoreAction`](crate::action::RestoreAction) does, with the record locked until the
    /// transaction that the caller runs it in ends (see
    /// [`transaction`](ResourceActions::transaction)): a record outside the user's query scope or the
    /// trash is a `404`, and one that the policy's `restore` refuses a `403`. It answers the record's
    /// title, which the toast names.
    fn restore<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, Option<String>> {
        let _ = (user, key);
        Box::pin(async { Err(laravel::abort(404)) })
    }

    /// Puts the records of the user's query scope in order from `input`, as a
    /// [`reorderable`](crate::table::Table::reorderable) table keeps it: each record whose position
    /// changes is written through the model's mass update of its position column, which runs no
    /// model hooks, and dispatches [`RecordUpdated`](crate::events::RecordUpdated), between the
    /// resource's `before_reorder` and `after_reorder`, in one transaction that locks the records.
    ///
    /// `input` holds `keys`, the route keys of every record of the scope in their new order. In a
    /// [`tree`](crate::table::Table::tree) it holds `key`, the one record that moves, `parent`, the one
    /// that it moves under or null, and `before`, the one there that it moves before or null. Another
    /// parent is [`update`](Self::update)d as a cell's value is, with `related` and the `version` of
    /// `input`, and the positions are those of the records under that parent.
    ///
    /// The policy's `reorder` and the table's `read_only_for` decide first, with a `403`. An `input` that
    /// isn't so, as with keys that repeat or are more than the table's selection holds, is a `422`, and
    /// a key that names no record of the scope a `404`. Keys that aren't every record of the scope, and
    /// a place that the tree doesn't have, write nothing and are [`Reordering::Changed`]. A resource
    /// whose table isn't reorderable is a `404`.
    fn reorder<'a>(
        &'a self,
        user: &'a U,
        input: Map<String, Value>,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, Reordering> {
        let _ = (user, input, related);
        Box::pin(async { Err(laravel::abort(404)) })
    }
}

/// What a resource's policy lets a user do, and the records it lets them reach.
pub trait ResourceAuthorization<U>: Send + Sync + Sealed {
    /// Whether the policy's `view_any` lets `user` list the records, or a guest when `user` is `None`,
    /// as a panel with [`guest_access`](crate::Panel::guest_access) asks.
    fn can_view_any<'a>(&'a self, user: Option<&'a U>) -> BoxFuture<'a, bool>;

    /// Whether the policy's `create` lets `user` create a record.
    fn can_create<'a>(&'a self, user: &'a U) -> BoxFuture<'a, bool>;

    /// Refuses `user` whom the policy's `create` doesn't let create a record, with the status and the message of the
    /// policy's denial.
    fn authorize_create<'a>(&'a self, user: &'a U) -> BoxFuture<'a, ()>;

    /// Whether the resource creates records, on a page or in its list's modal. One that leaves that out
    /// with `without_create_page` answers a create with a `404`.
    fn creates_records(&self) -> bool {
        true
    }

    /// Whether the resource has a create page, whose URL is a `404` without one. Every resource has
    /// one but a simple resource, which creates in its list's modal, a registration whose
    /// [`ResourceConfiguration`](crate::ResourceConfiguration) creates no records, and one that leaves
    /// it out with `without_create_page`.
    fn has_create_page(&self) -> bool {
        true
    }

    /// Whether the resource has a View page, whose URL is a `404` without one. Every resource has one
    /// but one that leaves it out with `without_view_page`. The HTTP API and the MCP server read a record
    /// without it, as the policy lets them.
    fn has_view_page(&self) -> bool {
        true
    }

    /// Whether the resource has an edit page, whose URL and save are a `404` without one. A simple
    /// resource has one in its list's modal.
    fn has_edit_page(&self) -> bool {
        true
    }

    /// Whether the policy lets `user` do what [`ResourceAbility`] tells with the resource's records:
    /// list them, as [`can_view_any`](Self::can_view_any) answers, create one, as
    /// [`can_create`](Self::can_create) answers, or export or import them. False for an export or an
    /// import that the resource doesn't have.
    fn can<'a>(&'a self, user: &'a U, ability: ResourceAbility) -> BoxFuture<'a, bool> {
        match ability {
            ResourceAbility::ViewAny => self.can_view_any(Some(user)),
            ResourceAbility::Create => self.can_create(user),
            ResourceAbility::Export | ResourceAbility::Import => Box::pin(async { Ok(false) }),
        }
    }

    /// Whether the policy lets `user` export or import the records whether or not the resource
    /// offers the export or the import, which a relation manager's own export and import ask of its
    /// related resource. An import needs the policy's `import`, or else its `create`, or with
    /// `is_update_only`, its `view_any`. As [`can`](Self::can) by default.
    fn policy_allows<'a>(&'a self, user: &'a U, ability: ResourceAbility, is_update_only: bool) -> BoxFuture<'a, bool> {
        let _ = is_update_only;
        self.can(user, ability)
    }

    /// The policy's method that [`policy_allows`](Self::policy_allows) asks the panel's hooks about for `ability`,
    /// such as `MeetupPolicy::import`, which [`AnyPanel::abilities`](crate::AnyPanel::abilities) lists under each
    /// resource whose relation manager exports or imports these records. None by default.
    fn policy_ability(&self, ability: ResourceAbility) -> Option<PolicyAbility> {
        let _ = ability;
        None
    }

    /// The abilities of the resource's policy that the panel checks, which
    /// [`AnyPanel::abilities`](crate::AnyPanel::abilities) lists: those that its pages, writes and
    /// built-in actions call, and the optional methods that the policy declares. None by default, as
    /// a relation manager's are its related resource's.
    fn abilities(&self) -> Vec<PolicyAbility> {
        Vec::new()
    }

    /// Whether the policy has a `view` of its own, which `update` stands for otherwise. False by
    /// default, as for a relation manager.
    fn declares_view(&self) -> bool {
        false
    }

    /// The policy's type, which tells the abilities that [`abilities`](Self::abilities) lists apart
    /// from another policy's of the same name. None by default.
    fn policy_type(&self) -> Option<TypeId> {
        None
    }

    /// Whether the policy's `reorder` lets `user` put the records of a
    /// [`reorderable`](crate::table::Table::reorderable) table in order. False for a table that isn't
    /// reorderable.
    fn can_reorder<'a>(&'a self, user: &'a U) -> BoxFuture<'a, bool> {
        let _ = user;
        Box::pin(async { Ok(false) })
    }

    /// Whether the policy lets `user` share their saved views of the list with the team: its
    /// optional `share_views` method, after `view_any`. False without the method.
    fn can_share_views<'a>(&'a self, user: &'a U) -> BoxFuture<'a, bool> {
        let _ = user;
        Box::pin(async { Ok(false) })
    }

    /// The record of `page`, its edit or View page by its route key, as the owner of the page's
    /// relation managers: one of the user's query scope, which the policy lets them `update` on the
    /// edit page and `view` on the View page, as the page itself requires. A key outside the scope,
    /// the list and the create page are a `404`, and a denial a `403`.
    fn owner<'a>(&'a self, user: &'a U, page: ResourcePage<'a, str>) -> BoxFuture<'a, ErasedRecord<'static>>;

    /// The records of `keys`, route keys, that `user` may read on their View pages, each with its key,
    /// as [`owner`](Self::owner) authorizes the View page's record: none for a key outside the user's
    /// query scope, nor for a record that the policy keeps from them.
    fn viewable<'a>(&'a self, user: &'a U, keys: &'a [String]) -> BoxFuture<'a, Vec<(String, ErasedRecord<'static>)>>;

    /// The record whose route key is `key`, read again inside the transaction of a write, locked until
    /// it ends, and authorized as [`owner`](Self::owner) authorizes the View page's: as another write
    /// left it, for a record page's save. A key outside the scope is a `404`, and a denial a `403`.
    fn locked_owner<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, ErasedRecord<'static>> {
        self.owner(user, ResourcePage::View(key))
    }

    /// Whether `record` is in the resource's trash, where only the pages of the record itself open. False
    /// for a resource without soft deletes, and for a relation manager.
    fn is_in_trash(&self, record: &ErasedRecord<'_>) -> laravel::Result<bool> {
        let _ = record;
        Ok(false)
    }

    /// The record whose route key is `key`, within the user's query scope, of which the policy is
    /// asked nothing, for a caller that asks it the ability that it needs, as an action that
    /// [`Panel::resources_with`](crate::Panel::resources_with) adds asks the one it names. A key
    /// outside the scope is a `404`, as is every key by default, as for a relation manager.
    fn record<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, ErasedRecord<'static>> {
        let _ = (user, key);
        Box::pin(async { Err(laravel::abort(404)) })
    }

    /// The record of [`record`](Self::record), read again inside the transaction of a write and
    /// locked until it ends. By default it is read as [`record`](Self::record) reads it, for records
    /// that no transaction holds, as a store's.
    fn locked_record<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, ErasedRecord<'static>> {
        self.record(user, key)
    }

    /// `query`, a query of the resource's model, narrowed to the query scope of `user` or a guest, as
    /// a relation manager of the model reads its records.
    fn scope(&self, user: Option<&U>, query: ModelQuery) -> ModelQuery;

    /// A query of the records that `user` reaches through the resource. None for a store's records, and by default.
    fn scoped_query(&self, user: &U) -> Option<ModelQuery> {
        let _ = user;
        None
    }

    /// As [`scope`](Self::scope), for a relation manager of `owner` over a nested resource, which no parent record
    /// binds: the records under `owner`, which the user has reached, or under another parent that the user reaches
    /// through `parent`, the resource that it nests under.
    fn scope_under(
        &self,
        user: Option<&U>,
        query: ModelQuery,
        parent: &dyn Resource<U>,
        owner: &ErasedRecord<'_>,
    ) -> ModelQuery {
        let _ = (parent, owner);
        self.scope(user, query)
    }

    /// What the policy says of `ability` on `record`, a record of the resource's model, as a relation
    /// manager of the model checks its records. A record of another model is a `500`.
    fn access<'a>(&'a self, user: &'a U, record: &'a ErasedRecord<'a>, ability: RecordAbility)
    -> BoxFuture<'a, Access>;

    /// Whether the policy lets `user`, or a guest when `user` is `None`, view `record`, a record of the resource's
    /// model, as another resource's page that shows its private files asks.
    fn can_view<'a>(&'a self, user: Option<&'a U>, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, bool>;

    /// Those of `scopes` that `user` can use on the resource through `accesses`: the policy lets them
    /// update or delete one of their latest records, or `authorize` lets them run an opened action. A
    /// token's scopes are offered by it to a user who may not create records. None by default.
    fn usable_scopes<'a>(
        &'a self,
        user: &'a U,
        accesses: &'a [&'a Exposure],
        scopes: BTreeSet<Scope>,
    ) -> BoxFuture<'a, BTreeSet<Scope>> {
        let _ = (user, accesses, scopes);
        Box::pin(async { Ok(BTreeSet::new()) })
    }

    /// What the policy's optional `revoke_ai_access` says of `user` seeing and revoking the AI access
    /// of `record`, a user of the panel, as an admin does from that user's View page: their personal
    /// access tokens and connected AI clients. Denied without the method, and for a record of
    /// another model than the resource's, which is a `500`.
    fn revoke_ai_access<'a>(&'a self, user: &'a U, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Access> {
        let _ = (user, record);
        Box::pin(async { Ok(Access::from(false)) })
    }
}

/// The runs of a resource's actions.
pub trait ResourceActions<U>: Send + Sync + Sealed {
    /// Runs `write` in one database transaction on the model's connection, whose own transactions
    /// inside it, such as an [`update`](ResourceWrites::update)'s, become savepoints: an error that
    /// `write` returns rolls it all back, and one that a write inside it returns rolls back that
    /// write alone.
    fn transaction<'a>(&'a self, write: BoxFuture<'a, ()>) -> BoxFuture<'a, ()>;

    /// Whether [`transaction`](Self::transaction) rolls back what `write` did on an error, as a
    /// database transaction does: a store-backed resource's runs the write as it is, so an
    /// [`atomic`](crate::ActionDefinition::atomic) bulk run can't promise every record or none.
    fn has_transactions(&self) -> bool {
        true
    }

    /// Dispatches [`RecordUpdated`](crate::events::RecordUpdated) for the save of a record page that
    /// left `before` as `after`: the changes of the columns of the resource's form, and those of
    /// `page`, the page's own fields' changes, whose names the resource's form doesn't have. A save
    /// that changes neither dispatches none.
    fn record_page_saved<'a>(
        &'a self,
        user: &'a U,
        before: &'a ErasedRecord<'a>,
        after: &'a ErasedRecord<'a>,
        page: Vec<FieldChange>,
    ) -> BoxFuture<'a, ()>;

    /// The record actions `actions`, which a page of `record` shows beside its edit and View pages, as
    /// `user` sees them: a [`RecordPage`](crate::RecordPage)'s header.
    fn header_on<'a>(
        &'a self,
        user: &'a U,
        actions: &'a ActionsSpec<U>,
        record: &'a ErasedRecord<'a>,
    ) -> BoxFuture<'a, PageHeader>;

    /// Dispatches the event of a run of `action` whose changes the panel can't compare, but those that
    /// the action reported, an action that the panel added to the resource or a form action: an
    /// [`ActionRan`](crate::events::ActionRan) on `record`, a
    /// [`BulkActionRan`](crate::events::BulkActionRan) on it for a bulk run, or a
    /// [`ResourceActionRan`](crate::events::ResourceActionRan) on none.
    fn ran_without_changes<'a>(
        &'a self,
        user: &'a U,
        action: &'a str,
        record: Option<&'a ErasedRecord<'a>>,
        is_bulk: bool,
    ) -> BoxFuture<'a, ()>;

    /// Runs the record action named `action`, one of the rows' or of the edit or View page's
    /// header, on the record whose route key is `key`, with the modal's `input`, and dispatches
    /// [`ActionRan`](crate::events::ActionRan). An unknown action is a `404`, as is a key outside the
    /// query scope, an action that the record doesn't offer the user is a `403` (see
    /// [`RecordAction::authorize`](crate::action::RecordAction::authorize)), a run over the action's
    /// rate limit is a `429`, and invalid input a `422`, as is a choice that a select of the modal
    /// doesn't offer the user. `related` is what [`ResourceWrites::store`] takes, for an action that
    /// writes the record through the form, as a [`ReplicateAction`](crate::action::ReplicateAction).
    ///
    /// The action runs in a transaction when the resource's writes do, on the record read again,
    /// locked until the transaction ends, and authorized again, so that a run that came first, such
    /// as a change of owner, can't leave it to a user who may no longer run it. For an
    /// action that [requires the version](crate::action::ActionDefinition::requires_version),
    /// `version` is the record's version as the page or the row showed it: a record whose version
    /// differs is a `409` before the action runs, and a run that names none a `428`. Any other action
    /// checks the version that its run names, as a delete does.
    fn run_action<'a>(
        &'a self,
        user: &'a U,
        key: &'a str,
        action: &'a str,
        input: RunInput,
        version: &'a ExpectedVersion,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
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
        input: RunInput,
    ) -> BoxFuture<'a, ActionResult> {
        let _ = (user, action, input);
        Box::pin(async { Err(laravel::abort(404)) })
    }

    /// Checks that the row of the record whose route key is `key` shows the action named `action`
    /// enabled: a `403` where its `visible_with` or `disabled_with` says otherwise. It doesn't ask the
    /// policy, which the read or the write that follows asks.
    fn check_row_action<'a>(&'a self, user: &'a U, key: &'a str, action: &'a str) -> BoxFuture<'a, ()>;

    /// What the modal of the record action named `action` shows of the record whose route key is
    /// `key`, which the modal reads as it opens (see `ActionsSpec::modal`): a footer action's reads
    /// `input`, its parent's input. The record and the action are found and authorized as for
    /// [`run_action`](Self::run_action). None by default, which is a `404`.
    fn action_modal<'a>(
        &'a self,
        user: &'a U,
        key: &'a str,
        action: &'a str,
        input: Option<Map<String, Value>>,
    ) -> BoxFuture<'a, schema::ActionModal> {
        let _ = (user, key, action, input);
        Box::pin(async { Err(laravel::abort(404)) })
    }

    /// The page that shows the action named `action`, which its address opens the action's modal on: the
    /// list for an action of the rows, of the table's toolbar or of the list's header, and else the
    /// create, the edit or the View page whose header holds it. `None` by default, as for a relation
    /// manager.
    fn action_page<'a>(&self, on: RunsOn<'a>, action: &str) -> Option<ResourcePage<'a, str>> {
        let _ = (on, action);
        None
    }

    /// The form of the modal of the action named `action`, which a request about the modal's fields
    /// reads, such as an upload's, a live field's or a select's options. The record and the action are
    /// found and authorized as for [`run_action`](Self::run_action) and
    /// [`run_record_less_action`](Self::run_record_less_action). A bulk action's run asks the policy
    /// about each record, and such a request names none, so it needs `view_any` alone. An action
    /// without a form is a `404`.
    fn action_form<'a>(&'a self, user: &'a U, on: RunsOn<'a>, action: &'a str) -> BoxFuture<'a, &'a FormSpec>;

    /// The forms of the modals of every action that the resource places, their footer actions'
    /// included, by the action's name: the panel's boot asks for the resource of each model that
    /// their relationship selects choose records of.
    fn modal_forms(&self) -> Vec<(&str, &FormSpec)>;

    /// Runs the bulk action named `action` on the records whose route keys are `keys`, with the
    /// modal's `input`, loading them a hundred at a time. Each record gets its own transaction, in
    /// which it is read again, locked, and checked again against the action, as
    /// [`run_action`](Self::run_action) does, and its own
    /// [`BulkActionRan`](crate::events::BulkActionRan), so that a record whose run fails leaves the
    /// others written. An unknown action is a `404`, a run over the action's rate limit a `429`, and
    /// invalid input a `422`, as for `run_action`. The outcome holds each of `keys` once: invalid keys,
    /// keys outside the query scope and records that the action doesn't allow are rejected, and
    /// records whose run fails failed, rather than failing the run. For an action that requires
    /// versions, `versions` holds the rows' versions as the list showed them, by route key, and a
    /// record whose version differs or is missing is rejected as changed since the user selected it.
    fn run_bulk_action<'a>(
        &'a self,
        user: &'a U,
        action: &'a str,
        keys: &'a [String],
        versions: BTreeMap<String, ExpectedVersion>,
        input: RunInput,
    ) -> BoxFuture<'a, BulkOutcome>;

    /// What the bulk action named `action` would take of the records whose route keys are `keys`,
    /// read and checked as [`run_bulk_action`](Self::run_bulk_action) reads and checks them, without
    /// running it. An unknown action is a `404`.
    fn check_bulk_action<'a>(&'a self, user: &'a U, action: &'a str, keys: &'a [String]) -> BoxFuture<'a, BulkCheck>;

    /// The run of the record action named `undo` on the record whose route key is `key` and whose page is
    /// at `url`, under the toast of a run that it undoes (see [`ActionResult::undo`]): none when the
    /// record, as the run left it, doesn't offer it to `user`.
    ///
    /// # Errors
    ///
    /// Fails when the resource has no such record action, or one that a toast can't run.
    fn undo_offer<'a>(
        &'a self,
        user: &'a U,
        key: &'a str,
        url: &'a str,
        undo: &'a str,
    ) -> BoxFuture<'a, Option<NotificationAction>>;

    /// Queues `run`, a queued action's run that the request checked, as a batch of the panel's
    /// notification store's jobs (see [`QueuedActions`](crate::action::QueuedActions)), planned by
    /// its action, follows it among `user`'s runs, and answers the batch's ID. A `404` for a
    /// resource without queued actions.
    fn queue_run<'a>(&'a self, user: &'a U, run: QueuedRun) -> BoxFuture<'a, BatchId> {
        let _ = (user, run);
        Box::pin(async { Err(laravel::abort(404)) })
    }
}

/// What an action runs on, as the request that runs it says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunsOn<'a> {
    /// The record whose route key it is.
    Record(&'a str),
    /// No record, as an action of a page's header or of the table's toolbar.
    NoRecord,
    /// The table's selected records.
    Selection,
}

/// A resource's export, which its `fn export` configures.
pub trait ResourceExports<U>: Send + Sync + Sealed {
    /// The export of the records that the request's query selects, in its sort, or of those of the
    /// selection among them, as the file of the columns and the kind that it chooses of those that
    /// `user` may see. A `403` when the policy doesn't let `user` export them, and a `422` for a
    /// column or a kind of file that the export doesn't offer.
    fn export<'a>(&'a self, user: &'a U, request: ExportRequest) -> BoxFuture<'a, Option<Export>>;

    /// Queues [`export`](Self::export): a job that plans it on ranges of the list's order, away from
    /// the request, since it reads the key of every record, then dispatches it as a queue batch: one
    /// job for each range of at most [`RANGE_ROWS`](crate::export::RANGE_ROWS) records, then a
    /// callback that writes the file and notifies `user`, and deletes the jobs' parts. The plan and
    /// each job check the panel's access rule and the export's ability again, and a plan that fails
    /// notifies `user` and deletes its ranges.
    fn queue_export<'a>(&'a self, user: &'a U, export: QueuedExport) -> BoxFuture<'a, ()>;

    /// Plans `export`, which the job of [`queue_export`](Self::queue_export) runs, once the export's
    /// ability still lets `user` in: freezes its records' keys in ranges and dispatches its batch.
    fn queue_export_batch<'a>(&'a self, user: &'a U, export: QueuedExport) -> BoxFuture<'a, ()>;

    /// Writes the part of `export`'s job `chunk`, the records of its range, once the export's ability
    /// still lets `user` in, with the columns they see.
    fn export_chunk<'a>(&'a self, user: &'a U, export: &'a QueuedExport, chunk: u64) -> BoxFuture<'a, ()>;

    /// The form of the options that the export's dialog asks for, if any.
    fn options_form(&self) -> Option<&OptionsForm>;

    /// The disk that the export's `file_disk` named, if any, which holds its queued files.
    fn export_file_disk(&self) -> Option<&str>;

    /// The media type of the export's files that end in `extension`, which a queued export's
    /// download sends, when one of the formats that the export offers writes them.
    fn export_content_type(&self, extension: &str) -> Option<&'static str>;

    /// Whether the export may run over a queue batch whatever the list's size, as a `queued` export
    /// and one that offers an XLSX file do, so that the panel needs database notifications to boot.
    fn has_queued_export(&self) -> bool;
}

/// A resource's CSV import, which its `fn import` configures.
pub trait ResourceImports<U>: Send + Sync + Sealed {
    /// The import's configuration.
    fn importer(&self) -> Option<&Importer>;

    /// Writes one row of an import, `input`: updates the record of `user`'s query scope that the
    /// import's `resolve_record` column finds, by the value that its field writes, as
    /// [`update`](ResourceWrites::update) does, with the columns that the file has alone, or else
    /// creates one with the import's `fill_on_create` values as [`store`](ResourceWrites::store) does,
    /// with the same policy checks, validation, hooks and write events. The import's columns are
    /// written even when the form shows their fields disabled or read-only, as a URL "set on import";
    /// a field that the user may not see or change, or that a condition hides, still writes nothing.
    /// Answers whether it wrote a record: an `update_only` import writes nothing when no record
    /// matches. A row of a queued import, `imported`, is recorded in
    /// [`IMPORTED_ROWS_TABLE`](crate::import::IMPORTED_ROWS_TABLE) in the transaction of its write.
    fn import_row<'a>(
        &'a self,
        user: &'a U,
        input: Map<String, Value>,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
        imported: Option<ImportedRow<'a>>,
    ) -> BoxFuture<'a, bool> {
        self.import_row_filling(user, input, Map::new(), related, imported)
    }

    /// Writes one row of an import as [`import_row`](Self::import_row) does, with `fills` beside the
    /// import's `fill_on_create` values when it creates a record: what the options that the user chose
    /// in the import's dialog write.
    fn import_row_filling<'a>(
        &'a self,
        user: &'a U,
        input: Map<String, Value>,
        fills: Map<String, Value>,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
        imported: Option<ImportedRow<'a>>,
    ) -> BoxFuture<'a, bool>;

    /// Which of the rows `lines` of the import `import` were written, as
    /// [`IMPORTED_ROWS_TABLE`](crate::import::IMPORTED_ROWS_TABLE) records them.
    fn imported_lines<'a>(&'a self, import: &'a str, lines: Range<u64>) -> BoxFuture<'a, Vec<u64>>;

    /// Deletes the record of the rows of `imports`, the IDs of the imports that started before the
    /// panel's retention: those of the runs that failed and were never retried, whose files
    /// `halogen:prune` deletes next.
    fn prune_imported_rows<'a>(&'a self, imports: &'a [String]) -> BoxFuture<'a, ()>;

    /// Starts `import` as `user` on the resource's [`DurableImport`](crate::import::DurableImport)
    /// workflow, which writes its rows in queue batches and notifies `user`, and returns the run's ID.
    /// Refuses the file while another import of `user`'s into the resource is running.
    fn queue_import<'a>(&'a self, user: &'a U, import: QueuedImport) -> BoxFuture<'a, RunId>;

    /// Whether the database of the resource's model, where its imports record their rows, has
    /// [`IMPORTED_ROWS_TABLE`](crate::import::IMPORTED_ROWS_TABLE), which `halogen:doctor` checks.
    fn has_imported_rows_table(&self) -> BoxFuture<'_, bool>;

    /// The name of the connection that the resource's model reads, the default connection's when it
    /// names none, which `halogen:doctor` reports a missing [`IMPORTED_ROWS_TABLE`](crate::import::IMPORTED_ROWS_TABLE)
    /// once for.
    fn imported_rows_connection(&self) -> Option<&'static str>;
}

/// A resource's records in the panel's global search, as `globally_searchable_attributes` opts it in
/// (see [`global_search`](crate::global_search)).
pub trait ResourceGlobalSearch<U>: Send + Sync + Sealed {
    /// The resource's place among the globally searched resources, as `global_search_sort` sets it,
    /// before the panel's order.
    fn global_search_sort(&self) -> Option<i32>;

    /// The records that `search` finds for `user`, under the resource's plural model label: none
    /// when the policy doesn't let `user` `view_any` its records, in which case no query runs, or the
    /// search holds no term. The query reads the records of the resource's `query` scope that match
    /// each term in one of the searchable columns that `user` may see, then the resource's
    /// `modify_global_search_query`, up to its results limit, the most relevant to a full-text
    /// search first and then those of the highest keys, and keeps each record that the policy
    /// lets `user` `view` or `update`, linked to its Edit page, or else its View page, unless the
    /// resource's `global_search_result_url` gives another. A record without a page and without that
    /// URL is left out. A nested resource finds none here: its records are found under their parent
    /// records, through [`search_nested`](Self::search_nested).
    fn search<'a>(
        &'a self,
        user: &'a U,
        search: SearchText<'a>,
    ) -> BoxFuture<'a, Option<schema::GlobalSearchResultGroup>>;

    /// The records that `search` finds for `user` as [`search`](Self::search) finds them, for a
    /// nested resource whose parent records are those of `parent`, the panel's resource of its
    /// parent model: those under a parent record of `parent`'s query scope that its policy lets
    /// `user` `view`, each linked under its parent record. None by default, as for a resource that
    /// isn't nested.
    fn search_nested<'a>(
        &'a self,
        user: &'a U,
        search: SearchText<'a>,
        parent: &'a dyn Resource<U>,
    ) -> BoxFuture<'a, Option<schema::GlobalSearchResultGroup>> {
        let _ = (user, search, parent);
        Box::pin(async { Ok(None) })
    }

    /// The records that `search` finds for `user` as [`search`](Self::search) finds them, by route
    /// key, for a client outside the panel's pages, which searches no model column of `withheld`,
    /// since a match would tell its value. None by default, as for a nested resource, whose records
    /// such a client reaches under their parent.
    fn search_records<'a>(
        &'a self,
        user: &'a U,
        search: SearchText<'a>,
        withheld: &'a [&'static str],
    ) -> BoxFuture<'a, Vec<FoundRecord>> {
        let _ = (user, search, withheld);
        Box::pin(async { Ok(Vec::new()) })
    }
}

/// Whose a resource's records are in a panel with tenants.
pub trait ResourceTenancy: Send + Sync + Sealed {
    /// Whose the records are, as `tenant` and `tenant_ownership_relationship`, or
    /// `without_tenant_scope`, declare it: the panel's boot checks it against the panel's tenants.
    fn tenant_ownership(&self) -> TenantOwnership;

    /// The condition of the request's tenant's records, which a list of records that the tenants share counts of the
    /// resource's. None for a resource that no tenant owns.
    fn tenant_condition(&self) -> Option<laravel::db::Condition>;

    /// Whether the resource's pages and writes need the tenant's subscription, as
    /// `#[halogen::resource(.., requires_tenant_subscription = true)]` says, or `= false` as an
    /// exception under the panel's
    /// [`requires_tenant_subscription`](crate::Panel::requires_tenant_subscription). None follows the
    /// panel.
    fn requires_tenant_subscription(&self) -> Option<bool>;
}

/// A resource's records' timelines in the panel's activity log, which records the resource's writes.
pub trait ResourceActivityLog<U>: Send + Sync + Sealed {
    /// The primary key of `record`, as the activity log keeps it, when the policy's `view_activity`,
    /// or else its `view`, lets `user` see the record's timeline. None when it doesn't.
    fn activity_subject<'a>(&'a self, user: &'a U, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Option<String>>;

    /// What `user` may reach of the records whose primary keys, as the activity log keeps them, are
    /// `keys`, in their order: the View page of each whose entries the policy's `view` and
    /// `view_activity` let them read. A record of a nested resource is one under a record of `parent`,
    /// the resource that it nests under, whose policy lets `user` `view` it.
    fn activity_reach<'a>(
        &'a self,
        user: &'a U,
        keys: &'a [String],
        parent: Option<&'a dyn Resource<U>>,
    ) -> BoxFuture<'a, Vec<ActivityReach>>;

    /// Whether Restore puts back the old values that the records' timelines kept, as
    /// `#[halogen::resource(.., restorable)]` says.
    fn is_restorable(&self) -> bool;
}

/// What the resource's code declares, which `halogen:mcp` tells a coding agent.
#[cfg(feature = "dev-mcp")]
pub trait ResourceDevelopment<U>: Send + Sync + Sealed {
    /// The model's type, such as `Post`.
    fn model_name(&self) -> &'static str;

    /// Each ability of the policy with the method that decides it, such as `PostPolicy::create`.
    fn policy(&self) -> Vec<(&'static str, String)>;

    /// The table with the columns that only some users see, the methods that decide who sees or
    /// changes each component, and the JSON Schemas of what the resource takes.
    fn declaration(&self) -> ResourceDeclaration;

    /// The panel's user whose key is `key`, or none when the users' type isn't a model.
    fn find_user<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Option<U>>;
}

/// The discussion that each record of a resource has on its View and edit pages.
pub trait ResourceDiscussions<U>: Send + Sync + Sealed {
    /// The discussion of the record that `key` names, when the record is in `user`'s scope and the
    /// policy's `view` lets them read it, with what else the policy lets them do there. None when
    /// they may not read it.
    fn discussion<'a>(&'a self, user: &'a U, key: DiscussionKey<'a>) -> BoxFuture<'a, Option<RecordDiscussion>>;

    /// The discussion of `record`, a record of the user's scope, as [`discussion`](Self::discussion) of
    /// its key is.
    fn discussion_of<'a>(
        &'a self,
        user: &'a U,
        record: &'a ErasedRecord<'a>,
    ) -> BoxFuture<'a, Option<RecordDiscussion>>;

    /// The labels of the fields that the assistant reads in the discussion of a record, or none where
    /// nobody asks it there, as the resource's `ai` says.
    fn discussion_reads(&self) -> Option<Vec<String>>;

    /// Runs `write` in a transaction that holds the record of `user`'s scope whose route key is `key`.
    ///
    /// # Errors
    ///
    /// A `404` when the user's scope has no such record, and what `write` fails with.
    fn while_held<'a>(
        &'a self,
        user: &'a U,
        key: &'a str,
        write: BoxFuture<'a, (String, String)>,
    ) -> BoxFuture<'a, (String, String)>;

    /// What those fields hold on the record of `user`'s scope whose primary key is `key`: the label of
    /// each and its value in words, none for a blank one.
    ///
    /// # Errors
    ///
    /// A `404` when the user's scope has no such record.
    fn discussion_values<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, Vec<(String, Option<String>)>>;
}

mod sealed {
    // Halogen's own resources alone implement the capabilities: what `#[halogen::resource]` declares, a store's
    // resource and a resource with a panel's additions.
    pub trait Sealed {}
}

pub(crate) use sealed::Sealed;
