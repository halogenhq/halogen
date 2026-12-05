use std::fmt::Display;
use std::marker::PhantomData;

use laravel::Application;
use laravel::http::client::Attachment;
use laravel::testing::{MakesHttpRequests, TestRequest};
use serde::Serialize;
use serde_json::{Map, Value, json};

use super::{FormData, TestFormState};
use crate::action::{Action, ActionName, BulkAction, PageAction};
use crate::relation_manager::{
    LINKED, ManagerHeaderAction, ManagerRecordAction, ManagesRelation, OwnedBy, RELATION, prop_name,
};
use crate::resource::key_segment;
use crate::{ModelResource, Page, Resource};

/// Requests to a panel's resources, named after the resource's actions, such as
/// `app.halogen().edit::<PostResource>(post.id)`, and to its schema pages, such as
/// `app.halogen().page::<SettingsPage>()`. Each returns the framework's `TestRequest`, to
/// authenticate and send as any other: `.acting_as(&user).await`.
///
/// `U` is the panel's user model, which the resource determines.
pub struct TestPanel<'a, U> {
    app: &'a Application,
    path: String,
    query: String,
    user: PhantomData<fn() -> U>,
}

impl<'a, U> TestPanel<'a, U> {
    pub(super) fn new(app: &'a Application) -> Self {
        Self {
            app,
            path: "/admin".to_owned(),
            query: String::new(),
            user: PhantomData,
        }
    }

    /// The path the panel is mounted at, as given to `Panel::path`.
    pub fn path(mut self, path: &str) -> Self {
        self.path = path.trim_end_matches('/').to_owned();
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

    /// Sorts the table by a column, as clicking its header does: `sort("title")` sorts ascending,
    /// and `sort("-title")` descending, as the query string spells it.
    pub fn sort(self, column: &str) -> Self {
        self.query([("sort", column)])
    }

    /// Sets the table's filter `name`, as the filters form does: `?filter[name]=value`.
    pub fn filter(self, name: &str, value: impl Display) -> Self {
        self.query([(format!("filter[{name}]"), value)])
    }

    /// The URL of the resource's list page, such as `/admin/posts`, with the query string.
    pub fn index_url<R: Resource<U> + Default>(&self) -> String {
        self.url::<R>("")
    }

    /// The URL of the resource's create page, such as `/admin/posts/create`.
    pub fn create_url<R: Resource<U> + Default>(&self) -> String {
        self.url::<R>("/create")
    }

    /// The URL of the View page of the record whose route key is `key`, such as `/admin/posts/1`.
    pub fn show_url<R: Resource<U> + Default>(&self, key: impl Display) -> String {
        self.record_url::<R>(key, "")
    }

    /// The URL of the edit page of the record whose route key is `key`, such as `/admin/posts/1/edit`.
    pub fn edit_url<R: Resource<U> + Default>(&self, key: impl Display) -> String {
        self.record_url::<R>(key, "/edit")
    }

    /// Visits the list page.
    #[track_caller]
    pub fn index<R: Resource<U> + Default>(&self) -> TestRequest {
        self.app.get(self.index_url::<R>())
    }

    /// Visits the create page.
    #[track_caller]
    pub fn create<R: Resource<U> + Default>(&self) -> TestRequest {
        self.app.get(self.create_url::<R>())
    }

    /// Starts an export of the list, as its search, filters, tab and sort select it, as the list's
    /// Export button does: a redirect to the one-time link of a file to download, which
    /// `follow_redirects` takes, or a queued export.
    #[track_caller]
    pub fn export<R: Resource<U> + Default>(&self) -> TestRequest {
        self.app
            .post(format!("{}/{}/exports", self.path, R::default().slug()))
            .json(json!({ "query": self.query }))
    }

    /// Imports `csv`, the text of a CSV file, as the list's import dialog sends it: `mapping` names the
    /// file's header that each of the import's columns reads, an empty one leaves the column out, and
    /// a column that it doesn't name reads the header that is its name or label.
    #[track_caller]
    pub fn import<'m, R: Resource<U> + Default>(
        &self,
        csv: &str,
        mapping: impl IntoIterator<Item = (&'m str, &'m str)>,
    ) -> TestRequest {
        let mapping: Vec<(String, &str)> = mapping
            .into_iter()
            .map(|(column, header)| (format!("mapping[{column}]"), header))
            .collect();
        self.app
            .post(self.url::<R>("/import"))
            .form(mapping)
            .attach("file", Attachment::from_data(csv.to_owned(), "import.csv"))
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
        TestFormState::new(self.app.post(self.url::<R>("/form-state")), input)
    }

    /// Visits the View page of the record whose route key is `key`.
    #[track_caller]
    pub fn show<R: Resource<U> + Default>(&self, key: impl Display) -> TestRequest {
        self.app.get(self.show_url::<R>(key))
    }

    /// Visits the edit page of the record whose route key is `key`.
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
        self.update_raw::<R>(key, input.into_values())
    }

    /// Updates the record whose route key is `key` from `input`, as JSON, which needn't be what the
    /// form sends.
    #[track_caller]
    pub fn update_raw<R: Resource<U> + Default>(&self, key: impl Display, input: impl Serialize) -> TestRequest {
        self.app.patch(self.record_url::<R>(key, "")).json(input)
    }

    /// Fetches the options of the relationship select on `field`, filtered by the
    /// [`search`](Self::search).
    #[track_caller]
    pub fn options<R: Resource<U> + Default>(&self, field: &str) -> TestRequest {
        self.app.get(self.url::<R>(&format!("/fields/{field}/options")))
    }

    /// Fetches the options of the relationship filter named `filter`, filtered by the
    /// [`search`](Self::search), or the options of the related records whose keys
    /// `query([("values[]", key)])` names.
    #[track_caller]
    pub fn filter_options<R: Resource<U> + Default>(&self, filter: &str) -> TestRequest {
        self.app.get(self.url::<R>(&format!("/filters/{filter}/options")))
    }

    /// Runs the action `A` on the record whose route key is `key`, with the `input` its modal
    /// collects, as the row's action does: `call_action::<PostResource, Publish>(post.id, ())`. The
    /// built-in actions run as any other, such as `call_action::<PostResource, DeleteAction>(post.id,
    /// ())`. An action that isn't one of the resource's fails to compile (D26).
    #[track_caller]
    pub fn call_action<R, A>(&self, key: impl Display, input: A::Input) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
        A: Action<R>,
    {
        let path = format!("/actions/{}", A::NAME);
        self.app
            .post(self.record_url::<R>(key, &path))
            .json(input_map(A::NAME, input))
    }

    /// Runs the bulk action `A` on the records whose route keys are `keys`, with the `input` its
    /// modal collects, as the table's selection does:
    /// `call_bulk_action::<PostResource, DeleteBulkAction>([first.id, second.id], ())`.
    #[track_caller]
    pub fn call_bulk_action<R, A>(&self, keys: impl IntoIterator<Item = impl Display>, input: A::Input) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
        A: BulkAction<R>,
    {
        let keys: Vec<String> = keys.into_iter().map(|key| key.to_string()).collect();
        self.bulk_action::<R, A>(json!({ "keys": keys, "input": input_map(A::NAME, input) }))
    }

    /// Runs the bulk action `A` on every record that the list matches with the
    /// [`search`](Self::search) and [`filter`](Self::filter)s, as the table's "select all" does.
    #[track_caller]
    pub fn call_bulk_action_on_matching<R, A>(&self, input: A::Input) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
        A: BulkAction<R>,
    {
        self.bulk_action::<R, A>(json!({ "all": true, "input": input_map(A::NAME, input) }))
    }

    /// Requests to the relation manager `M` on the edit page of the record of `R` whose route key is
    /// `key`: `relation_manager::<UserResource, PostsRelationManager>(user.id)`. A manager of
    /// another model's relation fails to compile.
    pub fn relation_manager<R, M>(&self, key: impl Display) -> TestRelationManager<'a, U, M::Related>
    where
        R: Resource<U> + ModelResource + Default,
        M: ManagesRelation<U> + OwnedBy<R::Model> + Default,
    {
        let relation = M::default().relationship();
        let record = format!(
            "{}/{}/{}",
            self.path,
            R::default().slug(),
            key_segment(&key.to_string())
        );
        TestRelationManager {
            app: self.app,
            relation,
            record,
            query: String::new(),
            types: PhantomData,
        }
    }

    /// The URL of the schema page `P`, such as `/admin/settings`.
    pub fn page_url<P: Page<User = U>>(&self) -> String {
        format!("{}/{}", self.path, P::SLUG)
    }

    /// Visits the schema page `P`.
    #[track_caller]
    pub fn page<P: Page<User = U>>(&self) -> TestRequest {
        self.app.get(self.page_url::<P>())
    }

    /// Submits the form of the schema page `P` with `input`, as JSON.
    #[track_caller]
    pub fn submit<P: Page<User = U>>(&self, input: FormData<P::Data>) -> TestRequest {
        self.app.patch(self.page_url::<P>()).json(input.into_values())
    }

    /// Runs the action `A` in the header of the schema page `P`, with the `input` its modal collects:
    /// `call_page_action::<ProfilePage, RegenerateApiToken>(())`.
    #[track_caller]
    pub fn call_page_action<P, A>(&self, input: A::Input) -> TestRequest
    where
        P: Page<User = U>,
        A: PageAction<P>,
    {
        let url = format!("{}/actions/{}", self.page_url::<P>(), A::NAME);
        self.app.post(url).json(input_map(A::NAME, input))
    }

    #[track_caller]
    fn bulk_action<R: Resource<U> + Default, A: ActionName>(&self, body: Value) -> TestRequest {
        let path = format!("/bulk-actions/{}", A::NAME);
        self.app.post(self.url::<R>(&path)).json(body)
    }

    fn record_url<R: Resource<U> + Default>(&self, key: impl Display, path: &str) -> String {
        self.url::<R>(&format!("/{}{path}", key_segment(&key.to_string())))
    }

    fn url<R: Resource<U> + Default>(&self, path: &str) -> String {
        let resource = R::default();
        let mut url = format!("{}/{}{path}", self.path, resource.slug());
        if !self.query.is_empty() {
            url.push('?');
            url.push_str(&self.query);
        }
        url
    }
}

/// An action's input as the JSON object its modal submits.
#[track_caller]
fn input_map(action: &str, input: impl Serialize) -> Map<String, Value> {
    match serde_json::to_value(input) {
        Ok(Value::Object(input)) => input,
        Ok(_) => Map::new(),
        Err(error) => panic!("the input of `{action}` doesn't serialize: {error}"),
    }
}

/// Requests to a relation manager of a record, such as
/// `app.halogen().relation_manager::<UserResource, PostsRelationManager>(user.id)`, which each
/// return the framework's `TestRequest`. The page's requests carry the manager's table state in its
/// namespace, as `posts[search]`, which [`search`](Self::search), [`sort`](Self::sort) and
/// [`filter`](Self::filter) add.
///
/// `U` is the panel's user model, and `N` the related model, whose [`FormData`] the manager's form
/// takes.
pub struct TestRelationManager<'a, U, N> {
    app: &'a Application,
    relation: &'static str,
    /// The path of the owner record, such as `/admin/users/1`.
    record: String,
    query: String,
    types: PhantomData<fn() -> (U, N)>,
}

impl<U, N> Clone for TestRelationManager<'_, U, N> {
    fn clone(&self) -> Self {
        Self {
            app: self.app,
            relation: self.relation,
            record: self.record.clone(),
            query: self.query.clone(),
            types: PhantomData,
        }
    }
}

impl<U, N> TestRelationManager<'_, U, N> {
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

    /// Sorts the manager's table, as `sort("-title")`.
    pub fn sort(self, column: &str) -> Self {
        self.query([("sort", column)])
    }

    /// Sets the manager's filter `name`: `posts[filter][name]=value`.
    pub fn filter(self, name: &str, value: impl Display) -> Self {
        self.query([(format!("filter[{name}]"), value)])
    }

    /// The edit page's prop that holds the manager's table, such as `relationManager:posts`.
    pub fn prop(&self) -> String {
        prop_name(self.relation)
    }

    /// The edit page's URL with the manager's tab open, `?relation=posts`, which sends its table with
    /// the page, and with its table state.
    pub fn page_url(&self) -> String {
        self.page_url_with(&format!("{RELATION}={}", self.relation))
    }

    /// Visits the edit page with the manager's tab open, which sends its table with the page.
    #[track_caller]
    pub fn page(&self) -> TestRequest {
        self.app.get(self.page_url())
    }

    /// Reloads the manager's table alone, as its tab's `<WhenVisible>` does: an Inertia partial reload
    /// of the edit page, whose URL doesn't name the open tab, for the panel's asset `version`, which a
    /// page's `page().version` holds.
    #[track_caller]
    pub fn reload(&self, version: &str) -> TestRequest {
        self.app
            .get(self.page_url_with(""))
            .header("x-inertia", "true")
            .header("x-inertia-version", version)
            .header("x-inertia-partial-component", "Halogen/Resources/Edit")
            .header("x-inertia-partial-data", self.prop())
    }

    /// Creates a related record from the form's `input`, as the create modal does.
    #[track_caller]
    pub fn store(&self, input: FormData<N>) -> TestRequest {
        self.app.post(self.url("")).json(input.into_values())
    }

    /// Fetches the edit modal's record, whose route key is `key`.
    #[track_caller]
    pub fn edit(&self, key: impl Display) -> TestRequest {
        self.app.get(self.url(&format!("/{}", key_segment(&key.to_string()))))
    }

    /// Updates the related record whose route key is `key` from the form's `input`.
    #[track_caller]
    pub fn update(&self, key: impl Display, input: FormData<N>) -> TestRequest {
        self.app
            .patch(self.url(&format!("/{}", key_segment(&key.to_string()))))
            .json(input.into_values())
    }

    /// Runs the row action `A`, such as `DetachAction`, on the related record whose route key is `key`.
    #[track_caller]
    pub fn call_action<A: ManagerRecordAction>(&self, key: impl Display) -> TestRequest {
        let path = format!("/{}/actions/{}", key_segment(&key.to_string()), A::ACTION.name());
        self.app.post(self.url(&path)).json(json!({}))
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

    /// Fetches the options of the relationship select on `field` of the manager's form, whose title
    /// contains `search`.
    #[track_caller]
    pub fn options(&self, field: &str, search: &str) -> TestRequest {
        let search = form_urlencoded::Serializer::new(String::new())
            .append_pair("search", search)
            .finish();
        self.app.get(self.url(&format!("/fields/{field}/options?{search}")))
    }

    fn url(&self, path: &str) -> String {
        format!("{}/relations/{}{path}", self.record, self.relation)
    }

    fn page_url_with(&self, open: &str) -> String {
        let query: Vec<&str> = [open, &self.query]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect();
        match query.is_empty() {
            true => format!("{}/edit", self.record),
            false => format!("{}/edit?{}", self.record, query.join("&")),
        }
    }
}
