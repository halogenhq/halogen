use std::any::type_name;
use std::collections::BTreeMap;
use std::fmt::Display;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::Application;
use laravel::http::client::Attachment;
use laravel::testing::{MakesHttpRequests, TestRequest};
use serde::Serialize;
use serde_json::{Map, Value, json};

use super::form_state::Target;
use super::saved_views::changes_body;
use super::{ExportChoice, FormData, ImportMapping, IntoFieldPath, SavedViewChoice, TestFormAction, TestFormState};
use crate::action::{
    ActionName, ActionOf, BulkActionOf, BulkCollectionAction, FooterAction, FormAction, PageAction, ResourceAction,
};
use crate::cluster::ClusterInfo;
use crate::form::relation_name;
use crate::page::{record_page_path, relation_slug};
use crate::panel::{AnyPanel, Panels};
use crate::relation_manager::{ManagerAction, ManagerHeaderAction, OwnedBy, RELATION, prop_name, scoped_query};
use crate::resource::engine::managers::{LINKED, ManagesRelation};
use crate::resource::{key_segment, lens_path};
use crate::schema::PageComponent;
use crate::table::SortDirection;
use crate::tenancy::{Identified, Tenant};
use crate::workplace::Workplace;
use crate::{
    Admin, Cluster, Dashboard, HasRelation, ModelColumn, ModelResource, Page, PanelId, PanelPage, PanelUser,
    RecordPage, Resource, SavedViewChanges,
};

/// Requests to a panel's resources, named after the resource's actions, such as
/// `app.halogen().edit::<PostResource>(post.id)`, and to its pages, schema or custom, such as
/// `app.halogen().page::<SettingsPage>()`. Each returns the framework's `TestRequest`, to
/// authenticate and send as any other: `.acting_as(&user).await`.
///
/// `U` is the panel's user model, which the resource determines. `T` is the model whose table the
/// query string sorts and filters: `()` until [`sort`](Self::sort),
/// [`sort_relationship`](Self::sort_relationship), [`filter`](Self::filter) or
/// [`filter_relationship`](Self::filter_relationship) names one of its columns or relations, and
/// then [`Of<M>`], so that the list of another model's resource fails to compile.
pub struct TestPanel<'a, U, T = ()> {
    app: &'a Application,
    panel: &'static str,
    path: String,
    query: String,
    versions: BTreeMap<String, String>,
    parent: String,
    cluster: Option<ClusterInfo>,
    lens: Option<String>,
    tenant: Option<KeptTenant>,
    types: PhantomData<fn() -> (U, T)>,
}

impl<'a, U, T> std::fmt::Debug for TestPanel<'a, U, T> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TestPanel")
            .field("panel", &self.panel)
            .field("path", &self.path)
            .field("query", &self.query)
            .field("parent", &self.parent)
            .field("cluster", &self.cluster)
            .field("lens", &self.lens)
            .finish_non_exhaustive()
    }
}

type KeptTenant = Arc<dyn Fn(Option<&str>) -> laravel::Result<Identified> + Send + Sync>;

impl<U, T> Clone for TestPanel<'_, U, T> {
    fn clone(&self) -> Self {
        Self {
            app: self.app,
            panel: self.panel,
            path: self.path.clone(),
            query: self.query.clone(),
            versions: self.versions.clone(),
            parent: self.parent.clone(),
            cluster: self.cluster,
            lens: self.lens.clone(),
            tenant: self.tenant.clone(),
            types: PhantomData,
        }
    }
}

/// The model `M` whose table a [`TestPanel`]'s query string sorts and filters.
pub struct Of<M>(PhantomData<fn() -> M>);

impl<M> std::fmt::Debug for Of<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Of").finish_non_exhaustive()
    }
}

/// The table that a [`TestPanel`]'s query string may sort and filter: any, until the query names a
/// column or a relation of a model, and then that model's.
#[diagnostic::on_unimplemented(
    message = "the query sorts or filters the table of another model than `{M}`",
    label = "the query names the columns of another model",
    note = "`sort`, `sort_relationship`, `filter` and `filter_relationship` name the columns and relations of the resource's model, as `sort(Post::title, SortDirection::Desc)` before `index::<PostResource>()`"
)]
pub trait TableOf<M> {}

impl<M> TableOf<M> for () {}

impl<M> TableOf<M> for Of<M> {}

impl<'a, U: PanelUser> TestPanel<'a, U> {
    pub(super) fn new(app: &'a Application) -> Self {
        Self {
            app,
            panel: type_name::<Admin>(),
            path: mounted::<U, Admin>(app),
            query: String::new(),
            versions: BTreeMap::new(),
            parent: String::new(),
            cluster: None,
            lens: None,
            tenant: None,
            types: PhantomData,
        }
    }
}

impl<'a, U: PanelUser, T> TestPanel<'a, U, T> {
    /// Sends the requests to the panel `P` instead, at the path and on the domain that it registered,
    /// as in `app.halogen().panel::<Write>().index::<DraftResource>()`, and reads `P`'s activity log
    /// for [`assert_activity_logged`](Self::assert_activity_logged). One test runs the same action in two
    /// panels this way, and asserts its outcome in each:
    ///
    /// ```ignore
    /// app.halogen().call_action::<PostResource, SubmitForReview>(post.id, ()).acting_as(&writer).await;
    /// app.halogen().panel::<Write>().call_action::<DraftResource, SubmitForReview>(draft.id, ()).acting_as(&contributor).await;
    /// ```
    pub fn panel<P: PanelId>(mut self) -> Self {
        self.panel = type_name::<P>();
        self.path = mounted::<U, P>(self.app);
        self
    }
}

impl<'a, U: PanelUser> TestPanel<'a, U> {
    pub(super) fn at(app: &'a Application, panel: &'static str, path: &str, domain: Option<&str>) -> Self {
        let path = path.trim_end_matches('/');
        Self {
            path: match domain {
                Some(domain) => format!("http://{domain}{path}"),
                None => path.to_owned(),
            },
            panel,
            ..Self::new(app)
        }
    }
}

fn mounted<U: PanelUser, P: PanelId>(app: &Application) -> String {
    let Some(route) = app.routes().handled_by(crate::http::home::<U, P>).next() else {
        return format!("/{}", P::ID);
    };
    let path = route.uri.trim_end_matches('/');
    match &route.domain {
        Some(domain) => format!("http://{domain}{path}"),
        None => path.to_owned(),
    }
}

impl<'a, U, T> TestPanel<'a, U, T> {
    pub(super) fn rebase(mut self, path: impl FnOnce(&'a Application, &str) -> String) -> Self {
        self.path = path(self.app, &self.path);
        self
    }

    pub(super) fn keep_tenant<M: Tenant>(mut self, tenant: &M) -> Self {
        let tenant = tenant.clone();
        self.tenant = Some(Arc::new(move |attribute| Identified::of(&tenant, attribute)));
        self
    }

    /// Sends the requests of the resources and pages that declare no cluster to their pages under the
    /// cluster `C`, where their registrations file them, as a plugin's application files the plugin's
    /// resource with its configuration: `in_cluster::<WebsiteCluster>().index::<RedirectResource>()`
    /// lists the redirects at `/admin/website/redirects`.
    pub fn in_cluster<C: Cluster>(mut self) -> Self {
        self.cluster = Some(ClusterInfo::of::<C>());
        self
    }

    /// Sends the requests of a nested resource to its pages under the record of the resource `P`
    /// whose route key is `key`: `under::<MeetupResource>(meetup.id).index::<AgendaItemResource>()`
    /// lists the meetup's agenda at `/admin/meetups/1/agenda-items`.
    pub fn under<P: Resource<U> + Default>(mut self, key: impl Display) -> Self {
        self.parent = format!("/{}/{}", P::default().identity().slug(), key_segment(&key.to_string()));
        self
    }

    /// Sends the requests of a resource's list to its lens named `name`: the list itself, its cells,
    /// filters, bulk actions, exports and views. `lens("top-writers").index::<StaffResource>()` lists
    /// `/admin/staff/lenses/top-writers`.
    pub fn lens(mut self, name: &str) -> Self {
        self.lens = Some(name.to_owned());
        self
    }

    /// Adds a query string to the requests, such as `[("per_page", 25), ("page", 2)]` for the list
    /// page. [`search`](Self::search), [`sort`](Self::sort) and [`filter`](Self::filter) add the
    /// table's own keys.
    pub fn query<K: AsRef<str>, V: Display>(mut self, pairs: impl IntoIterator<Item = (K, V)>) -> Self {
        let mut query = form_urlencoded::Serializer::new(std::mem::take(&mut self.query));
        for (key, value) in pairs {
            query.append_pair(key.as_ref(), &value.to_string());
        }
        self.query = query.finish();
        self
    }

    /// Searches the table, as its search box does: `?search=…`.
    pub fn search(self, search: &str) -> Self {
        self.query([("search", search)])
    }

    /// Sorts the table by `column`, as clicking its header does: `sort(Post::title,
    /// SortDirection::Desc)` is `?sort=-title`.
    pub fn sort<M, C: ModelColumn<M>>(self, column: C, direction: SortDirection) -> TestPanel<'a, U, Of<M>>
    where
        T: TableOf<M>,
    {
        self.query([("sort", sort_value(column.name(), direction))]).of()
    }

    /// Sorts the table by the relation column that shows `column` of `relation`, as clicking its
    /// header does: `sort_relationship(Post::user, User::name, SortDirection::Asc)` is
    /// `?sort=user__name`.
    pub fn sort_relationship<M, R, Q, C>(
        self,
        _relation: R,
        column: C,
        direction: SortDirection,
    ) -> TestPanel<'a, U, Of<M>>
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        C: ModelColumn<<M as HasRelation<R>>::Related>,
        T: TableOf<M>,
    {
        let key = format!("{}__{}", relation_name::<R>(), column.name());
        self.query([("sort", sort_value(&key, direction))]).of()
    }

    /// Sets the table's filter on `column` to `value`, as the filters form does:
    /// `filter(Post::published, true)` is `?filter[published]=true`, a list sets each of its values,
    /// and a date filter takes its range as text, as `"2026-01-01..2026-01-31"`.
    #[track_caller]
    pub fn filter<M, C: ModelColumn<M>>(self, column: C, value: impl Serialize) -> TestPanel<'a, U, Of<M>>
    where
        T: TableOf<M>,
    {
        self.query(filter_pairs(column.name(), value)).of()
    }

    /// Sets the table's relationship filter on `relation` to the related record whose route key is
    /// `key`, as `filter_relationship(Post::category, news.id)`.
    pub fn filter_relationship<M, R, Q>(self, _relation: R, key: impl Display) -> TestPanel<'a, U, Of<M>>
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        T: TableOf<M>,
    {
        self.query([(format!("filter[{}]", relation_name::<R>()), key)]).of()
    }

    /// Sorts the table by its computed column `name`, which `TextColumn::computed("name", ..)` named
    /// and its `sortable_by` columns order, as no column of the model does.
    pub fn sort_computed(self, name: &str, direction: SortDirection) -> Self {
        self.query([("sort", sort_value(name, direction))])
    }

    /// Sets the table's filter `name` to `value`, for a filter that no column names: a query filter,
    /// which its `query_with` applies, as `filter_named("mine", true)`, or
    /// a filter that the resource renamed with `name`. An object sets a custom filter's form, as
    /// `filter_named("reading_time", json!({ "min": 5 }))`, or a query builder's rules, as the
    /// browser does, by nested keys such as `filter[builder][0][constraint]`.
    #[track_caller]
    pub fn filter_named(self, name: &str, value: impl Serialize) -> Self {
        self.query(filter_pairs(name, value))
    }

    /// Sends the records' versions as the page or the list showed them, by route key, with the runs
    /// of the actions that [require them](crate::ActionDefinition::requires_version): a record
    /// action's run sends its record's, and a bulk action's those of its selected records. A
    /// version is the `version` of the record's action state, or the edit page's `record.$version`:
    /// `versions([(post.id, page.prop("record.$version").and_then(Value::as_str).unwrap())])`. A run
    /// without one is over any version, and so is a save.
    pub fn versions<K: Display, V: Into<String>>(mut self, versions: impl IntoIterator<Item = (K, V)>) -> Self {
        self.versions.extend(
            versions
                .into_iter()
                .map(|(key, version)| (key.to_string(), version.into())),
        );
        self
    }

    fn version_of(&self, key: &str) -> &str {
        self.versions.get(key).map_or(ANY_VERSION, String::as_str)
    }

    pub(super) fn query_string(&self) -> &str {
        &self.query
    }

    pub(super) fn app(&self) -> &'a Application {
        self.app
    }

    /// The panel's path, under the tenant when the requests go to one.
    pub(super) fn base(&self) -> &str {
        &self.path
    }

    pub(super) fn panel_name(&self) -> &'static str {
        self.panel
    }

    fn of<M>(self) -> TestPanel<'a, U, Of<M>> {
        TestPanel {
            app: self.app,
            panel: self.panel,
            path: self.path,
            query: self.query,
            versions: self.versions,
            parent: self.parent,
            cluster: self.cluster,
            lens: self.lens,
            tenant: self.tenant,
            types: PhantomData,
        }
    }

    /// The URL of the resource's list page, such as `/admin/posts`, with the query string.
    pub fn index_url<R>(&self) -> String
    where
        R: Resource<U> + ModelResource + Default,
        T: TableOf<R::Model>,
    {
        self.list_url::<R>("")
    }

    /// The URL of the resource's create page, such as `/admin/posts/create`, or, for a simple
    /// resource, of its list with the create modal open, such as `/admin/tags?create=1`.
    pub fn create_url<R: Resource<U> + Default>(&self) -> String {
        if R::default().identity().is_simple() {
            self.modal_url::<R>("create", "1")
        } else {
            self.url::<R>("/create")
        }
    }

    /// The URL of the View page of the record whose route key is `key`, such as `/admin/posts/1`.
    pub fn show_url<R: Resource<U> + Default>(&self, key: impl Display) -> String {
        self.record_url::<R>(key, "")
    }

    /// The URL of the edit page of the record whose route key is `key`, such as `/admin/posts/1/edit`,
    /// or, for a simple resource, of its list with the record's edit modal open, such as
    /// `/admin/tags?edit=1`.
    pub fn edit_url<R: Resource<U> + Default>(&self, key: impl Display) -> String {
        if R::default().identity().is_simple() {
            self.modal_url::<R>("edit", &key.to_string())
        } else {
            self.record_url::<R>(key, "/edit")
        }
    }

    /// Visits the list page.
    #[track_caller]
    pub fn index<R>(&self) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
        T: TableOf<R::Model>,
    {
        self.app.get(self.index_url::<R>())
    }

    /// Visits the create page, or a simple resource's list with its create modal open, which sends
    /// what the modal starts from as `recordModal`.
    #[track_caller]
    pub fn create<R: Resource<U> + Default>(&self) -> TestRequest {
        self.app.get(self.create_url::<R>())
    }

    /// Starts an export of the list, as its search, filters, tab and sort select it, as the export's
    /// dialog does with the columns that it starts with checked: a redirect to the one-time link of a
    /// file to download, which `follow_redirects` takes, or a queued export.
    #[track_caller]
    pub fn export<R>(&self) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
        T: TableOf<R::Model>,
    {
        self.export_with::<R>(ExportChoice::new())
    }

    /// Starts an export of the list as [`export`](Self::export) does, with the columns, the kind of
    /// file and the selected records that `choice` picks in the export's dialog.
    #[track_caller]
    pub fn export_with<R>(&self, choice: ExportChoice) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
        T: TableOf<R::Model>,
    {
        let mut body = json!({ "query": self.query });
        body.as_object_mut()
            .expect("the body is an object")
            .extend(choice.into_body());
        self.app
            .post(format!("{}/{}/exports", self.path, self.list_path::<R>()))
            .json(body)
    }

    /// Saves the list's query, as [`query`](Self::query), [`search`](Self::search),
    /// [`sort`](Self::sort) and [`filter`](Self::filter) build it, as one of the user's views, as the
    /// Views menu's dialog does with `view`'s name and choices. It redirects back, to the list.
    #[track_caller]
    pub fn save_view<R>(&self, view: SavedViewChoice) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
        T: TableOf<R::Model>,
    {
        self.app
            .post(self.saved_views_url::<R>(""))
            .from(&self.list_url::<R>(""))
            .json(view.into_body(&self.query))
    }

    /// Changes what `changes` sets of the user's view whose id is `id`: its name, the list's state
    /// that it keeps, whether the team sees it and whether it opens the list. Another user's view,
    /// shared or not, is a `404`.
    #[track_caller]
    pub fn update_view<R: Resource<U> + Default>(&self, id: &str, changes: SavedViewChanges) -> TestRequest {
        self.app
            .patch(self.saved_views_url::<R>(&format!("/{}", key_segment(id))))
            .from(&self.list_url::<R>(""))
            .json(changes_body(changes))
    }

    /// Deletes the user's view whose id is `id`. Another user's view, shared or not, is a `404`.
    #[track_caller]
    pub fn delete_view<R: Resource<U> + Default>(&self, id: &str) -> TestRequest {
        self.app
            .delete(self.saved_views_url::<R>(&format!("/{}", key_segment(id))))
            .from(&self.list_url::<R>(""))
    }

    /// Imports `file`, the text of a CSV file or the bytes of one or of an Excel workbook, as the
    /// list's import dialog sends it, with the headers that `mapping` gives the import's columns. The
    /// file is named `import.xlsx` when its bytes are a workbook's, and `import.csv` otherwise.
    #[track_caller]
    pub fn import<R>(&self, file: impl AsRef<[u8]>, mapping: ImportMapping<R::Model>) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
    {
        let name = if file.as_ref().starts_with(b"PK\x03\x04") {
            "import.xlsx"
        } else {
            "import.csv"
        };
        self.app
            .post(self.url::<R>("/imports"))
            .form(mapping.into_form())
            .attach("file", Attachment::from_data(file.as_ref().to_vec(), name))
    }

    /// Creates a record from the form's `input`, as JSON.
    #[track_caller]
    pub fn store<R>(&self, input: FormData<R::Model>) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
    {
        self.store_raw::<R>(input.into_values())
    }

    /// Creates a record from `input`, as JSON, which needn't be what the form sends: a value that its
    /// column doesn't take, or a key that the form doesn't have.
    #[track_caller]
    pub fn store_raw<R: Resource<U> + Default>(&self, input: impl Serialize) -> TestRequest {
        self.app.post(self.url::<R>("")).json(input)
    }

    /// Changes a live field of the create form, whose state before the change is `input`, which runs
    /// the field's `after_state_updated`: `form_state::<MeetupResource>(FormData::new())`, then
    /// [`set`](TestFormState::set) with the field's new value, and [`record`](TestFormState::record)
    /// for the edit form of a record.
    #[track_caller]
    pub fn form_state<R>(&self, input: FormData<R::Model>) -> TestFormState<R::Model>
    where
        R: Resource<U> + ModelResource + Default,
    {
        TestFormState::new(self.app.post(self.url::<R>("/form-state")), input, Target::Record)
    }

    /// Runs the form action `A` of the create form, whose state is `input`:
    /// `call_form_action::<StaffResource, RegenerateApiToken>(FormData::new())`, then
    /// [`record`](TestFormAction::record) for the edit form of a record.
    #[track_caller]
    pub fn call_form_action<R, A>(&self, input: FormData<R::Model>) -> TestFormAction<R::Model>
    where
        R: Resource<U> + ModelResource + Default,
        A: FormAction<R::Model>,
    {
        let path = format!("/form-actions/{}", A::NAME);
        TestFormAction::new(self.app.post(self.url::<R>(&path)), input)
    }

    /// Visits the View page of the record whose route key is `key`.
    #[track_caller]
    pub fn show<R: Resource<U> + Default>(&self, key: impl Display) -> TestRequest {
        self.app.get(self.show_url::<R>(key))
    }

    /// Visits the edit page of the record whose route key is `key`, or a simple resource's list with
    /// the record's edit modal open, which sends the record as `recordModal.record`.
    #[track_caller]
    pub fn edit<R: Resource<U> + Default>(&self, key: impl Display) -> TestRequest {
        self.app.get(self.edit_url::<R>(key))
    }

    /// Updates the record whose route key is `key` from the form's `input`, as JSON.
    #[track_caller]
    pub fn update<R>(&self, key: impl Display, input: FormData<R::Model>) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
    {
        save(self.app.patch(self.record_url::<R>(key, "")), input)
    }

    /// Updates the record whose route key is `key` from `input`, as JSON, which needn't be what the
    /// form sends, over the record's version from [`versions`](Self::versions), or any.
    #[track_caller]
    pub fn update_raw<R: Resource<U> + Default>(&self, key: impl Display, input: impl Serialize) -> TestRequest {
        let key = key.to_string();
        self.app
            .patch(self.record_url::<R>(&key, ""))
            .header(IF_MATCH, self.version_of(&key))
            .json(input)
    }

    /// Writes `value` to the column `column` of the record whose route key is `key`, as the cell of
    /// an editable column, such as a `ToggleColumn`, does, with the record's version from
    /// [`versions`](Self::versions), as the list's row carries it:
    /// `update_column::<CommentResource, _>(comment.id, Comment::status, CommentStatus::Approved)`.
    #[track_caller]
    pub fn update_column<R, C>(&self, key: impl Display, column: C, value: impl Serialize) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
        C: ModelColumn<R::Model>,
    {
        let key = key.to_string();
        let url = self.list_url::<R>(&format!("/{}/columns/{}", key_segment(&key), column.name()));
        self.app
            .patch(url)
            .header(IF_MATCH, self.version_of(&key))
            .json(json!({ "value": value }))
    }

    /// Puts the records of a reorderable list in the order of `keys`, their route keys, as the list
    /// sends the order once the user drops a row: `reorder::<CategoryResource>([news.id, events.id])`.
    #[track_caller]
    pub fn reorder<R>(&self, keys: impl IntoIterator<Item = impl Display>) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
    {
        let keys: Vec<String> = keys.into_iter().map(|key| key.to_string()).collect();
        self.app
            .post(self.url::<R>("/reorderings"))
            .json(json!({ "keys": keys }))
    }

    /// Moves the record whose route key is `key` in a reorderable tree, as the list does once the user
    /// drops its row: under the record `parent`, or at the top for none, before the record `before`
    /// there, or last for none, with the record's version from [`versions`](Self::versions). For
    /// example, `move_record::<CategoryResource>("opinion", Some("news"), None)`.
    #[track_caller]
    pub fn move_record<R>(&self, key: impl Display, parent: Option<&str>, before: Option<&str>) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
    {
        let key = key.to_string();
        let version = self.version_of(&key);
        let body = json!({ "key": key, "parent": parent, "before": before, "version": version });
        self.app.post(self.url::<R>("/reorderings")).json(body)
    }

    /// Saves the record whose route key is `key` from the form's `input`, as the edit page of a
    /// resource that autosaves does on its own: without a toast, back to the edit page.
    #[track_caller]
    pub fn autosave<R>(&self, key: impl Display, input: FormData<R::Model>) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
    {
        let url = self.record_url::<R>(key, "");
        let separator = if url.contains('?') { '&' } else { '?' };
        save(self.app.patch(format!("{url}{separator}_autosave=1")), input)
    }

    /// Fetches the options of the select on `field`, filtered by the [`search`](Self::search), which
    /// [`assert_options`](super::AssertsHalogenJson::assert_options) reads:
    /// `options::<PostResource>(FieldPath::relationship(Post::tags))`.
    #[track_caller]
    pub fn options<R>(&self, field: impl IntoFieldPath<R::Model>) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
    {
        let field = field.into_field_path();
        self.app.get(self.url::<R>(&format!("/fields/{field}/options")))
    }

    /// Fetches the table that the relationship select on `field` opens to choose from, as
    /// [`search`](Self::search), [`filter`](Self::filter) and [`sort`](Self::sort) set it, which
    /// [`assert_select_table`](super::AssertsHalogenJson::assert_select_table) reads.
    #[track_caller]
    pub fn select_table<R>(&self, field: impl IntoFieldPath<R::Model>) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
    {
        let field = field.into_field_path();
        self.app.get(self.url::<R>(&format!("/fields/{field}/table")))
    }

    /// Fetches the create option form of the relationship select on `field`: the form of the related
    /// model's resource, as the select's modal shows it to the user, which
    /// [`assert_option_form`](super::AssertsHalogenJson::assert_option_form) reads.
    #[track_caller]
    pub fn option_form<R>(&self, field: impl IntoFieldPath<R::Model>) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
    {
        let field = field.into_field_path();
        self.app.get(self.url::<R>(&format!("/fields/{field}/option-form")))
    }

    /// Creates a record of the related model `N` from the create option form of the relationship
    /// select on `field`, as its modal saves it: `create_option::<PostResource, Tag>(
    /// FieldPath::relationship(Post::tags), FormData::new().set(Tag::name, "Kotlin"))`. It goes back
    /// with the new record's option flashed as `option`.
    #[track_caller]
    pub fn create_option<R, N>(&self, field: impl IntoFieldPath<R::Model>, input: FormData<N>) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
    {
        let field = field.into_field_path();
        self.app
            .post(self.url::<R>(&format!("/fields/{field}/option-form")))
            .json(input.into_values())
    }

    /// Fetches the edit option form of the relationship select on `field` for the related record
    /// whose route key is `key`.
    #[track_caller]
    pub fn edit_option_form<R>(&self, field: impl IntoFieldPath<R::Model>, key: impl Display) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
    {
        let field = field.into_field_path();
        self.app.get(self.url::<R>(&format!(
            "/fields/{field}/option-form/{}",
            key_segment(&key.to_string())
        )))
    }

    /// Updates the related record of `N` whose route key is `key` from the edit option form of the
    /// relationship select on `field`, as its modal saves it, which goes back with the record's
    /// option flashed as `option`.
    #[track_caller]
    pub fn update_option<R, N>(
        &self,
        field: impl IntoFieldPath<R::Model>,
        key: impl Display,
        input: FormData<N>,
    ) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
    {
        let field = field.into_field_path();
        let path = format!("/fields/{field}/option-form/{}", key_segment(&key.to_string()));
        save(self.app.patch(self.url::<R>(&path)), input)
    }

    /// Fetches the options of the relationship filter named `filter`, filtered by the
    /// [`search`](Self::search), or the options of the related records whose keys
    /// `query([("values[]", key)])` names.
    #[track_caller]
    pub fn filter_options<R: Resource<U> + Default>(&self, filter: &str) -> TestRequest {
        self.app.get(self.list_url::<R>(&format!("/filters/{filter}/options")))
    }

    /// Fetches the options of the field named `field` of the form of the filter named `filter`, filtered
    /// by the [`search`](Self::search).
    #[track_caller]
    pub fn filter_field_options<R: Resource<U> + Default>(&self, filter: &str, field: &str) -> TestRequest {
        self.app
            .get(self.list_url::<R>(&format!("/filters/{filter}/fields/{field}/options")))
    }

    /// Fetches a page of the related records that the relationship select column of `column` offers,
    /// filtered by the [`search`](Self::search), as its cell loads them.
    #[track_caller]
    pub fn column_options<R, C>(&self, column: C) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
        C: ModelColumn<R::Model>,
    {
        self.app
            .get(self.list_url::<R>(&format!("/columns/{}/options", column.name())))
    }

    /// Uploads `file` for the file field at `field` of the resource's create form, as the field does
    /// before the save, `POST {panel}/uploads`: `upload::<PostResource>(Post::cover, file)`, or a
    /// field in a list's items by its [`FieldPath`](super::FieldPath). The upload's token, which
    /// [`assert_upload_token`](super::AssertsHalogenJson::assert_upload_token) reads, binds to the
    /// session of the response, so the save that sends it takes its cookies with
    /// `with_cookies_from`.
    #[track_caller]
    pub fn upload<R>(&self, field: impl IntoFieldPath<R::Model>, file: Attachment) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
    {
        self.upload_for(
            &[("resource", self.slug::<R>())],
            field.into_field_path().as_str(),
            file,
        )
    }

    /// Uploads `file` for the file field at `field` of the edit form of the record whose route key is
    /// `key`, as [`upload`](Self::upload) does for the create form.
    #[track_caller]
    pub fn edit_upload<R>(
        &self,
        key: impl Display,
        field: impl IntoFieldPath<R::Model>,
        file: Attachment,
    ) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
    {
        self.upload_for(
            &[("resource", self.slug::<R>()), ("record", key.to_string())],
            field.into_field_path().as_str(),
            file,
        )
    }

    /// Uploads `file` for the file field at `field` of the modal of the action `A` on the record whose
    /// route key is `key`, as [`upload`](Self::upload) does for a form:
    /// `action_upload::<MeetupResource, UploadSlides>(meetup.id, UploadSlidesInput::slides, file)`.
    /// The token serves that action's run alone.
    #[track_caller]
    pub fn action_upload<R, A>(
        &self,
        key: impl Display,
        field: impl IntoFieldPath<A::Input>,
        file: Attachment,
    ) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
        A: ActionOf<R, Model = R::Model, User = R::User>,
    {
        self.upload_for(
            &[
                ("resource", self.slug::<R>()),
                ("record", key.to_string()),
                ("action", A::NAME.to_owned()),
            ],
            field.into_field_path().as_str(),
            file,
        )
    }

    #[track_caller]
    fn upload_for(&self, target: &[(&str, String)], field: &str, file: Attachment) -> TestRequest {
        let query = form_urlencoded::Serializer::new(String::new())
            .extend_pairs(target.iter().map(|(name, value)| (*name, value.as_str())))
            .append_pair("field", field)
            .finish();
        self.app
            .post(format!("{}/uploads?{query}", self.path))
            .header("accept", "application/json")
            .attach("file", file)
    }

    /// Undoes the run of an undoable action, `POST {panel}/{resource}/undo/{id}`, at the `url` that the
    /// run's toast offers, which [`undo_url`](super::AssertableHalogenPage::undo_url) reads. It goes back
    /// with a toast that tells how the undo went.
    #[track_caller]
    pub fn undo(&self, url: &str) -> TestRequest {
        self.app.post(url)
    }

    /// Forgets the undo at `url` once its toast closes without the user picking "Undo",
    /// `DELETE {panel}/{resource}/undo/{id}`, which answers `204`.
    #[track_caller]
    pub fn forget_undo(&self, url: &str) -> TestRequest {
        self.app.delete(url)
    }

    /// Searches the panel's records for `search` as the command palette does,
    /// `GET {panel}/global-search?search=…`, whose answer
    /// [`assert_global_search`](super::AssertsGlobalSearch::assert_global_search) reads.
    #[track_caller]
    pub fn global_search(&self, search: &str) -> TestRequest {
        let query = form_urlencoded::Serializer::new(String::new())
            .append_pair("search", search)
            .finish();
        self.app.get(format!("{}/global-search?{query}", self.path))
    }

    /// Runs the action `A` on the record whose route key is `key`, with the `input` its modal
    /// collects, as the row's action does: `call_action::<PostResource, Publish>(post.id, ())`. The
    /// built-in actions run as any other, such as `call_action::<PostResource, DeleteAction>(post.id,
    /// ())`. An action that isn't one of the resource's fails to compile (D26).
    #[track_caller]
    pub fn call_action<R, A>(&self, key: impl Display, input: A::Input) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
        A: ActionOf<R, Model = R::Model, User = R::User>,
    {
        let key = key.to_string();
        self.app
            .post(self.record_url::<R>(&key, &format!("/actions/{}", A::NAME)))
            .header(IF_MATCH, self.version_of(&key))
            .json(input_map(A::NAME, input))
    }

    /// Reads what the modal of the record action `A` shows of the record whose route key is `key`, as
    /// the modal does while it opens, `GET /posts/5/action-modal?action=publish`, which
    /// [`assert_action_modal`](super::AssertsHalogenJson::assert_action_modal) reads. The modal is the
    /// run's: a user whom `A`'s `authorize` denies gets its `403`.
    #[track_caller]
    pub fn action_modal<R, A>(&self, key: impl Display) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
        A: ActionOf<R, Model = R::Model, User = R::User>,
    {
        self.modal_read::<R>(A::NAME, key, None)
    }

    /// Reads what the modal of `F`, an extra footer action in the modal of the record action `A`,
    /// shows of the record whose route key is `key`, from `parent`, the input that `A`'s modal holds
    /// as the browser sends it, valid or not:
    /// `footer_action_modal::<PostResource, Publish, SchedulePost>(post.id, input)`.
    #[track_caller]
    pub fn footer_action_modal<R, A, F>(&self, key: impl Display, parent: impl Serialize) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
        A: ActionOf<R, Model = R::Model, User = R::User>,
        F: FooterAction<A::Input, Model = R::Model, User = R::User>,
    {
        let name = format!("{}.{}", A::NAME, F::NAME);
        let parent = match serde_json::to_string(&parent) {
            Ok(parent) => parent,
            Err(error) => panic!("the input of `{}` doesn't serialize: {error}", A::NAME),
        };
        self.modal_read::<R>(&name, key, Some(&parent))
    }

    /// Runs `F`, an extra footer action in the modal of the record action `A`, on the record whose
    /// route key is `key`, with the `input` its own modal collects, as its button in `A`'s modal does:
    /// `call_footer_action::<PostResource, Publish, SchedulePost>(post.id, input)`. The run is under
    /// `F`'s own authorization.
    #[track_caller]
    pub fn call_footer_action<R, A, F>(&self, key: impl Display, input: F::Input) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
        A: ActionOf<R, Model = R::Model, User = R::User>,
        F: FooterAction<A::Input, Model = R::Model, User = R::User>,
    {
        let name = format!("{}.{}", A::NAME, F::NAME);
        let key = key.to_string();
        self.app
            .post(self.record_url::<R>(&key, &format!("/actions/{name}")))
            .header(IF_MATCH, self.version_of(&key))
            .json(input_map(&name, input))
    }

    /// Changes a live field of the modal of the record action `A` on the record whose route key is
    /// `key`, whose state before the change is `input`, which runs the field's `after_state_updated`
    /// and not the action: `action_form_state::<OrderResource, ShipWithCarrier>(order.id,
    /// FormData::new())`, then [`set`](TestFormState::set) with the field's new value. It is
    /// authorized as the run, so a user whom `A`'s `authorize` denies gets its `403`.
    #[track_caller]
    pub fn action_form_state<R, A>(&self, key: impl Display, input: FormData<A::Input>) -> TestFormState<A::Input>
    where
        R: Resource<U> + ModelResource + Default,
        A: ActionOf<R, Model = R::Model, User = R::User>,
    {
        let url = self.record_url::<R>(key, &format!("/actions/{}/form-state", A::NAME));
        TestFormState::new(self.app.post(url), input, Target::NoRecord)
    }

    /// Fetches the options of the select on `field` of the modal of the record action `A` on the record
    /// whose route key is `key`, filtered by the [`search`](Self::search):
    /// `action_options::<PostResource, ChangeAuthor>(post.id, ChangeAuthorInput::user_id)`. It is
    /// authorized as the run, as [`action_form_state`](Self::action_form_state) is.
    #[track_caller]
    pub fn action_options<R, A>(&self, key: impl Display, field: impl IntoFieldPath<A::Input>) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
        A: ActionOf<R, Model = R::Model, User = R::User>,
    {
        let path = format!("/actions/{}/fields/{}/options", A::NAME, field.into_field_path());
        self.app.get(self.record_url::<R>(key, &path))
    }

    /// Runs the resource action `A`, which runs on no record, with the `input` its modal collects, as
    /// a page's header or the table's toolbar does:
    /// `call_resource_action::<PostResource, SyncPartnerFeed>(())`. An action that isn't one of the
    /// resource's fails to compile (D26).
    #[track_caller]
    pub fn call_resource_action<R, A>(&self, input: A::Input) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
        A: ResourceAction<R>,
    {
        let path = format!("/actions/{}", A::NAME);
        self.app.post(self.url::<R>(&path)).json(input_map(A::NAME, input))
    }

    /// Changes a live field of the modal of the resource action `A`, as
    /// [`action_form_state`](Self::action_form_state) does for a record action's.
    #[track_caller]
    pub fn resource_action_form_state<R, A>(&self, input: FormData<A::Input>) -> TestFormState<A::Input>
    where
        R: Resource<U> + ModelResource + Default,
        A: ResourceAction<R>,
    {
        let path = format!("/actions/{}/form-state", A::NAME);
        TestFormState::new(self.app.post(self.url::<R>(&path)), input, Target::NoRecord)
    }

    /// Fetches the options of the select on `field` of the modal of the resource action `A`, as
    /// [`action_options`](Self::action_options) does for a record action's.
    #[track_caller]
    pub fn resource_action_options<R, A>(&self, field: impl IntoFieldPath<A::Input>) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
        A: ResourceAction<R>,
    {
        let path = format!("/actions/{}/fields/{}/options", A::NAME, field.into_field_path());
        self.app.get(self.url::<R>(&path))
    }

    /// Changes a live field of the modal of the bulk action `A`, as
    /// [`action_form_state`](Self::action_form_state) does for a record action's. It names no record,
    /// so the user needs `view_any` alone.
    #[track_caller]
    pub fn bulk_action_form_state<R, A>(&self, input: FormData<A::Input>) -> TestFormState<A::Input>
    where
        R: Resource<U> + ModelResource + Default,
        A: BulkActionOf<R, Model = R::Model, User = R::User>,
    {
        let path = format!("/bulk-actions/{}/form-state", A::NAME);
        TestFormState::new(self.app.post(self.list_url::<R>(&path)), input, Target::NoRecord)
    }

    /// Fetches the options of the select on `field` of the modal of the bulk action `A`, as
    /// [`action_options`](Self::action_options) does for a record action's. It names no record, so the
    /// user needs `view_any` alone.
    #[track_caller]
    pub fn bulk_action_options<R, A>(&self, field: impl IntoFieldPath<A::Input>) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
        A: BulkActionOf<R, Model = R::Model, User = R::User>,
    {
        let path = format!("/bulk-actions/{}/fields/{}/options", A::NAME, field.into_field_path());
        self.app.get(self.list_url::<R>(&path))
    }

    /// Runs the bulk action `A` on the records whose route keys are `keys`, with the `input` its
    /// modal collects, as the table's selection does:
    /// `call_bulk_action::<PostResource, DeleteBulkAction>([first.id, second.id], ())`.
    #[track_caller]
    pub fn call_bulk_action<R, A>(&self, keys: impl IntoIterator<Item = impl Display>, input: A::Input) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
        A: BulkActionOf<R, Model = R::Model, User = R::User>,
    {
        let keys: Vec<String> = keys.into_iter().map(|key| key.to_string()).collect();
        self.bulk_action::<R, A>(self.selection(keys, input_map(A::NAME, input)))
    }

    /// Runs the bulk collection action `A` on the records whose route keys are `keys`, with the
    /// `input` its modal collects, as the table's selection does:
    /// `call_bulk_collection_action::<SubscriberResource, EmailSelectedSubscribers>([first.id], input)`.
    #[track_caller]
    pub fn call_bulk_collection_action<R, A>(
        &self,
        keys: impl IntoIterator<Item = impl Display>,
        input: A::Input,
    ) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
        A: BulkCollectionAction<Model = R::Model, User = R::User>,
    {
        let keys: Vec<String> = keys.into_iter().map(|key| key.to_string()).collect();
        self.bulk_action::<R, A>(self.selection(keys, input_map(A::NAME, input)))
    }

    /// Runs the bulk action `A` on every record that the list matches with the
    /// [`search`](Self::search) and [`filter`](Self::filter)s, as the table's "select all" does.
    #[track_caller]
    pub fn call_bulk_action_on_matching<R, A>(&self, input: A::Input) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
        A: BulkActionOf<R, Model = R::Model, User = R::User>,
        T: TableOf<R::Model>,
    {
        self.bulk_action::<R, A>(json!({ "all": true, "except": [], "input": input_map(A::NAME, input) }))
    }

    /// Runs the bulk action `A` on every record that the list matches with the
    /// [`search`](Self::search) and [`filter`](Self::filter)s but those whose route keys are
    /// `except`, as the table does once "select all" is followed by deselecting rows:
    /// `call_bulk_action_on_matching_except::<SubscriberResource, UnsubscribeSelected>([kept.id], ())`.
    #[track_caller]
    pub fn call_bulk_action_on_matching_except<R, A>(
        &self,
        except: impl IntoIterator<Item = impl Display>,
        input: A::Input,
    ) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
        A: BulkActionOf<R, Model = R::Model, User = R::User>,
        T: TableOf<R::Model>,
    {
        let except: Vec<String> = except.into_iter().map(|key| key.to_string()).collect();
        self.bulk_action::<R, A>(json!({ "all": true, "except": except, "input": input_map(A::NAME, input) }))
    }

    /// Requests to the relation manager `M` on the record of `R` whose route key is `key`, on the
    /// record's relation page when its sub-navigation lists one for `M`, or else on its edit page's
    /// tab: `relation_manager::<UserResource, PostsRelationManager>(user.id)`. A manager of another
    /// model's relation fails to compile.
    pub fn relation_manager<R, M>(&self, key: impl Display) -> TestRelationManager<'a, U, M>
    where
        U: 'static,
        R: Resource<U> + ModelResource + Default,
        M: ManagesRelation<U> + OwnedBy<R::Model> + ModelResource + Default,
    {
        let relation = M::default().relationship();
        let resource = R::default();
        let record = format!("{}/{}/{}", self.path, self.slug::<R>(), key_segment(&key.to_string()));
        let is_page = resource
            .schema()
            .relation_managers()
            .iter()
            .any(|registered| registered.is_page() && registered.manager().relationship() == relation);
        TestRelationManager {
            app: self.app,
            relation,
            record,
            is_page,
            query: String::new(),
            types: PhantomData,
        }
    }

    fn record_page_url<R: Resource<U> + Default>(&self, key: impl Display, page: &str) -> String {
        format!(
            "{}/{}/{}/{page}",
            self.path,
            self.slug::<R>(),
            key_segment(&key.to_string())
        )
    }

    /// Visits the record page `P` of the record whose route key is `key`:
    /// `record_page::<SeoPreviewPage>(post.id)` is `/admin/posts/1/seo-preview`.
    #[track_caller]
    pub fn record_page<P>(&self, key: impl Display) -> TestRequest
    where
        P: RecordPage,
        P::Resource: Resource<U> + Default,
    {
        self.app.get(self.record_page_url::<P::Resource>(key, P::SLUG))
    }

    /// Submits the form of the record page `P` of the record whose route key is `key` with `input`,
    /// as JSON.
    #[track_caller]
    pub fn submit_record_page<P>(&self, key: impl Display, input: FormData<P::Data>) -> TestRequest
    where
        P: RecordPage,
        P::Resource: Resource<U> + Default,
    {
        save(self.app.patch(self.record_page_url::<P::Resource>(key, P::SLUG)), input)
    }

    /// Fetches the options of the select on `field` of the record page `P`'s form on the record whose
    /// route key is `key`, filtered by the [`search`](Self::search), as the select loads them.
    #[track_caller]
    pub fn record_page_options<P>(&self, key: impl Display, field: impl IntoFieldPath<P::Data>) -> TestRequest
    where
        P: RecordPage,
        P::Resource: Resource<U> + Default,
    {
        let page = self.record_page_url::<P::Resource>(key, P::SLUG);
        self.options_under(&page, field.into_field_path().as_str())
    }

    /// Uploads `file` for the file field at `field` of the record page `P`'s form on the record whose
    /// route key is `key`, as [`upload`](Self::upload) does for a resource's form.
    #[track_caller]
    pub fn record_page_upload<P>(
        &self,
        key: impl Display,
        field: impl IntoFieldPath<P::Data>,
        file: Attachment,
    ) -> TestRequest
    where
        P: RecordPage,
        P::Resource: Resource<U> + Default,
    {
        let page = record_page_path(&self.slug::<P::Resource>(), &key.to_string(), P::SLUG);
        self.upload_for(&[("page", page)], field.into_field_path().as_str(), file)
    }

    /// Uploads `file` for the file field at `field` of the schema page `P`'s form, as
    /// [`upload`](Self::upload) does for a resource's form.
    #[track_caller]
    pub fn page_upload<P: Page<User = U>>(&self, field: impl IntoFieldPath<P::Data>, file: Attachment) -> TestRequest {
        let page = match P::CLUSTER {
            Some(cluster) => cluster.path(P::SLUG),
            None => P::SLUG.to_owned(),
        };
        self.upload_for(&[("page", page)], field.into_field_path().as_str(), file)
    }

    /// The URL of the page `P`, schema, custom or dashboard, such as `/admin/settings`, under its
    /// cluster's path when it joins one, as `/admin/website/settings`, or the panel's own path for the
    /// home dashboard.
    pub fn page_url<P: PanelPage<User = U>>(&self) -> String {
        match (P::CLUSTER.or(self.cluster), P::SLUG) {
            (_, "") => self.path.clone(),
            (Some(cluster), slug) => format!("{}/{}", self.path, cluster.path(slug)),
            (None, slug) => format!("{}/{slug}", self.path),
        }
    }

    /// Fetches the options of the select on `field` of the schema page `P`'s form, filtered by the
    /// [`search`](Self::search).
    #[track_caller]
    pub fn page_options<P: Page<User = U>>(&self, field: impl IntoFieldPath<P::Data>) -> TestRequest {
        self.panel_page_options::<P>(field.into_field_path().as_str())
    }

    /// Fetches the options of the select on `field` of the dashboard `D`'s filters, filtered by the
    /// [`search`](Self::search).
    #[track_caller]
    pub fn dashboard_options<D: Dashboard<User = U>>(&self, field: impl IntoFieldPath<D::Filters>) -> TestRequest {
        self.panel_page_options::<D>(field.into_field_path().as_str())
    }

    #[track_caller]
    fn panel_page_options<P: PanelPage<User = U>>(&self, field: &str) -> TestRequest {
        self.options_under(&self.page_url::<P>(), field)
    }

    #[track_caller]
    fn options_under(&self, owner: &str, field: &str) -> TestRequest {
        let mut url = format!("{owner}/fields/{field}/options");
        if !self.query.is_empty() {
            url.push('?');
            url.push_str(&self.query);
        }
        self.app.get(url)
    }

    /// Visits the page `P`, schema or custom.
    #[track_caller]
    pub fn page<P: PanelPage<User = U>>(&self) -> TestRequest {
        self.app.get(self.page_url::<P>())
    }

    /// Submits the form of the schema page `P` with `input`, as JSON.
    #[track_caller]
    pub fn submit<P: Page<User = U>>(&self, input: FormData<P::Data>) -> TestRequest {
        save(self.app.patch(self.page_url::<P>()), input)
    }

    /// Changes a live field of the schema page `P`'s form, whose state before the change is `input`,
    /// which runs the field's `after_state_updated`: `page_form_state::<SettingsPage>(FormData::new())`,
    /// then [`set`](TestFormState::set) with the field's new value.
    #[track_caller]
    pub fn page_form_state<P: Page<User = U>>(&self, input: FormData<P::Data>) -> TestFormState<P::Data> {
        let url = format!("{}/form-state", self.page_url::<P>());
        TestFormState::new(self.app.post(url), input, Target::NoRecord)
    }

    /// Runs the action `A` in the header of the page `P`, schema or custom, with the `input` its modal
    /// collects: `call_page_action::<SettingsPage, PurgeCache>(())`.
    #[track_caller]
    pub fn call_page_action<P, A>(&self, input: A::Input) -> TestRequest
    where
        P: PanelPage<User = U>,
        A: PageAction<P>,
    {
        let url = format!("{}/actions/{}", self.page_url::<P>(), A::NAME);
        self.app.post(url).json(input_map(A::NAME, input))
    }

    /// Changes a live field of the modal of the page action `A`, as
    /// [`action_form_state`](Self::action_form_state) does for a record action's.
    #[track_caller]
    pub fn page_action_form_state<P, A>(&self, input: FormData<A::Input>) -> TestFormState<A::Input>
    where
        P: PanelPage<User = U>,
        A: PageAction<P>,
    {
        let url = format!("{}/actions/{}/form-state", self.page_url::<P>(), A::NAME);
        TestFormState::new(self.app.post(url), input, Target::NoRecord)
    }

    /// Fetches the options of the select on `field` of the modal of the page action `A`, as
    /// [`action_options`](Self::action_options) does for a record action's.
    #[track_caller]
    pub fn page_action_options<P, A>(&self, field: impl IntoFieldPath<A::Input>) -> TestRequest
    where
        P: PanelPage<User = U>,
        A: PageAction<P>,
    {
        self.options_under(
            &format!("{}/actions/{}", self.page_url::<P>(), A::NAME),
            field.into_field_path().as_str(),
        )
    }

    /// Runs the form action `A` of the form of the schema page `P`, whose state is `input`:
    /// `call_page_form_action::<SettingsPage, SendTestEmail>(FormData::new())`.
    #[track_caller]
    pub fn call_page_form_action<P, A>(&self, input: FormData<P::Data>) -> TestFormAction<P::Data>
    where
        P: Page<User = U>,
        A: FormAction<P::Data>,
    {
        let url = format!("{}/form-actions/{}", self.page_url::<P>(), A::NAME);
        TestFormAction::new(self.app.post(url), input)
    }

    fn selection(&self, keys: Vec<String>, input: Map<String, Value>) -> Value {
        let versions: BTreeMap<&String, &str> = keys.iter().map(|key| (key, self.version_of(key))).collect();
        json!({ "keys": keys, "versions": versions, "input": input })
    }

    #[track_caller]
    fn bulk_action<R: Resource<U> + Default, A: ActionName>(&self, body: Value) -> TestRequest {
        let path = format!("/bulk-actions/{}", A::NAME);
        self.app.post(self.list_url::<R>(&path)).json(body)
    }

    fn saved_views_url<R: Resource<U> + Default>(&self, path: &str) -> String {
        format!("{}/{}/saved-views{path}", self.path, self.list_path::<R>())
    }

    pub(super) fn record_url<R: Resource<U> + Default>(&self, key: impl Display, path: &str) -> String {
        self.url::<R>(&format!("/{}{path}", key_segment(&key.to_string())))
    }

    fn modal_url<R: Resource<U> + Default>(&self, name: &str, value: &str) -> String {
        let mut query = form_urlencoded::Serializer::new(self.query.clone());
        query.append_pair(name, value);
        format!("{}/{}?{}", self.path, self.slug::<R>(), query.finish())
    }

    fn modal_read<R: Resource<U> + Default>(&self, name: &str, key: impl Display, input: Option<&str>) -> TestRequest {
        let mut query = form_urlencoded::Serializer::new(self.query.clone());
        query.append_pair("action", name);
        if let Some(input) = input {
            query.append_pair("input", input);
        }
        let key = key_segment(&key.to_string());
        let url = format!(
            "{}/{}/{key}/action-modal?{}",
            self.path,
            self.slug::<R>(),
            query.finish()
        );
        self.app.get(url).header("accept", "application/json")
    }

    pub(super) fn slug<R: Resource<U> + Default>(&self) -> String {
        let resource = R::default();
        let slug = match (self.cluster, resource.identity().cluster()) {
            (Some(cluster), None) => cluster.path(resource.identity().slug()),
            _ => resource.identity().slug().to_owned(),
        };
        match self.parent.strip_prefix('/') {
            Some(parent) => format!("{parent}/{slug}"),
            None => slug,
        }
    }

    // The list's path under the panel, its lens's when the requests go to one.
    pub(super) fn list_path<R: Resource<U> + Default>(&self) -> String {
        let slug = self.slug::<R>();
        match &self.lens {
            Some(lens) => lens_path(&slug, lens),
            None => slug,
        }
    }

    fn list_url<R: Resource<U> + Default>(&self, path: &str) -> String {
        self.url_at(&self.list_path::<R>(), path)
    }

    fn url<R: Resource<U> + Default>(&self, path: &str) -> String {
        self.url_at(&self.slug::<R>(), path)
    }

    fn url_at(&self, base: &str, path: &str) -> String {
        let mut url = format!("{}/{base}{path}", self.path);
        if !self.query.is_empty() {
            url.push('?');
            url.push_str(&self.query);
        }
        url
    }
}

#[track_caller]
fn input_map(action: &str, input: impl Serialize) -> Map<String, Value> {
    match serde_json::to_value(input) {
        Ok(Value::Object(input)) => input,
        Ok(_) => Map::new(),
        Err(error) => panic!("the input of `{action}` doesn't serialize: {error}"),
    }
}

fn sort_value(column: &str, direction: SortDirection) -> String {
    match direction {
        SortDirection::Asc => column.to_owned(),
        SortDirection::Desc => format!("-{column}"),
    }
}

#[track_caller]
fn filter_pairs(name: &str, value: impl Serialize) -> Vec<(String, String)> {
    let value = serde_json::to_value(value)
        .unwrap_or_else(|error| panic!("the value of the filter `{name}` doesn't serialize: {error}"));
    let mut pairs = Vec::new();
    nested_pairs(format!("filter[{name}]"), &value, &mut pairs);
    pairs
}

#[track_caller]
fn nested_pairs(key: String, value: &Value, pairs: &mut Vec<(String, String)>) {
    match value {
        Value::String(text) => pairs.push((key, text.clone())),
        Value::Number(_) | Value::Bool(_) => pairs.push((key, value.to_string())),
        Value::Array(items) if items.iter().any(Value::is_object) => {
            for (position, item) in items.iter().enumerate() {
                nested_pairs(format!("{key}[{position}]"), item, pairs);
            }
        }
        Value::Array(items) => {
            for item in items {
                nested_pairs(format!("{key}[]"), item, pairs);
            }
        }
        Value::Object(fields) => {
            for (field, value) in fields {
                nested_pairs(format!("{key}[{field}]"), value, pairs);
            }
        }
        Value::Null => {}
    }
}

// What a write over whichever version the record has sends.
const ANY_VERSION: &str = "*";
const IF_MATCH: &str = "if-match";

// A save of `input` over the version that it names, or any.
fn save<M>(request: TestRequest, mut input: FormData<M>) -> TestRequest {
    let version = input.take_version();
    request
        .header(IF_MATCH, version.as_deref().unwrap_or(ANY_VERSION))
        .json(input.into_values())
}

/// Requests to a relation manager of a record, such as
/// `app.halogen().relation_manager::<UserResource, PostsRelationManager>(user.id)`, which each
/// return the framework's `TestRequest`. The page's requests carry the manager's table state in its
/// namespace, as `posts[search]`, which [`search`](Self::search), [`sort`](Self::sort) and
/// [`filter`](Self::filter) add.
///
/// `U` is the panel's user model, and `M` the manager, whose related model's [`FormData`] its form
/// takes, and whose actions its rows and toolbar run.
pub struct TestRelationManager<'a, U, M> {
    app: &'a Application,
    relation: &'static str,
    record: String,
    is_page: bool,
    query: String,
    types: PhantomData<fn() -> (U, M)>,
}

impl<'a, U, M> std::fmt::Debug for TestRelationManager<'a, U, M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TestRelationManager")
            .field("relation", &self.relation)
            .field("record", &self.record)
            .field("is_page", &self.is_page)
            .field("query", &self.query)
            .finish_non_exhaustive()
    }
}

impl<U, M> Clone for TestRelationManager<'_, U, M> {
    fn clone(&self) -> Self {
        Self {
            app: self.app,
            relation: self.relation,
            record: self.record.clone(),
            is_page: self.is_page,
            query: self.query.clone(),
            types: PhantomData,
        }
    }
}

impl<U, M: ModelResource> TestRelationManager<'_, U, M> {
    /// Adds the manager's table state to the page's query string, under its namespace: `[("page", 2)]`
    /// is `posts[page]=2`, and `[("filter[status]", "draft")]` is `posts[filter][status]=draft`.
    pub fn query<K: AsRef<str>, V: Display>(mut self, pairs: impl IntoIterator<Item = (K, V)>) -> Self {
        let mut query = form_urlencoded::Serializer::new(std::mem::take(&mut self.query));
        for (key, value) in pairs {
            let key = key.as_ref();
            let (name, rest) = key.split_once('[').map_or((key, ""), |(name, rest)| (name, rest));
            let rest = if rest.is_empty() {
                String::new()
            } else {
                format!("[{rest}")
            };
            query.append_pair(&format!("{}[{name}]{rest}", self.relation), &value.to_string());
        }
        self.query = query.finish();
        self
    }

    /// Searches the manager's table: `posts[search]=…`.
    pub fn search(self, search: &str) -> Self {
        self.query([("search", search)])
    }

    /// Sorts the manager's table by `column` of the related model, as `sort(Post::title,
    /// SortDirection::Desc)`, which is `posts[sort]=-title`.
    pub fn sort<C: ModelColumn<M::Model>>(self, column: C, direction: SortDirection) -> Self {
        self.query([("sort", sort_value(column.name(), direction))])
    }

    /// Sets the manager's filter on `column` of the related model to `value`, as
    /// [`TestPanel::filter`] does: `posts[filter][published]=true`.
    #[track_caller]
    pub fn filter<C: ModelColumn<M::Model>>(self, column: C, value: impl Serialize) -> Self {
        self.query(filter_pairs(column.name(), value))
    }

    /// The page's prop that holds the manager's table, such as `relationManager:posts`.
    pub fn prop(&self) -> String {
        prop_name(self.relation)
    }

    /// The URL of the page that shows the manager, with its table state: its relation page, such as
    /// `/admin/posts/1/comments`, or else the edit page with its tab open, `?relation=posts`. Either
    /// sends its table with the page.
    pub fn page_url(&self) -> String {
        if self.is_page {
            self.page_url_with("")
        } else {
            self.page_url_with(&format!("{RELATION}={}", self.relation))
        }
    }

    /// Visits the page that shows the manager, which sends its table with the page.
    #[track_caller]
    pub fn page(&self) -> TestRequest {
        self.app.get(self.page_url())
    }

    /// Reloads the manager's table alone, as its page does: an Inertia partial reload of the page,
    /// whose URL doesn't name the edit page's open tab, for the panel's asset `version`, which
    /// [`TestPanel::asset_version`] reads. Read its response with
    /// [`assert_halogen_partial_reload`](super::AssertsHalogenPages::assert_halogen_partial_reload).
    #[track_caller]
    pub fn reload(&self, version: &str) -> TestRequest {
        let component = if self.is_page {
            PageComponent::ResourcesRelated
        } else {
            PageComponent::ResourcesEdit
        };
        self.app
            .get(self.page_url_with(""))
            .header("x-inertia", "true")
            .header("x-inertia-version", version)
            .header("x-inertia-partial-component", component.as_str())
            .header("x-inertia-partial-data", self.prop())
    }

    /// Creates a related record from the form's `input`, as the create modal does.
    #[track_caller]
    pub fn store(&self, input: FormData<M::Model>) -> TestRequest {
        self.store_raw(input.into_values())
    }

    /// Creates a related record from `input`, as JSON, which needn't be what the form sends: the values of its extra
    /// input too.
    #[track_caller]
    pub fn store_raw(&self, input: impl Serialize) -> TestRequest {
        self.app.post(self.url("")).json(input)
    }

    /// Changes a live field of the create modal's form, whose state before the change is `input`,
    /// which runs the field's `after_state_updated`, as [`TestPanel::form_state`] does for a
    /// resource's: [`record`](TestFormState::record) for the edit modal's.
    #[track_caller]
    pub fn form_state(&self, input: FormData<M::Model>) -> TestFormState<M::Model> {
        TestFormState::new(self.app.post(self.url("/form-state")), input, Target::Record)
    }

    /// Fetches the edit modal's record, whose route key is `key`.
    #[track_caller]
    pub fn edit(&self, key: impl Display) -> TestRequest {
        self.app.get(self.url(&format!("/{}", key_segment(&key.to_string()))))
    }

    /// Updates the related record whose route key is `key` from the form's `input`.
    #[track_caller]
    pub fn update(&self, key: impl Display, input: FormData<M::Model>) -> TestRequest {
        save(
            self.app.patch(self.url(&format!("/{}", key_segment(&key.to_string())))),
            input,
        )
    }

    /// Updates the related record whose route key is `key` from `input`, as JSON, which needn't be what the form
    /// sends: the values of the manager's join row under `join_row`, as the Edit modal holds them.
    #[track_caller]
    pub fn update_raw(&self, key: impl Display, input: impl Serialize) -> TestRequest {
        self.app
            .patch(self.url(&format!("/{}", key_segment(&key.to_string()))))
            .header(IF_MATCH, ANY_VERSION)
            .json(input)
    }

    /// Fetches the View modal's record, whose route key is `key`, which the rows' `ViewAction` opens.
    #[track_caller]
    pub fn view(&self, key: impl Display) -> TestRequest {
        self.app
            .get(self.url(&format!("/{}?operation=view", key_segment(&key.to_string()))))
    }

    /// Runs the row action `A`, such as `DetachAction` or the host's `Publish`, on the related record
    /// whose route key is `key`, with the `input` its modal collects.
    #[track_caller]
    pub fn call_action<A: ActionOf<M, Model = M::Model, User = M::User>>(
        &self,
        key: impl Display,
        input: A::Input,
    ) -> TestRequest {
        let path = format!("/{}/actions/{}", key_segment(&key.to_string()), A::NAME);
        self.app
            .post(self.url(&path))
            .header(IF_MATCH, ANY_VERSION)
            .json(input_map(A::NAME, input))
    }

    /// Changes a live field of the modal of the row action `A` on the related record whose route key
    /// is `key`, as [`TestPanel::action_form_state`] does for a resource's.
    #[track_caller]
    pub fn action_form_state<A: ActionOf<M, Model = M::Model, User = M::User>>(
        &self,
        key: impl Display,
        input: FormData<A::Input>,
    ) -> TestFormState<A::Input> {
        let path = format!("/{}/actions/{}/form-state", key_segment(&key.to_string()), A::NAME);
        TestFormState::new(self.app.post(self.url(&path)), input, Target::NoRecord)
    }

    /// Changes a live field of the modal of the toolbar action `A`, as
    /// [`TestPanel::bulk_action_form_state`] does for a resource's.
    #[track_caller]
    pub fn bulk_action_form_state<A: BulkActionOf<M, Model = M::Model, User = M::User>>(
        &self,
        input: FormData<A::Input>,
    ) -> TestFormState<A::Input> {
        let path = format!("/bulk-actions/{}/form-state", A::NAME);
        TestFormState::new(self.app.post(self.url(&path)), input, Target::NoRecord)
    }

    /// Fetches the options of the select on `field` of the modal of the row action `A` on the related
    /// record whose route key is `key`, whose label contains `search`, as
    /// [`TestPanel::action_options`] does for a resource's.
    #[track_caller]
    pub fn action_options<A: ActionOf<M, Model = M::Model, User = M::User>>(
        &self,
        key: impl Display,
        field: impl IntoFieldPath<A::Input>,
        search: &str,
    ) -> TestRequest {
        let key = key_segment(&key.to_string());
        self.options_under(
            &format!("/{key}/actions/{}", A::NAME),
            field.into_field_path().as_str(),
            search,
        )
    }

    /// Fetches the options of the select on `field` of the modal of the toolbar action `A`, whose
    /// label contains `search`, as [`TestPanel::bulk_action_options`] does for a resource's.
    #[track_caller]
    pub fn bulk_action_options<A: BulkActionOf<M, Model = M::Model, User = M::User>>(
        &self,
        field: impl IntoFieldPath<A::Input>,
        search: &str,
    ) -> TestRequest {
        self.options_under(
            &format!("/bulk-actions/{}", A::NAME),
            field.into_field_path().as_str(),
            search,
        )
    }

    /// Runs the toolbar action `A`, such as `DetachBulkAction`, on the related records whose route
    /// keys are `keys`, with the `input` its modal collects.
    #[track_caller]
    pub fn call_bulk_action<A: BulkActionOf<M, Model = M::Model, User = M::User>>(
        &self,
        keys: impl IntoIterator<Item = impl Display>,
        input: A::Input,
    ) -> TestRequest {
        let keys: Vec<String> = keys.into_iter().map(|key| key.to_string()).collect();
        let versions: BTreeMap<&String, &str> = keys.iter().map(|key| (key, ANY_VERSION)).collect();
        self.app
            .post(self.url(&format!("/bulk-actions/{}", A::NAME)))
            .json(json!({ "keys": keys, "versions": versions, "input": input_map(A::NAME, input) }))
    }

    /// Runs the header action `A`, `AttachAction` or `AssociateAction`, on the records whose keys are
    /// `keys`, as its modal does.
    #[track_caller]
    pub fn link<A: ManagerHeaderAction>(&self, keys: impl IntoIterator<Item = impl Display>) -> TestRequest {
        let keys: Vec<String> = keys.into_iter().map(|key| key.to_string()).collect();
        self.app
            .post(self.url(&format!("/actions/{}", A::ACTION.name())))
            .json(json!({ "records": keys }))
    }

    /// Runs `AttachAction` on the records whose keys are `keys`, with `join_row`, the values of the
    /// manager's `join_row_form`, for each join row it writes, as in
    /// `attach([news.id], FormData::new().set(Beat::lead_editor, true))`.
    #[track_caller]
    pub fn attach<J>(&self, keys: impl IntoIterator<Item = impl Display>, join_row: FormData<J>) -> TestRequest {
        let keys: Vec<String> = keys.into_iter().map(|key| key.to_string()).collect();
        let mut input = join_row.into_values();
        input.insert(LINKED.to_owned(), json!(keys));
        self.app
            .post(self.url(&format!("/actions/{}", ManagerAction::Attach.name())))
            .json(Value::Object(input))
    }

    /// Fetches the records that the header action `A` may link, whose title contains `search`.
    #[track_caller]
    pub fn linkable<A: ManagerHeaderAction>(&self, search: &str) -> TestRequest {
        let search = form_urlencoded::Serializer::new(String::new())
            .append_pair("search", search)
            .finish();
        self.app.get(self.url(&format!(
            "/actions/{}/fields/{LINKED}/options?{search}",
            A::ACTION.name()
        )))
    }

    /// Fetches the table that the picker of the header action `A` opens, as
    /// [`search`](Self::search), [`filter`](Self::filter) and [`sort`](Self::sort) set it.
    #[track_caller]
    pub fn linkable_table<A: ManagerHeaderAction>(&self) -> TestRequest {
        self.app
            .get(self.table_url(&format!("/actions/{}/fields/{LINKED}/table", A::ACTION.name())))
    }

    /// Fetches the table that the relationship select on `field` of the manager's form opens, as
    /// [`search`](Self::search), [`filter`](Self::filter) and [`sort`](Self::sort) set it.
    #[track_caller]
    pub fn select_table(&self, field: impl IntoFieldPath<M::Model>) -> TestRequest {
        let field = field.into_field_path();
        self.app.get(self.table_url(&format!("/fields/{field}/table")))
    }

    /// Fetches the options of the select on `field` of the manager's form, whose title contains
    /// `search`.
    #[track_caller]
    pub fn options(&self, field: impl IntoFieldPath<M::Model>, search: &str) -> TestRequest {
        self.options_under("", field.into_field_path().as_str(), search)
    }

    #[track_caller]
    fn options_under(&self, owner: &str, field: &str, search: &str) -> TestRequest {
        let search = form_urlencoded::Serializer::new(String::new())
            .append_pair("search", search)
            .finish();
        self.app
            .get(self.url(&format!("{owner}/fields/{field}/options?{search}")))
    }

    /// Starts an export of the owner's related records that the manager's table, as
    /// [`search`](Self::search) and [`filter`](Self::filter) set it, selects, as its header's Export
    /// does with the columns that it starts with checked: a redirect to the one-time link of a file to
    /// download, which `follow_redirects` takes, or a queued export.
    #[track_caller]
    pub fn export(&self) -> TestRequest {
        self.export_with(ExportChoice::new())
    }

    /// Starts an export as [`export`](Self::export) does, with the columns, the kind of file and the
    /// selected records that `choice` picks in the export's dialog.
    #[track_caller]
    pub fn export_with(&self, choice: ExportChoice) -> TestRequest {
        let mut body = json!({ "query": self.query });
        body.as_object_mut()
            .expect("the body is an object")
            .extend(choice.into_body());
        self.app.post(self.url("/exports")).json(body)
    }

    /// Imports `file` into the owner's related records, as the manager's import dialog sends it, as
    /// [`TestPanel::import`] does into a resource's.
    #[track_caller]
    pub fn import(&self, file: impl AsRef<[u8]>, mapping: ImportMapping<M::Model>) -> TestRequest {
        let name = if file.as_ref().starts_with(b"PK\x03\x04") {
            "import.xlsx"
        } else {
            "import.csv"
        };
        self.app
            .post(self.url("/imports"))
            .from(&self.page_url())
            .form(mapping.into_form())
            .attach("file", Attachment::from_data(file.as_ref().to_vec(), name))
    }

    fn url(&self, path: &str) -> String {
        format!("{}/relations/{}{path}", self.record, self.relation)
    }

    // A select's table keeps its query out of the manager's namespace.
    fn table_url(&self, path: &str) -> String {
        format!("{}?{}", self.url(path), scoped_query(&self.query, self.relation))
    }

    fn page_url_with(&self, open: &str) -> String {
        let query: Vec<&str> = [open, &self.query]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect();
        let page = if self.is_page {
            format!("{}/{}", self.record, relation_slug(self.relation))
        } else {
            format!("{}/edit", self.record)
        };
        if query.is_empty() {
            page
        } else {
            format!("{page}?{}", query.join("&"))
        }
    }
}

impl<U: PanelUser, T> TestPanel<'_, U, T> {
    /// Runs `callback` in a context of its own as the panel's request runs its code: in the panel,
    /// and under the tenant that [`tenant`](Self::tenant) names. Work that the test runs itself, rather
    /// than through a request, reaches the tenant's records and builds its URLs under the tenant this
    /// way, as `PostResource::url(..)`, a queued import that the test stores, or a resource's records
    /// as the editor reaches them:
    ///
    /// ```ignore
    /// let outcome = app
    ///     .halogen()
    ///     .tenant(&forge)
    ///     .scope(async || {
    ///         let panel = halogen::panel::<User>().await?;
    ///         Ok(panel.records(&editor, "posts").await?.run("delete", selected, Map::new()).await?)
    ///     })
    ///     .await?;
    /// ```
    ///
    /// Outside it, no tenant was identified, and a tenant-owned resource reaches none of its records.
    ///
    /// # Errors
    ///
    /// Fails when the panel isn't registered, as `callback` fails.
    pub async fn scope<R>(&self, callback: impl AsyncFnOnce() -> laravel::Result<R>) -> laravel::Result<R> {
        self.app
            .scope(async || {
                let panel = self.registered().await?;
                self.workplace(&panel)?.enter();
                callback().await
            })
            .await
    }

    /// The panel's Inertia asset version, which an Inertia visit sends as `x-inertia-version` and
    /// which a visit with another answers with a `409`:
    /// `.header("x-inertia-version", app.halogen::<User>().asset_version().await)`.
    ///
    /// # Panics
    ///
    /// When the panel isn't registered, or has no renderer.
    pub async fn asset_version(&self) -> String {
        let panel = self.registered().await.unwrap_or_else(|error| panic!("{error}"));
        panel
            .asset_version()
            .unwrap_or_else(|| panic!("the panel `{}` has no renderer, so no asset version", self.panel))
    }

    pub(super) async fn registered(&self) -> laravel::Result<Arc<AnyPanel<U>>> {
        laravel::resolve::<Panels>()
            .await?
            .find::<U>(Some(self.panel))
            .ok_or_else(|| laravel::Error::msg(format!("the panel `{}` isn't registered", self.panel)))
    }

    fn workplace(&self, panel: &AnyPanel<U>) -> laravel::Result<Workplace> {
        let tenant = self
            .tenant
            .as_ref()
            .map(|tenant| tenant(panel.tenancy.attribute()))
            .transpose()?;
        Ok(Workplace::of(panel, tenant))
    }
}
