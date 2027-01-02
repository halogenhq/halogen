// Traits, so that the compiler rejects a misspelt hook or a wrong signature.

use std::future::Future;

use laravel::db::Builder;
use laravel::routing::RouteModel;

use crate::action::{Actions, BulkActions, Input, UrlAction};
use crate::ai::AiAccess;
use crate::api::ApiAccess;
use crate::entries::Infolist;
use crate::export::ExportAction;
use crate::form::{Form, FormData, Operation, Rules};
use crate::i18n::Label;
use crate::import::ImportAction;
use crate::navigation::Badge;
use crate::notification::Notification;
use crate::relation_manager::{HeaderActions, RelationManagers};
use crate::resource::{Lens, RecordLessPage, ResourceConfiguration};
use crate::schema::PageHeading;
use crate::store::declaration::StoreResource;
use crate::table::Table;
use crate::widgets::Widgets;
use crate::{ModelResource, ResourcePage, SubNavigation};

/// The hooks of a resource over a model, which `#[halogen::resource]` goes on:
///
/// ```ignore
/// #[halogen::resource(model = Post, policy = PostPolicy)]
/// impl halogen::ResourceHooks for PostResource {
///     fn form(form: Form<Post>) -> Form<Post> {
///         form.components([TextInput::new(Post::title).required()])
///     }
///
///     fn table(table: Table<Post>) -> Table<Post> {
///         table.columns([TextColumn::new(Post::title).searchable()])
///     }
///
///     async fn before_save(post: &Post, _input: &(), user: &User) -> laravel::Result<()> {
///         Ok(())
///     }
/// }
/// ```
///
/// The attribute declares the associated types from its arguments: `Input` from `input = ..`,
/// `Configuration` from `configuration = ..` and `Parent` from a nested resource's `parent = ..`, each
/// `()` without it. It reads `form`, `table`, `configured_table`, `lenses`, `infolist`, `export` and
/// `rules` for the columns and relations they name. Any method that isn't a hook belongs in an `impl`
/// of its own.
///
/// A resource that declares neither `form` nor `table` has no pages, and reaches its users through
/// the HTTP API, the MCP server and the application's code alone. Its records read as the type that
/// `representation = ..` names, and a write takes the whole of its `input = ..`, which validates
/// itself and fills the record:
///
/// ```ignore
/// #[halogen::resource(model = Webhook, policy = WebhookPolicy, representation = WebhookView, input = WebhookInput)]
/// impl halogen::ResourceHooks for WebhookResource {
///     fn api() -> ApiAccess<Self> {
///         ApiAccess::read().create().update().delete()
///     }
/// }
/// ```
///
/// Each create and save hook runs inside the write's transaction, when the write has one, and its
/// error halts the write. Read the [resource guide](https://halogenhq.dev/rust/docs/0.x/resources/lifecycle-hooks)
/// for when each one runs.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a resource",
    label = "no `impl halogen::ResourceHooks` for this type",
    note = "add `#[halogen::resource(model = .., policy = ..)]` to an `impl halogen::ResourceHooks for {Self}` block"
)]
pub trait ResourceHooks: ModelResource + Sized {
    /// The extra input that the form sends beside its model's columns, as `input = PostInput`
    /// declares it, which the create and save hooks take, or the whole input of a resource without
    /// pages. `()` without one.
    type Input: Input;

    /// The configuration of each registration of the resource, as `configuration = Shelf` declares
    /// it, which `query`, `configured_table`, `index_header_actions` and the headings take. `()`
    /// without one.
    type Configuration: ResourceConfiguration;

    /// The parent resource's model of a nested resource, as `parent = MeetupResource` declares it,
    /// which `navigation_badge` takes. `()` for a resource that isn't nested.
    type Parent: Send + Sync + 'static;

    /// The create and edit form, built on `form`. Without it, a resource with a `table` has a form
    /// without fields, as one whose records no one types.
    fn form(form: Form<Self::Model>) -> Form<Self::Model> {
        form
    }

    /// The list's table, built on `table`, which a resource with pages declares.
    fn table(table: Table<Self::Model>) -> Table<Self::Model> {
        table
    }

    /// The list's table of the registration that `configuration` configures, built on `table`, as an
    /// archive leaves out the tabs of the whole shelf. The resource's `table` by default.
    fn configured_table(table: Table<Self::Model>, configuration: &Self::Configuration) -> Table<Self::Model> {
        let _ = configuration;
        Self::table(table)
    }

    /// Other lists of the records, each with a table and a query of its own and a page at
    /// `{resource}/lenses/{name}`. None by default. A nested resource has none.
    fn lenses() -> Vec<Lens<Self::Model>> {
        Vec::new()
    }

    /// What the View page shows, built on `infolist`. Without it, the View page shows the form
    /// read-only.
    fn infolist(infolist: Infolist<Self::Model>) -> Infolist<Self::Model> {
        infolist
    }

    /// The export of the list's records, which the list's header or toolbar shows with
    /// `add_export()`. Without it, the resource exports nothing.
    fn export(action: ExportAction<Self::Model>) -> ExportAction<Self::Model> {
        action
    }

    /// The import of records from a file, which the list's header or toolbar shows with
    /// `add_import()`. Without it, the resource imports nothing.
    fn import(action: ImportAction<Self::Model>) -> ImportAction<Self::Model> {
        action
    }

    /// The rules that the form's input meets beyond its fields' own, for `user`, and on an edit for
    /// `record`. None by default.
    fn rules(user: &Self::User, record: Option<&Self::Model>) -> Rules<Self::Model> {
        let _ = (user, record);
        Rules::new()
    }

    /// Narrows every query of the resource to the records that `user`, or a guest with `None`,
    /// reaches, under the registration's `configuration`. A resource that no guest reaches returns
    /// [`reaches_nothing`](crate::reaches_nothing) for `None`. Every record by default.
    #[doc(alias = "get_eloquent_query")]
    fn query(
        query: Builder<Self::Model>,
        user: Option<&Self::User>,
        configuration: &Self::Configuration,
    ) -> Builder<Self::Model> {
        let _ = (user, configuration);
        query
    }

    /// The actions of each row. Without it, a row's menu shows Edit and Delete.
    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
    }

    /// The actions on the selected rows. Without it, the toolbar offers Delete.
    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions
    }

    /// The actions in the list's header, in the registration that `configuration` configures. Without
    /// it, the header shows the import and the export that the resource configures, unless the toolbar
    /// shows them.
    fn index_header_actions(actions: Actions<Self>, configuration: &Self::Configuration) -> Actions<Self> {
        let _ = configuration;
        actions
    }

    /// The actions in the create page's header. None by default.
    fn create_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
    }

    /// The actions in the edit page's header. Without it, the header shows Delete, and View
    /// unless `record_sub_navigation` lists the View page. A simple resource's edit modal shows none.
    fn edit_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
    }

    /// The actions in the View page's header. Without it, the header shows Edit,
    /// unless `record_sub_navigation` lists the edit page.
    fn view_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
    }

    /// The relation managers under the record's form, as tabs. None by default.
    #[doc(alias = "get_relations")]
    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers
    }

    /// The record's pages in its sub-navigation, beside its edit and View pages. None by default.
    fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
        pages
    }

    /// The widgets above the list. None by default.
    fn header_widgets(widgets: Widgets<Self::User>) -> Widgets<Self::User> {
        widgets
    }

    /// The widgets below the list. None by default.
    fn footer_widgets(widgets: Widgets<Self::User>) -> Widgets<Self::User> {
        widgets
    }

    /// What the resource opens to AI, the assistant and the clients of the panel's MCP server: nothing
    /// by default. `AiAccess::read()` opens its reads under the policies.
    fn ai() -> AiAccess<Self> {
        AiAccess::undeclared()
    }

    /// What the resource opens to the panel's HTTP API: nothing by default.
    fn api() -> ApiAccess<Self> {
        ApiAccess::none()
    }

    /// The badge of the resource's sidebar item for `user`, such as a count, which loads after the
    /// page. A nested resource's badge shows on its list's item in the `parent` record's
    /// sub-navigation. None by default.
    fn navigation_badge(
        user: &Self::User,
        parent: &Self::Parent,
    ) -> impl Future<Output = laravel::Result<Option<Badge>>> + Send {
        let _ = (user, parent);
        async { Ok(None) }
    }

    /// The heading of the list or the create page for `user`, under the registration's
    /// `configuration`, which loads no record. The resource's labels by default.
    fn page_heading(
        page: RecordLessPage,
        user: &Self::User,
        configuration: &Self::Configuration,
    ) -> impl Future<Output = laravel::Result<PageHeading>> + Send {
        let _ = (page, user, configuration);
        async { Ok(PageHeading::default()) }
    }

    /// The heading of `record`'s edit page, for [`Operation::Edit`], or View page, for
    /// [`Operation::View`], for `user`, under the registration's `configuration`, beside
    /// `page_heading`, which words the list and the create page. The resource's labels and the
    /// record's title by default.
    fn record_heading(
        operation: Operation,
        record: &Self::Model,
        user: &Self::User,
        configuration: &Self::Configuration,
    ) -> impl Future<Output = laravel::Result<PageHeading>> + Send {
        let _ = (operation, record, user, configuration);
        async { Ok(PageHeading::default()) }
    }

    /// The title of `record` on its pages, in its breadcrumbs and in its row. Without it, the record's
    /// title is the value of its `record_title_attribute`, or else its route key.
    fn record_title(record: &Self::Model) -> String {
        let _ = record;
        String::new()
    }

    /// Runs before a record is created by `user`, with the form's extra `input`.
    fn before_create(input: &Self::Input, user: &Self::User) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (input, user);
        async { Ok(()) }
    }

    /// Runs once `record` is created, with the form's extra `input`.
    fn after_create(
        record: &Self::Model,
        input: &Self::Input,
        user: &Self::User,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (record, input, user);
        async { Ok(()) }
    }

    /// Runs before `record` is saved, as it was before the save.
    fn before_save(
        record: &Self::Model,
        input: &Self::Input,
        user: &Self::User,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (record, input, user);
        async { Ok(()) }
    }

    /// Runs once `record` is saved.
    fn after_save(
        record: &Self::Model,
        input: &Self::Input,
        user: &Self::User,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (record, input, user);
        async { Ok(()) }
    }

    /// Runs before `record` is deleted.
    fn before_delete(record: &Self::Model, user: &Self::User) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (record, user);
        async { Ok(()) }
    }

    /// Runs once `record` is deleted, with a copy of it as it was.
    fn after_delete(record: &Self::Model, user: &Self::User) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (record, user);
        async { Ok(()) }
    }

    /// Runs before `record` leaves the trash, on every way to restore it, in a transaction of its own that an
    /// error rolls back. Needs `soft_deletes`.
    fn before_restore(record: &Self::Model, user: &Self::User) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (record, user);
        async { Ok(()) }
    }

    /// Runs once `record` is out of the trash, in the restore's transaction. Needs `soft_deletes`.
    fn after_restore(record: &Self::Model, user: &Self::User) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (record, user);
        async { Ok(()) }
    }

    /// Runs before `record` is deleted from the trash for good, which `before_delete` doesn't, since it ran
    /// as the record went there. Needs `soft_deletes`.
    fn before_force_delete(
        record: &Self::Model,
        user: &Self::User,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (record, user);
        async { Ok(()) }
    }

    /// Runs once `record` is deleted from the trash for good, with a copy of it as it was. Needs
    /// `soft_deletes`.
    fn after_force_delete(record: &Self::Model, user: &Self::User) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (record, user);
        async { Ok(()) }
    }

    /// Runs before the user puts `records` in a reorderable table's order: every record of the resource's
    /// scope, or in a tree those under the one parent, which already has the record that moved there.
    fn before_reorder(records: &[Self::Model], user: &Self::User) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (records, user);
        async { Ok(()) }
    }

    /// Runs once `records` hold their new positions.
    fn after_reorder(records: &[Self::Model], user: &Self::User) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (records, user);
        async { Ok(()) }
    }

    /// Changes the form's valid values before a create writes them.
    fn mutate_before_create(
        data: &mut FormData<Self::Model>,
        input: &Self::Input,
        user: &Self::User,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (data, input, user);
        async { Ok(()) }
    }

    /// Changes the form's valid values before a save writes them to `record`.
    fn mutate_before_save(
        data: &mut FormData<Self::Model>,
        record: &Self::Model,
        input: &Self::Input,
        user: &Self::User,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (data, record, input, user);
        async { Ok(()) }
    }

    /// Changes the values that the edit form shows of `record`.
    fn mutate_before_fill(
        data: &mut FormData<Self::Model>,
        record: &Self::Model,
        user: &Self::User,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (data, record, user);
        async { Ok(()) }
    }

    /// Creates the record from the form's valid `data` in place of the model's create. Without it,
    /// the resource creates through its model, and the default is never called.
    fn create_record(
        data: FormData<Self::Model>,
        input: &Self::Input,
        user: &Self::User,
    ) -> impl Future<Output = laravel::Result<Self::Model>> + Send {
        let _ = (data, input, user);
        async {
            Err(laravel::Error::msg(
                "the resource creates its records through its model",
            ))
        }
    }

    /// Saves `data` to `record` in place of the model's update, and returns the record as saved.
    /// Without it, the resource saves through its model, and the default is never called.
    fn save_record(
        record: Self::Model,
        data: FormData<Self::Model>,
        input: &Self::Input,
        user: &Self::User,
    ) -> impl Future<Output = laravel::Result<Self::Model>> + Send {
        let _ = (data, input, user);
        async move { Ok(record) }
    }

    /// Deletes `record` in place of the model's delete. Without it, the resource deletes through its
    /// model, and the default is never called.
    fn delete_record(record: Self::Model, user: &Self::User) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (record, user);
        async {
            Err(laravel::Error::msg(
                "the resource deletes its records through its model",
            ))
        }
    }

    /// The reason that locks `record`'s form for `user`, which the edit page shows read-only under it
    /// and an update answers with a `409`. A resource with it locks the record's row for each
    /// update. Never by default.
    fn form_locked(record: &Self::Model, user: &Self::User) -> impl Future<Output = Option<String>> + Send {
        let _ = (record, user);
        async { None }
    }

    /// The page that the create page leads to once it creates `record`. Without it, the record's
    /// edit page, or the list when the user may not edit it.
    fn create_page_redirect(record: &Self::Model) -> ResourcePage<'_, <Self::Model as RouteModel>::Key>
    where
        Self::Model: RouteModel,
    {
        let _ = record;
        ResourcePage::Index
    }

    /// The page that the edit page leads to once it saves `record`. Without it, the edit page stays.
    fn edit_page_redirect(record: &Self::Model) -> ResourcePage<'_, <Self::Model as RouteModel>::Key>
    where
        Self::Model: RouteModel,
    {
        let _ = record;
        ResourcePage::Index
    }

    /// The toast once `record` is created, or `None` for no toast. Without it, the page toasts
    /// "Created".
    fn created_notification(record: &Self::Model) -> Option<Notification> {
        let _ = record;
        None
    }

    /// The toast once `record` is saved, or `None` for no toast. Without it, the page toasts "Saved".
    fn saved_notification(record: &Self::Model) -> Option<Notification> {
        let _ = record;
        None
    }

    /// Changes the global search's query for `search`, as to load the relations that the results
    /// show. Needs `globally_searchable_attributes`.
    fn modify_global_search_query(query: Builder<Self::Model>, search: &str) -> Builder<Self::Model> {
        let _ = search;
        query
    }

    /// The title of `record` among the global search's results. Without it, the record's title.
    fn global_search_result_title(record: &Self::Model) -> String {
        Self::record_title(record)
    }

    /// The details under `record`'s title among the global search's results. None by default.
    fn global_search_result_details(record: &Self::Model) -> Vec<(Label, String)> {
        let _ = record;
        Vec::new()
    }

    /// Where `record`'s result leads, in place of its edit or View page. `None` by default, which leaves out
    /// a record without either page.
    fn global_search_result_url(record: &Self::Model) -> Option<String> {
        let _ = record;
        None
    }

    /// The links beside each of the global search's results. None by default.
    fn global_search_result_actions() -> Vec<UrlAction<Self::Model>> {
        Vec::new()
    }
}

/// The hooks of a relation manager, which `#[halogen::relation_manager]` goes on:
///
/// ```ignore
/// #[halogen::relation_manager(relationship = User::posts)]
/// impl halogen::RelationManagerHooks for PostsRelationManager {
///     fn form(form: Form<Post>) -> Form<Post> {
///         form.components([TextInput::new(Post::title).required()])
///     }
///
///     fn table(table: Table<Post>) -> Table<Post> {
///         table.columns([TextColumn::new(Post::title)])
///     }
/// }
/// ```
///
/// The attribute declares `Owner`, the model of `relationship`, `Input` from `input = ..` and
/// `JoinRow` from `join_row_form`, each `()` without it. The manager's records are the related
/// model's resource's, whose query narrows them and whose titles and pages they take, so the manager
/// has neither. Read the [relation managers guide](https://halogenhq.dev/rust/docs/0.x/resources/managing-relationships).
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a relation manager",
    label = "no `impl halogen::RelationManagerHooks` for this type",
    note = "add `#[halogen::relation_manager(relationship = ..)]` to an `impl halogen::RelationManagerHooks for \
            {Self}` block with `fn form` and `fn table`"
)]
pub trait RelationManagerHooks: ModelResource + Sized {
    /// The extra input that the form sends beside its model's columns, as `input = ..` declares it.
    type Input: Input;

    /// The model that owns the related records: `User` in `relationship = User::posts`.
    type Owner: Send + Sync + 'static;

    /// The join row of a `#[belongs_to_many]`, `#[morph_to_many]` or `#[morphed_by_many]` relation,
    /// whose fields `join_row_form` lays out. `()` without one.
    type JoinRow: Send + Sync + 'static;

    /// The form of the create and edit modals, built on `form`.
    fn form(form: Form<Self::Model>) -> Form<Self::Model>;

    /// The tab's table, built on `table`.
    fn table(table: Table<Self::Model>) -> Table<Self::Model>;

    /// The fields that `AttachAction`'s modal adds to fill each join row. None by default.
    fn join_row_form(form: Form<Self::JoinRow>) -> Form<Self::JoinRow> {
        form
    }

    /// The rules that the form's input meets beyond its fields' own. None by default.
    fn rules(user: &Self::User, record: Option<&Self::Model>) -> Rules<Self::Model> {
        let _ = (user, record);
        Rules::new()
    }

    /// The export of the owner's related records. Without it, the manager exports nothing.
    fn export(action: ExportAction<Self::Model>) -> ExportAction<Self::Model> {
        action
    }

    /// The import of related records from a file. Without it, the manager imports nothing.
    fn import(action: ImportAction<Self::Model>) -> ImportAction<Self::Model> {
        action
    }

    /// The actions of each row. Without it, a row's menu shows Edit and Delete.
    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
    }

    /// The actions on the selected rows. None by default.
    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions
    }

    /// The actions in the tab's header. Without it, the header shows Create, or nothing for a
    /// `#[has_many_through]` relation, which only reads.
    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        actions
    }

    /// The tab's badge for `owner`, such as a count. None by default.
    fn badge(owner: &Self::Owner) -> impl Future<Output = laravel::Result<Option<Badge>>> + Send {
        let _ = owner;
        async { Ok(None) }
    }

    /// Whether the tab, or the relation's page, shows to `user` for `owner`. Always by default.
    fn is_visible(owner: &Self::Owner, user: &Self::User) -> bool {
        let _ = (owner, user);
        true
    }

    /// Runs before a record is created by `user`, with the form's extra `input`.
    fn before_create(input: &Self::Input, user: &Self::User) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (input, user);
        async { Ok(()) }
    }

    /// Runs once `record` is created.
    fn after_create(
        record: &Self::Model,
        input: &Self::Input,
        user: &Self::User,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (record, input, user);
        async { Ok(()) }
    }

    /// Runs before `record` is saved, as it was before the save.
    fn before_save(
        record: &Self::Model,
        input: &Self::Input,
        user: &Self::User,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (record, input, user);
        async { Ok(()) }
    }

    /// Runs once `record` is saved.
    fn after_save(
        record: &Self::Model,
        input: &Self::Input,
        user: &Self::User,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (record, input, user);
        async { Ok(()) }
    }

    /// Runs before `record` is deleted.
    fn before_delete(record: &Self::Model, user: &Self::User) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (record, user);
        async { Ok(()) }
    }

    /// Runs once `record` is deleted, with a copy of it as it was.
    fn after_delete(record: &Self::Model, user: &Self::User) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (record, user);
        async { Ok(()) }
    }

    /// Changes the form's valid values before a create writes them.
    fn mutate_before_create(
        data: &mut FormData<Self::Model>,
        input: &Self::Input,
        user: &Self::User,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (data, input, user);
        async { Ok(()) }
    }

    /// Changes the form's valid values before a save writes them to `record`.
    fn mutate_before_save(
        data: &mut FormData<Self::Model>,
        record: &Self::Model,
        input: &Self::Input,
        user: &Self::User,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (data, record, input, user);
        async { Ok(()) }
    }

    /// Changes the values that the edit modal shows of `record`.
    fn mutate_before_fill(
        data: &mut FormData<Self::Model>,
        record: &Self::Model,
        user: &Self::User,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (data, record, user);
        async { Ok(()) }
    }

    /// Creates the record from the form's valid `data` in place of the relation's create. Without it,
    /// the manager creates through the relation, and the default is never called.
    fn create_record(
        data: FormData<Self::Model>,
        input: &Self::Input,
        user: &Self::User,
    ) -> impl Future<Output = laravel::Result<Self::Model>> + Send {
        let _ = (data, input, user);
        async {
            Err(laravel::Error::msg(
                "the relation manager creates its records through its relation",
            ))
        }
    }

    /// Saves `data` to `record` in place of the model's update. Without it, the manager saves through
    /// the model, and the default is never called.
    fn save_record(
        record: Self::Model,
        data: FormData<Self::Model>,
        input: &Self::Input,
        user: &Self::User,
    ) -> impl Future<Output = laravel::Result<Self::Model>> + Send {
        let _ = (data, input, user);
        async move { Ok(record) }
    }

    /// Deletes `record` in place of the related resource's delete. Without it, the manager deletes
    /// through the related resource, and the default is never called.
    fn delete_record(record: Self::Model, user: &Self::User) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (record, user);
        async {
            Err(laravel::Error::msg(
                "the relation manager deletes its records through the related resource",
            ))
        }
    }

    /// The reason that locks `record`'s edit modal for `user`. Never by default.
    fn form_locked(record: &Self::Model, user: &Self::User) -> impl Future<Output = Option<String>> + Send {
        let _ = (record, user);
        async { None }
    }

    /// The toast once `record` is created, or `None` for no toast. Without it, the modal toasts
    /// "Created".
    fn created_notification(record: &Self::Model) -> Option<Notification> {
        let _ = record;
        None
    }

    /// The toast once `record` is saved, or `None` for no toast. Without it, the modal toasts
    /// "Saved".
    fn saved_notification(record: &Self::Model) -> Option<Notification> {
        let _ = record;
        None
    }
}

/// The hooks of a resource over a record store, which `#[halogen::resource(store = ..)]` goes on:
///
/// ```ignore
/// #[halogen::resource(store = MediaStore, policy = MediaPolicy)]
/// impl halogen::StoreHooks for MediaResource {
///     fn form(form: Form<Media>) -> Form<Media> {
///         form.components([TextInput::new(Media::name).required()])
///     }
///
///     fn table(table: Table<Media>) -> Table<Media> {
///         table.columns([TextColumn::new(Media::name)])
///     }
/// }
/// ```
///
/// The store lists, finds and writes the records, and filters, searches and sorts them itself, so
/// its resource has every hook of [`ResourceHooks`] but those that read a model's table, such as
/// `query`, and those that write in its place. A store has no transaction: a hook that fails before
/// the write stops it, and one that fails after leaves the record as the store wrote it. Read the
/// [record stores guide](https://halogenhq.dev/rust/docs/0.x/resources/custom-data-sources).
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a resource over a record store",
    label = "no `impl halogen::StoreHooks` for this type",
    note = "add `#[halogen::resource(store = .., policy = ..)]` to an `impl halogen::StoreHooks for {Self}` block \
            with `fn table`"
)]
pub trait StoreHooks: StoreResource {
    /// The create and edit form, built on `form`. None by default, for a resource whose store only
    /// lists and finds its records, `without_create_page` and `without_edit_page`: the panel fails to
    /// boot when a create or an edit page has no field.
    fn form(form: Form<Self::Model>) -> Form<Self::Model> {
        form
    }

    /// The list's table, built on `table`.
    fn table(table: Table<Self::Model>) -> Table<Self::Model>;

    /// The list's table of the registration that `configuration` configures, built on `table`. The resource's
    /// `table` by default.
    fn configured_table(table: Table<Self::Model>, configuration: &Self::Configuration) -> Table<Self::Model> {
        let _ = configuration;
        Self::table(table)
    }

    /// What the View page shows. Without it, the View page shows the form read-only.
    fn infolist(infolist: Infolist<Self::Model>) -> Infolist<Self::Model> {
        infolist
    }

    /// The rules that the form's input meets beyond its fields' own. None by default.
    fn rules(user: &Self::User, record: Option<&Self::Model>) -> Rules<Self::Model> {
        let _ = (user, record);
        Rules::new()
    }

    /// The actions of each row. Without it, a row's menu shows Edit and Delete, as far as the store writes.
    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
    }

    /// The actions on the selected rows. Without it, Delete, when the store deletes.
    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions
    }

    /// The actions in the list's header. None by default.
    fn index_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
    }

    /// The actions in the create page's header. None by default.
    fn create_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
    }

    /// The edit page's header actions. Without it, Delete, and View unless `record_sub_navigation`
    /// lists the View page. A simple resource's edit modal shows none.
    fn edit_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
    }

    /// The View page's header actions. Without it, Edit, unless `record_sub_navigation` lists the edit
    /// page.
    fn view_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
    }

    /// The record's pages in its sub-navigation, beside its edit and View pages. None by default.
    fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
        pages
    }

    /// The widgets above the list. None by default.
    fn header_widgets(widgets: Widgets<Self::User>) -> Widgets<Self::User> {
        widgets
    }

    /// The widgets below the list. None by default.
    fn footer_widgets(widgets: Widgets<Self::User>) -> Widgets<Self::User> {
        widgets
    }

    /// What the resource opens to AI, the assistant and the clients of the panel's MCP server: nothing
    /// by default. `AiAccess::read()` opens its reads under the policies.
    fn ai() -> AiAccess<Self> {
        AiAccess::undeclared()
    }

    /// What the resource opens to the panel's HTTP API: nothing by default.
    fn api() -> ApiAccess<Self> {
        ApiAccess::none()
    }

    /// The badge of the resource's sidebar item for `user`, such as a count, which loads after the
    /// page. None by default.
    fn navigation_badge(user: &Self::User) -> impl Future<Output = laravel::Result<Option<Badge>>> + Send {
        let _ = user;
        async { Ok(None) }
    }

    /// The heading of the list or the create page for `user`, which loads no record. The resource's
    /// labels by default.
    fn page_heading(
        page: RecordLessPage,
        user: &Self::User,
    ) -> impl Future<Output = laravel::Result<PageHeading>> + Send {
        let _ = (page, user);
        async { Ok(PageHeading::default()) }
    }

    /// The heading of `record`'s edit page, for [`Operation::Edit`], or View page, for
    /// [`Operation::View`], for `user`, beside `page_heading`, which words the list and the create
    /// page. The resource's labels and the record's title by default.
    fn record_heading(
        operation: Operation,
        record: &Self::Model,
        user: &Self::User,
    ) -> impl Future<Output = laravel::Result<PageHeading>> + Send {
        let _ = (operation, record, user);
        async { Ok(PageHeading::default()) }
    }

    /// The title of `record` on its pages, in its breadcrumbs and in its row. Without it, the record's
    /// title is the value of its `record_title_attribute`, or else its key.
    fn record_title(record: &Self::Model) -> String {
        let _ = record;
        String::new()
    }

    /// The reason that locks `record`'s form for `user`, which the edit page shows read-only under it
    /// and an update answers with a `409`. The store has no row to lock, so a record that another
    /// process locks meanwhile is the store's `update` to refuse. Never by default.
    fn form_locked(record: &Self::Model, user: &Self::User) -> impl Future<Output = Option<String>> + Send {
        let _ = (record, user);
        async { None }
    }

    /// Changes the values that the edit form shows of `record`.
    fn mutate_before_fill(
        data: &mut FormData<Self::Model>,
        record: &Self::Model,
        user: &Self::User,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (data, record, user);
        async { Ok(()) }
    }

    /// Changes the form's valid values before the store creates a record from them.
    fn mutate_before_create(
        data: &mut FormData<Self::Model>,
        user: &Self::User,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (data, user);
        async { Ok(()) }
    }

    /// Changes the form's valid values before the store writes them to `record`.
    fn mutate_before_save(
        data: &mut FormData<Self::Model>,
        record: &Self::Model,
        user: &Self::User,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (data, record, user);
        async { Ok(()) }
    }

    /// Runs before the store creates a record for `user`.
    fn before_create(user: &Self::User) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = user;
        async { Ok(()) }
    }

    /// Runs once the store created `record`.
    fn after_create(record: &Self::Model, user: &Self::User) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (record, user);
        async { Ok(()) }
    }

    /// Runs before the store saves `record`, as it was before the save.
    fn before_save(record: &Self::Model, user: &Self::User) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (record, user);
        async { Ok(()) }
    }

    /// Runs once the store saved `record`.
    fn after_save(record: &Self::Model, user: &Self::User) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (record, user);
        async { Ok(()) }
    }

    /// Runs before the store deletes `record`.
    fn before_delete(record: &Self::Model, user: &Self::User) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (record, user);
        async { Ok(()) }
    }

    /// Runs once the store deleted `record`, with a copy of it as it was.
    fn after_delete(record: &Self::Model, user: &Self::User) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (record, user);
        async { Ok(()) }
    }

    /// The page that the create page leads to once the store created `record`. Without it, the
    /// record's edit page, or the list when the user may not edit it.
    fn create_page_redirect(record: &Self::Model) -> ResourcePage<'_, Self::Model> {
        let _ = record;
        ResourcePage::Index
    }

    /// The page that the edit page leads to once the store saved `record`. Without it, the edit page
    /// stays.
    fn edit_page_redirect(record: &Self::Model) -> ResourcePage<'_, Self::Model> {
        let _ = record;
        ResourcePage::Index
    }

    /// The toast once `record` is created, or `None` for no toast. Without it, the page toasts
    /// "Created".
    fn created_notification(record: &Self::Model) -> Option<Notification> {
        let _ = record;
        None
    }

    /// The toast once `record` is saved, or `None` for no toast. Without it, the page toasts "Saved".
    fn saved_notification(record: &Self::Model) -> Option<Notification> {
        let _ = record;
        None
    }
}
