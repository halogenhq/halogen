use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use serde_json::Value;

use crate::PanelUser;
use crate::panel::AnyPanel;
use crate::resource::BoxFuture;

/// The table of what users muted in the discussions, which the host's model implements with
/// `#[derive(halogen::DiscussionMuteStore)]`: a row for each thread that a user muted, by the ID of its first
/// message, and a row without a thread for a user who turned the discussions' emails off. `panel` is the
/// panel's path, as the discussions' own table has it.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't keep the discussions' mutes of a `{U}`",
    label = "derive `halogen::DiscussionMuteStore` for this `#[model]`",
    note = "add `#[derive(halogen::DiscussionMuteStore)]` and `#[discussion_mute(user = {U})]` to `{Self}`, or run \
            `halogen:install --discussions`, which writes the model and its migration"
)]
pub trait DiscussionMuteStore<U>: Send + Sync + 'static {
    /// Mutes `thread` for the user, or without one the discussions' emails. Muting again changes nothing.
    fn mute(user: &U, panel: &str, thread: Option<&str>) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Takes the mute of `thread` back, or without one that of the emails.
    fn unmute(user: &U, panel: &str, thread: Option<&str>) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Whether the user muted `thread`, or without one the emails.
    fn is_muted(user: &U, panel: &str, thread: Option<&str>) -> impl Future<Output = laravel::Result<bool>> + Send;

    /// Those of `threads` that the user muted.
    fn muted(user: &U, panel: &str, threads: &[String]) -> impl Future<Output = laravel::Result<Vec<String>>> + Send;

    /// Erases the user whose key is `user`, as JSON, from the table: it deletes their mutes. It returns how many rows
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

pub(crate) trait UserDiscussionMutes<U>: Send + Sync {
    fn mute<'a>(&self, user: &'a U, panel: &'a str, thread: Option<&'a str>) -> BoxFuture<'a, ()>;

    fn unmute<'a>(&self, user: &'a U, panel: &'a str, thread: Option<&'a str>) -> BoxFuture<'a, ()>;

    fn is_muted<'a>(&self, user: &'a U, panel: &'a str, thread: Option<&'a str>) -> BoxFuture<'a, bool>;

    fn muted<'a>(&self, user: &'a U, panel: &'a str, threads: &'a [String]) -> BoxFuture<'a, Vec<String>>;

    fn forget_user<'a>(&self, user: &'a Value) -> BoxFuture<'a, Option<u64>>;

    fn has_table(&self) -> BoxFuture<'static, bool>;
}

struct Store<S, U>(PhantomData<fn() -> (S, U)>);

impl<S: DiscussionMuteStore<U> + laravel::model::Model, U: Sync + 'static> UserDiscussionMutes<U> for Store<S, U> {
    fn mute<'a>(&self, user: &'a U, panel: &'a str, thread: Option<&'a str>) -> BoxFuture<'a, ()> {
        Box::pin(S::mute(user, panel, thread))
    }

    fn unmute<'a>(&self, user: &'a U, panel: &'a str, thread: Option<&'a str>) -> BoxFuture<'a, ()> {
        Box::pin(S::unmute(user, panel, thread))
    }

    fn is_muted<'a>(&self, user: &'a U, panel: &'a str, thread: Option<&'a str>) -> BoxFuture<'a, bool> {
        Box::pin(S::is_muted(user, panel, thread))
    }

    fn muted<'a>(&self, user: &'a U, panel: &'a str, threads: &'a [String]) -> BoxFuture<'a, Vec<String>> {
        Box::pin(S::muted(user, panel, threads))
    }

    fn forget_user<'a>(&self, user: &'a Value) -> BoxFuture<'a, Option<u64>> {
        Box::pin(S::forget_user(user))
    }

    fn has_table(&self) -> BoxFuture<'static, bool> {
        Box::pin(S::has_table())
    }
}

pub(crate) fn of<S: DiscussionMuteStore<U> + laravel::model::Model, U: Sync + 'static>()
-> Arc<dyn UserDiscussionMutes<U>> {
    Arc::new(Store::<S, U>(PhantomData))
}

pub(crate) fn store<U>(panel: &AnyPanel<U>) -> Option<&dyn UserDiscussionMutes<U>> {
    panel.features.discussions.as_ref()?.mutes.as_deref()
}

/// Whether the thread is muted for the user, or without one the emails: never where the panel keeps no mutes.
pub(crate) async fn is_muted<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    thread: Option<&str>,
) -> laravel::Result<bool> {
    match store(panel) {
        Some(mutes) => mutes.is_muted(user, panel.rows_place().key(), thread).await,
        None => Ok(false),
    }
}
