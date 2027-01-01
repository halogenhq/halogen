use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::time::Timestamp;
use serde_json::Value;

use crate::resource::BoxFuture;
use crate::schema::Screen;

/// The table of the screens that the assistant composed and the users saved, which the host's model
/// implements with `#[derive(halogen::ScreenStore)]` and `halogen:install --assistant` writes: typed
/// queries of the screens of one place, filtered by the user's key or by the screen's sharing. A
/// place is the panel's path, after its domain when it has one, and in a panel with tenants the
/// tenant's key too, as `/admin/1`.
///
/// A screen is its owner's, or shared with those who may open the assistant there. Each query that
/// changes one screen, by its `id`, fails with a `404` when the user owns no screen of the place with
/// that `id`, as when it is another user's, shared or not.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't keep the saved screens of a `{U}`",
    label = "derive `halogen::ScreenStore` for this `#[model]`",
    note = "add `#[derive(halogen::ScreenStore)]` and `#[screen(user = {U})]` to `{Self}`, or run `halogen:install \
            --assistant`, which writes the model and its migration"
)]
pub trait ScreenStore<U>: Send + Sync + 'static {
    /// The screens of the place that the user may open, their own first and then those that others
    /// share, each in title order.
    fn screens(user: &U, place: &str) -> impl Future<Output = laravel::Result<Vec<StoredScreen<U>>>> + Send;

    /// The pinned screens of the place that the user may open, which the sidebar lists: their own first and then
    /// those that others pinned and share, each in title order. It reads no owner, since the sidebar names none.
    fn pinned(user: &U, place: &str) -> impl Future<Output = laravel::Result<Vec<PinnedScreen>>> + Send;

    /// The screen of the place with `id`, if it is the user's or shared.
    fn screen(user: &U, place: &str, id: &str)
    -> impl Future<Output = laravel::Result<Option<StoredScreen<U>>>> + Send;

    /// Keeps `screen` as one of the user's screens of the place, and returns its `id`.
    fn create(user: &U, place: &str, screen: NewScreen) -> impl Future<Output = laravel::Result<String>> + Send;

    /// Changes what `changes` sets of one of the user's screens of the place.
    fn update(
        user: &U,
        place: &str,
        id: &str,
        changes: ScreenChanges,
    ) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Deletes one of the user's screens of the place.
    fn delete(user: &U, place: &str, id: &str) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Erases the user whose key is `user`, as JSON, from the table: it deletes their screens. It returns how many rows it deleted, or
    /// `None`, as its default does, when the store can't, which `halogen:forget-user` tells.
    fn forget_user(user: &Value) -> impl Future<Output = laravel::Result<Option<u64>>> + Send {
        let _ = user;
        async { Ok(None) }
    }

    /// Whether the database has the screens' table, which `halogen:doctor` checks.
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

/// A screen that a [`ScreenStore`] keeps, as one user reads it.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct StoredScreen<U> {
    /// Its ID, a ULID.
    pub id: String,
    /// Its title.
    pub title: String,
    /// What it shows: queries alone, which each viewer's reads resolve.
    pub screen: Screen,
    /// Whether the team sees it.
    pub shared: bool,
    /// Whether the sidebar lists it, for its owner, and once shared, for the team.
    pub pinned: bool,
    /// When it last changed.
    pub updated_at: Timestamp,
    /// Whether the user saved it, and so may change it.
    pub is_own: bool,
    /// Who saved it, when it is another user's whose account is there.
    pub owner: Option<U>,
}

impl<U> StoredScreen<U> {
    /// The screen `id`, another user's whose account is gone, neither shared nor pinned.
    pub fn new(id: impl Into<String>, title: impl Into<String>, screen: Screen, updated_at: Timestamp) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            screen,
            shared: false,
            pinned: false,
            updated_at,
            is_own: false,
            owner: None,
        }
    }
}

/// A screen that the sidebar lists under Screens.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct PinnedScreen {
    /// Its ID, a ULID.
    pub id: String,
    /// Its title.
    pub title: String,
}

impl PinnedScreen {
    /// The pinned screen `id`.
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
        }
    }
}

/// A screen that a user saves.
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct NewScreen {
    /// Its title.
    pub title: String,
    /// What it shows.
    pub screen: Screen,
    /// Whether the team sees it.
    pub shared: bool,
    /// Whether the sidebar lists it.
    pub pinned: bool,
}

impl NewScreen {
    /// A screen titled `title`, neither shared nor pinned.
    pub fn new(title: impl Into<String>, screen: Screen) -> Self {
        Self {
            title: title.into(),
            screen,
            shared: false,
            pinned: false,
        }
    }
}

/// What a change sets of a saved screen. The rest stays.
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct ScreenChanges {
    /// Its title.
    pub title: Option<String>,
    /// What it shows.
    pub screen: Option<Screen>,
    /// Whether the team sees it.
    pub shared: Option<bool>,
    /// Whether the sidebar lists it.
    pub pinned: Option<bool>,
}

pub(crate) trait AnyScreens<U>: Send + Sync {
    fn has_table(&self) -> BoxFuture<'static, bool>;

    fn forget_user<'a>(&self, user: &'a Value) -> BoxFuture<'a, Option<u64>>;

    fn screens<'a>(&'a self, user: &'a U, place: &'a str) -> BoxFuture<'a, Vec<StoredScreen<U>>>;

    fn pinned<'a>(&'a self, user: &'a U, place: &'a str) -> BoxFuture<'a, Vec<PinnedScreen>>;

    fn screen<'a>(&'a self, user: &'a U, place: &'a str, id: &'a str) -> BoxFuture<'a, Option<StoredScreen<U>>>;

    fn create<'a>(&'a self, user: &'a U, place: &'a str, screen: NewScreen) -> BoxFuture<'a, String>;

    fn update<'a>(&'a self, user: &'a U, place: &'a str, id: &'a str, changes: ScreenChanges) -> BoxFuture<'a, ()>;

    fn delete<'a>(&'a self, user: &'a U, place: &'a str, id: &'a str) -> BoxFuture<'a, ()>;
}

struct Store<S, U>(PhantomData<fn() -> (S, U)>);

impl<S: ScreenStore<U> + laravel::model::Model, U: Send + Sync + 'static> AnyScreens<U> for Store<S, U> {
    fn forget_user<'a>(&self, user: &'a Value) -> BoxFuture<'a, Option<u64>> {
        Box::pin(S::forget_user(user))
    }

    fn has_table(&self) -> BoxFuture<'static, bool> {
        Box::pin(S::has_table())
    }

    fn screens<'a>(&'a self, user: &'a U, place: &'a str) -> BoxFuture<'a, Vec<StoredScreen<U>>> {
        Box::pin(S::screens(user, place))
    }

    fn pinned<'a>(&'a self, user: &'a U, place: &'a str) -> BoxFuture<'a, Vec<PinnedScreen>> {
        Box::pin(S::pinned(user, place))
    }

    fn screen<'a>(&'a self, user: &'a U, place: &'a str, id: &'a str) -> BoxFuture<'a, Option<StoredScreen<U>>> {
        Box::pin(S::screen(user, place, id))
    }

    fn create<'a>(&'a self, user: &'a U, place: &'a str, screen: NewScreen) -> BoxFuture<'a, String> {
        Box::pin(S::create(user, place, screen))
    }

    fn update<'a>(&'a self, user: &'a U, place: &'a str, id: &'a str, changes: ScreenChanges) -> BoxFuture<'a, ()> {
        Box::pin(S::update(user, place, id, changes))
    }

    fn delete<'a>(&'a self, user: &'a U, place: &'a str, id: &'a str) -> BoxFuture<'a, ()> {
        Box::pin(S::delete(user, place, id))
    }
}

/// The panel's saved screens, kept in the host's tables.
pub(crate) type Screens<U> = Arc<dyn AnyScreens<U>>;

pub(crate) fn of<S: ScreenStore<U> + laravel::model::Model, U: Send + Sync + 'static>() -> Screens<U> {
    Arc::new(Store::<S, U>(PhantomData))
}
