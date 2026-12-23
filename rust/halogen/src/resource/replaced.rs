use std::any::TypeId;
use std::fmt;
use std::future::Future;
use std::sync::Arc;

use serde_json::{Map, Value};

use super::{BoxFuture, ErasedRecord};
use crate::form::FormData;

/// A create that one action makes in place of the model's insert, as `CreateAction::create_with(..)` gives
/// it: an `async fn` or an async closure that takes the form's valid values and the user and
/// returns the saved record, whose future is `Send`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't create a `{M}` for a `{U}`",
    label = "expected an async closure or function that takes `FormData<{M}>` and `&{U}`",
    note = "write it as `async fn create_tag(data: FormData<{M}>, user: &{U}) -> laravel::Result<{M}>`; its future \
            must be `Send`"
)]
pub trait CreateWrite<'a, M: 'a, U: 'a>: Fn(FormData<M>, &'a U) -> Self::Future {
    /// The write's future.
    type Future: Future<Output = laravel::Result<M>> + Send + 'a;
}

impl<'a, M: 'a, U: 'a, F, Fut> CreateWrite<'a, M, U> for F
where
    F: Fn(FormData<M>, &'a U) -> Fut,
    Fut: Future<Output = laravel::Result<M>> + Send + 'a,
{
    type Future = Fut;
}

/// An update that one action makes in place of the model's, as `EditAction::save_with(..)` gives it: an
/// `async fn` or an async closure that takes the record as it is stored, the form's valid values and
/// the user, and returns the saved record.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't save a `{M}` for a `{U}`",
    label = "expected an async closure or function that takes `{M}`, `FormData<{M}>` and `&{U}`",
    note = "write it as `async fn save_tag(tag: {M}, data: FormData<{M}>, user: &{U}) -> laravel::Result<{M}>`; its \
            future must be `Send`"
)]
pub trait SaveWrite<'a, M: 'a, U: 'a>: Fn(M, FormData<M>, &'a U) -> Self::Future {
    /// The write's future.
    type Future: Future<Output = laravel::Result<M>> + Send + 'a;
}

impl<'a, M: 'a, U: 'a, F, Fut> SaveWrite<'a, M, U> for F
where
    F: Fn(M, FormData<M>, &'a U) -> Fut,
    Fut: Future<Output = laravel::Result<M>> + Send + 'a,
{
    type Future = Fut;
}

/// A delete that one action makes in place of the model's, as `DeleteAction::delete_with(..)` gives it:
/// an `async fn` or an async closure that takes the record and the user.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't delete a `{M}` for a `{U}`",
    label = "expected an async closure or function that takes `{M}` and `&{U}`",
    note = "write it as `async fn retire(tag: {M}, user: &{U}) -> laravel::Result<()>`; its future must be `Send`"
)]
pub trait DeleteWrite<'a, M: 'a, U: 'a>: Fn(M, &'a U) -> Self::Future {
    /// The write's future.
    type Future: Future<Output = laravel::Result<()>> + Send + 'a;
}

impl<'a, M: 'a, U: 'a, F, Fut> DeleteWrite<'a, M, U> for F
where
    F: Fn(M, &'a U) -> Fut,
    Fut: Future<Output = laravel::Result<()>> + Send + 'a,
{
    type Future = Fut;
}

type CreateFn<U> =
    dyn for<'a> Fn(&str, Map<String, Value>, &'a U) -> BoxFuture<'a, ErasedRecord<'static>> + Send + Sync;
type SaveFn<U> = dyn for<'a> Fn(ErasedRecord<'static>, Map<String, Value>, &'a U) -> BoxFuture<'a, ErasedRecord<'static>>
    + Send
    + Sync;
type DeleteFn<U> = dyn for<'a> Fn(ErasedRecord<'static>, &'a U) -> BoxFuture<'a, ()> + Send + Sync;

/// The create by a `U` that replaces the model's insert for one action (S-AC-27). The write path still
/// authorizes, validates, runs `mutate_before_create`, opens the transaction, then calls it in place of
/// the insert, and runs the after hooks, the write events and the log as for the insert.
pub struct ReplacedCreate<U>(Arc<CreateFn<U>>);

/// The update by a `U` that replaces the model's for one action, inside the write path, as
/// [`ReplacedCreate`] replaces an insert.
pub struct ReplacedSave<U>(Arc<SaveFn<U>>);

/// The delete by a `U` that replaces the model's for one action, between the `before_delete` and
/// `after_delete` hooks and before `RecordDeleted`, as [`ReplacedCreate`] replaces an insert.
pub struct ReplacedDelete<U> {
    write: Arc<DeleteFn<U>>,
    // The write's type, which names it whole when the write holds no value: a function or a closure that captures
    // nothing.
    function: Option<TypeId>,
}

impl<U: Sync + 'static> ReplacedCreate<U> {
    /// The create that `write` makes.
    pub fn new<M, F>(write: F) -> Self
    where
        M: Send + Sync + 'static,
        F: for<'a> CreateWrite<'a, M, U> + Send + Sync + 'static,
    {
        Self(Arc::new(move |resource, values, user| {
            let resource = resource.to_owned();
            let created = write(FormData::from_values(values), user);
            Box::pin(async move { Ok(ErasedRecord::owned(resource, created.await?)) })
        }))
    }

    /// Creates the record of the resource whose slug is `resource` from the form's `values` for
    /// `user`.
    pub fn call<'a>(
        &self,
        resource: &str,
        values: Map<String, Value>,
        user: &'a U,
    ) -> BoxFuture<'a, ErasedRecord<'static>> {
        (self.0)(resource, values, user)
    }
}

impl<U: Sync + 'static> ReplacedSave<U> {
    /// The update that `write` makes.
    pub fn new<M, F>(write: F) -> Self
    where
        M: Send + Sync + 'static,
        F: for<'a> SaveWrite<'a, M, U> + Send + Sync + 'static,
    {
        Self(Arc::new(move |record, values, user| {
            let resource = record.resource().to_owned();
            let saved = record
                .downcast()
                .map(|record| write(record, FormData::from_values(values), user));
            Box::pin(async move { Ok(ErasedRecord::owned(resource, saved?.await?)) })
        }))
    }

    /// Saves `record` with the form's `values` for `user`.
    pub fn call<'a>(
        &self,
        record: ErasedRecord<'static>,
        values: Map<String, Value>,
        user: &'a U,
    ) -> BoxFuture<'a, ErasedRecord<'static>> {
        (self.0)(record, values, user)
    }
}

impl<U: Sync + 'static> ReplacedDelete<U> {
    /// The delete that `write` makes.
    pub fn new<M, F>(write: F) -> Self
    where
        M: Send + Sync + 'static,
        F: for<'a> DeleteWrite<'a, M, U> + Send + Sync + 'static,
    {
        Self {
            write: Arc::new(move |record, user| {
                let deleted = record.downcast().map(|record| write(record, user));
                Box::pin(async move { deleted?.await })
            }),
            function: (size_of::<F>() == 0).then(TypeId::of::<F>),
        }
    }

    /// Deletes `record` for `user`.
    pub fn call<'a>(&self, record: ErasedRecord<'static>, user: &'a U) -> BoxFuture<'a, ()> {
        (self.write)(record, user)
    }

    /// Whether `other` surely deletes as this one does: two function pointers, or two closures over values, never do.
    pub(crate) fn is_same_as(&self, other: &Self) -> bool {
        self.function.is_some() && self.function == other.function
    }
}

macro_rules! clone_replaced {
    ($($using:ident),*) => {
        $(
            impl<U> Clone for $using<U> {
                fn clone(&self) -> Self {
                    Self(Arc::clone(&self.0))
                }
            }

            impl<U> fmt::Debug for $using<U> {
                fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                    formatter.write_str(stringify!($using))
                }
            }
        )*
    };
}

clone_replaced!(ReplacedCreate, ReplacedSave);

impl<U> Clone for ReplacedDelete<U> {
    fn clone(&self) -> Self {
        Self {
            write: Arc::clone(&self.write),
            function: self.function,
        }
    }
}

impl<U> fmt::Debug for ReplacedDelete<U> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ReplacedDelete")
    }
}
