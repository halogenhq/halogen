use std::fmt::Display;
use std::marker::PhantomData;

use laravel::Application;
use laravel::testing::{MakesHttpRequests, TestRequest};
use serde::Serialize;
use serde_json::json;

use crate::Resource;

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

    /// Adds a query string to the requests, such as `[("search", "rust"), ("filter[published]", "1")]`
    /// for the list page, or for the bulk delete of every record that the list matches.
    pub fn query<K: AsRef<str>, V: Display>(mut self, pairs: impl IntoIterator<Item = (K, V)>) -> Self {
        let mut query = form_urlencoded::Serializer::new(std::mem::take(&mut self.query));
        for (key, value) in pairs {
            query.append_pair(key.as_ref(), &value.to_string());
        }
        self.query = query.finish();
        self
    }

    /// The URL of the resource's list page, such as `/admin/posts`, with the query string.
    pub fn index_url<R: Resource<U> + Default>(&self) -> String {
        self.url::<R>("")
    }

    /// The URL of the resource's create page, such as `/admin/posts/create`.
    pub fn create_url<R: Resource<U> + Default>(&self) -> String {
        self.url::<R>("/create")
    }

    /// The URL of the edit page of the record whose route key is `key`, such as `/admin/posts/1/edit`.
    pub fn edit_url<R: Resource<U> + Default>(&self, key: impl Display) -> String {
        self.url::<R>(&format!("/{key}/edit"))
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

    /// Visits the edit page of the record whose route key is `key`.
    #[track_caller]
    pub fn edit<R: Resource<U> + Default>(&self, key: impl Display) -> TestRequest {
        self.app.get(self.edit_url::<R>(key))
    }

    /// Updates the record whose route key is `key` from the form's `input`, as JSON.
    #[track_caller]
    pub fn update<R: Resource<U> + Default>(&self, key: impl Display, input: impl Serialize) -> TestRequest {
        self.app.patch(self.url::<R>(&format!("/{key}"))).json(input)
    }

    /// Deletes the record whose route key is `key`.
    #[track_caller]
    pub fn destroy<R: Resource<U> + Default>(&self, key: impl Display) -> TestRequest {
        self.app.delete(self.url::<R>(&format!("/{key}")))
    }

    /// Deletes the records whose route keys are `keys`, as the table's bulk delete does.
    #[track_caller]
    pub fn destroy_many<R: Resource<U> + Default>(&self, keys: impl IntoIterator<Item = impl Display>) -> TestRequest {
        let keys: Vec<String> = keys.into_iter().map(|key| key.to_string()).collect();
        self.bulk_deletion::<R>(json!({ "keys": keys }))
    }

    /// Deletes every record that the list matches with the [query](Self::query)'s search and
    /// filters, as the table's "select all" does.
    #[track_caller]
    pub fn destroy_all<R: Resource<U> + Default>(&self) -> TestRequest {
        self.bulk_deletion::<R>(json!({ "all": true }))
    }

    /// Fetches the options of the relationship select on `field`, filtered by the
    /// [query](Self::query)'s `search`.
    #[track_caller]
    pub fn options<R: Resource<U> + Default>(&self, field: &str) -> TestRequest {
        self.app.get(self.url::<R>(&format!("/fields/{field}/options")))
    }

    #[track_caller]
    fn bulk_deletion<R: Resource<U> + Default>(&self, input: serde_json::Value) -> TestRequest {
        self.app.post(self.url::<R>("/bulk-deletions")).json(input)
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
