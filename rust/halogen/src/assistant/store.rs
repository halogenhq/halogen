use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use crate::resource::BoxFuture;

/// The tables of the users' conversations with the assistant, which the host's model implements with
/// `#[derive(halogen::ConversationStore)]` and `halogen:install --assistant` writes.
pub trait ConversationStore<U>: Send + Sync + 'static {
    /// Whether the database has the conversations' table, which `halogen:doctor` checks.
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

pub(crate) trait AnyConversations: Send + Sync {
    fn has_table(&self) -> BoxFuture<'static, bool>;
}

struct Store<S, U>(PhantomData<fn() -> (S, U)>);

impl<S: ConversationStore<U> + laravel::model::Model, U: 'static> AnyConversations for Store<S, U> {
    fn has_table(&self) -> BoxFuture<'static, bool> {
        Box::pin(S::has_table())
    }
}

/// The panel's conversations, kept in the host's tables.
pub(crate) type Conversations = Arc<dyn AnyConversations>;

pub(crate) fn of<S: ConversationStore<U> + laravel::model::Model, U: 'static>() -> Conversations {
    Arc::new(Store::<S, U>(PhantomData))
}
