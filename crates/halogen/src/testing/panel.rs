use std::fmt::Display;
use std::marker::PhantomData;

use laravel::Application;
use laravel::testing::{MakesHttpRequests, TestRequest};
use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::action::{Action, ActionName, BulkAction};
use crate::resource::key_segment;
use crate::{ModelResource, Resource};

/// Requests to a panel's resources, named after the resource's actions, such as
/// `app.halogen().edit::<PostResource>(post.id)`. Each returns the framework's `TestRequest`, to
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

    /// Creates a record from the form's `input`, as JSON.
    #[track_caller]
    pub fn store<R: Resource<U> + Default>(&self, input: impl Serialize) -> TestRequest {
        self.app.post(self.url::<R>("")).json(input)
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
    pub fn update<R: Resource<U> + Default>(&self, key: impl Display, input: impl Serialize) -> TestRequest {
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
