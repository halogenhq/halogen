use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use serde_json::Value;

use crate::resource::BoxFuture;
use crate::schema::props::{SavedView, TableState};

/// The table of the users' saved views, which the host's model implements with
/// `#[derive(halogen::SavedViewStore)]`: typed queries of one list, the resource `resource` of the
/// panel at `panel`, each filtered by the user's key or by the view's sharing. In a panel with
/// tenants, `panel` is the panel's path and the tenant's key, as `/admin/1`, so each tenant's lists
/// keep views of their own.
///
/// A view is the user's own, or shared with the team. Each query that changes one view, by its
/// `id`, fails with a `404` when the user owns no view of the list with that `id`, as when it is
/// another user's, shared or not.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't keep the saved views of a `{U}`",
    label = "derive `halogen::SavedViewStore` for this `#[model]`",
    note = "add `#[derive(halogen::SavedViewStore)]` and `#[saved_view(user = {U})]` to `{Self}`, or run \
            `halogen:install --saved-views`, which writes the model and its migration"
)]
pub trait SavedViewStore<U>: Send + Sync + 'static {
    /// The views of the list that the user may apply, their own first and then those that others
    /// share, each in name order. Their states are as stored, before the table's whitelist.
    fn views(user: &U, panel: &str, resource: &str) -> impl Future<Output = laravel::Result<Vec<SavedView>>> + Send;

    /// The views of every list of the panel that the user may apply, each with the path of its list, in
    /// the order of [`views`](Self::views).
    fn all_views(user: &U, panel: &str) -> impl Future<Output = laravel::Result<Vec<(String, SavedView)>>> + Send;

    /// The view of the list that the user marked as their default, if any.
    fn default_view(
        user: &U,
        panel: &str,
        resource: &str,
    ) -> impl Future<Output = laravel::Result<Option<SavedView>>> + Send;

    /// Stores `view` as one of the user's views of the list, and returns its `id`. A view marked as
    /// the default takes the place of the user's other default of the list.
    fn create(
        user: &U,
        panel: &str,
        resource: &str,
        view: NewSavedView,
    ) -> impl Future<Output = laravel::Result<String>> + Send;

    /// Changes what `changes` sets of one of the user's views of the list. A view marked as the
    /// default takes the place of the user's other default of the list.
    fn update(
        user: &U,
        panel: &str,
        resource: &str,
        id: &str,
        changes: SavedViewChanges,
    ) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Deletes one of the user's views of the list.
    fn delete(user: &U, panel: &str, resource: &str, id: &str) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Erases the user whose key is `user`, as JSON, from the table: it deletes their views. It returns how many rows
    /// it deleted, or `None`, as its default does, when the store can't, which `halogen:forget-user` tells.
    fn forget_user(user: &Value) -> impl Future<Output = laravel::Result<Option<u64>>> + Send {
        let _ = user;
        async { Ok(None) }
    }

    /// Whether the database has the table, which `halogen:doctor` checks.
    fn has_table() -> impl Future<Output = laravel::Result<bool>> + Send
    where
        Self: laravel::model::Model + Sized,
    {
        async {
            let table = <Self as laravel::model::Model>::META.table;
            crate::model_database::connection::<Self>()?
                .schema()
                .has_table(table)
                .await
        }
    }
}

/// A view that a user saves.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct NewSavedView {
    /// The view's name.
    pub name: String,
    /// The list's state, through the table's whitelist.
    pub state: TableState,
    /// Whether the team sees the view.
    pub shared: bool,
    /// Whether a visit to the list without a query applies the view.
    pub is_default: bool,
}

impl NewSavedView {
    /// A view named `name` that is the user's own, and not their default.
    pub fn new(name: impl Into<String>, state: TableState) -> Self {
        Self {
            name: name.into(),
            state,
            shared: false,
            is_default: false,
        }
    }
}

/// What a user changes of one of their views: each `Some` field, and nothing else.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct SavedViewChanges {
    /// The view's new name.
    pub name: Option<String>,
    /// The list's state that the view keeps from now on, through the table's whitelist.
    pub state: Option<TableState>,
    /// Whether the team sees the view.
    pub shared: Option<bool>,
    /// Whether a visit to the list without a query applies the view.
    pub is_default: Option<bool>,
}

pub(crate) trait UserSavedViews<U>: Send + Sync {
    fn views<'a>(&self, user: &'a U, panel: &'a str, resource: &'a str) -> BoxFuture<'a, Vec<SavedView>>;

    fn all_views<'a>(&self, user: &'a U, panel: &'a str) -> BoxFuture<'a, Vec<(String, SavedView)>>;

    fn default_view<'a>(&self, user: &'a U, panel: &'a str, resource: &'a str) -> BoxFuture<'a, Option<SavedView>>;

    fn create<'a>(&self, user: &'a U, panel: &'a str, resource: &'a str, view: NewSavedView) -> BoxFuture<'a, String>;

    fn update<'a>(
        &self,
        user: &'a U,
        panel: &'a str,
        resource: &'a str,
        id: &'a str,
        changes: SavedViewChanges,
    ) -> BoxFuture<'a, ()>;

    fn delete<'a>(&self, user: &'a U, panel: &'a str, resource: &'a str, id: &'a str) -> BoxFuture<'a, ()>;

    fn forget_user<'a>(&self, user: &'a Value) -> BoxFuture<'a, Option<u64>>;

    fn has_table(&self) -> BoxFuture<'static, bool>;
}

struct Store<S, U>(PhantomData<fn() -> (S, U)>);

impl<S: SavedViewStore<U> + laravel::model::Model, U: Sync + 'static> UserSavedViews<U> for Store<S, U> {
    fn views<'a>(&self, user: &'a U, panel: &'a str, resource: &'a str) -> BoxFuture<'a, Vec<SavedView>> {
        Box::pin(S::views(user, panel, resource))
    }

    fn all_views<'a>(&self, user: &'a U, panel: &'a str) -> BoxFuture<'a, Vec<(String, SavedView)>> {
        Box::pin(S::all_views(user, panel))
    }

    fn default_view<'a>(&self, user: &'a U, panel: &'a str, resource: &'a str) -> BoxFuture<'a, Option<SavedView>> {
        Box::pin(S::default_view(user, panel, resource))
    }

    fn create<'a>(&self, user: &'a U, panel: &'a str, resource: &'a str, view: NewSavedView) -> BoxFuture<'a, String> {
        Box::pin(S::create(user, panel, resource, view))
    }

    fn update<'a>(
        &self,
        user: &'a U,
        panel: &'a str,
        resource: &'a str,
        id: &'a str,
        changes: SavedViewChanges,
    ) -> BoxFuture<'a, ()> {
        Box::pin(S::update(user, panel, resource, id, changes))
    }

    fn delete<'a>(&self, user: &'a U, panel: &'a str, resource: &'a str, id: &'a str) -> BoxFuture<'a, ()> {
        Box::pin(S::delete(user, panel, resource, id))
    }

    fn forget_user<'a>(&self, user: &'a Value) -> BoxFuture<'a, Option<u64>> {
        Box::pin(S::forget_user(user))
    }

    fn has_table(&self) -> BoxFuture<'static, bool> {
        Box::pin(S::has_table())
    }
}

pub(crate) fn of<S: SavedViewStore<U> + laravel::model::Model, U: Sync + 'static>() -> Arc<dyn UserSavedViews<U>> {
    Arc::new(Store::<S, U>(PhantomData))
}
