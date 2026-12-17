use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use crate::resource::BoxFuture;

/// The tables of the users' screens that the assistant composed and they saved, which the host's model implements with
/// `#[derive(halogen::ScreenStore)]` and `halogen:install --assistant` writes.
pub trait ScreenStore<U>: Send + Sync + 'static {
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

pub(crate) trait AnyScreens: Send + Sync {
    fn has_table(&self) -> BoxFuture<'static, bool>;
}

struct Store<S, U>(PhantomData<fn() -> (S, U)>);

impl<S: ScreenStore<U> + laravel::model::Model, U: 'static> AnyScreens for Store<S, U> {
    fn has_table(&self) -> BoxFuture<'static, bool> {
        Box::pin(S::has_table())
    }
}

/// The panel's saved screens, kept in the host's tables.
pub(crate) type Screens = Arc<dyn AnyScreens>;

pub(crate) fn of<S: ScreenStore<U> + laravel::model::Model, U: 'static>() -> Screens {
    Arc::new(Store::<S, U>(PhantomData))
}
