use std::any::{Any, TypeId, type_name};
use std::fmt;
use std::future::Future;
use std::sync::Arc;

use serde_json::{Map, Value};

use super::{BoxFuture, ErasedRecord};
use crate::form::FormData;

/// A create that one action makes in place of the model's insert, as `CreateAction::create_with(..)` gives
/// it: an `async fn` or an async closure that takes the form's valid values, its extra input and the user,
/// and returns the saved record, whose future is `Send`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't create a `{M}` for a `{U}`",
    label = "expected an async closure or function that takes `FormData<{M}>`, `&{I}` and `&{U}`",
    note = "write it as `async fn create_tag(data: FormData<{M}>, input: &{I}, user: &{U}) -> laravel::Result<{M}>`; \
            its future must be `Send`"
)]
pub trait CreateWrite<'a, M: 'a, I: 'a, U: 'a>: Fn(FormData<M>, &'a I, &'a U) -> Self::Future {
    /// The write's future.
    type Future: Future<Output = laravel::Result<M>> + Send + 'a;
}

impl<'a, M: 'a, I: 'a, U: 'a, F, Fut> CreateWrite<'a, M, I, U> for F
where
    F: Fn(FormData<M>, &'a I, &'a U) -> Fut,
    Fut: Future<Output = laravel::Result<M>> + Send + 'a,
{
    type Future = Fut;
}

/// An update that one action makes in place of the model's, as `EditAction::save_with(..)` gives it: an
/// `async fn` or an async closure that takes the record as it is stored, the form's valid values, its extra
/// input and the user, and returns the saved record.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't save a `{M}` for a `{U}`",
    label = "expected an async closure or function that takes `{M}`, `FormData<{M}>`, `&{I}` and `&{U}`",
    note = "write it as `async fn save_tag(tag: {M}, data: FormData<{M}>, input: &{I}, user: &{U}) -> \
            laravel::Result<{M}>`; its future must be `Send`"
)]
pub trait SaveWrite<'a, M: 'a, I: 'a, U: 'a>: Fn(M, FormData<M>, &'a I, &'a U) -> Self::Future {
    /// The write's future.
    type Future: Future<Output = laravel::Result<M>> + Send + 'a;
}

impl<'a, M: 'a, I: 'a, U: 'a, F, Fut> SaveWrite<'a, M, I, U> for F
where
    F: Fn(M, FormData<M>, &'a I, &'a U) -> Fut,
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

// The form's extra input, whose type the boot compares with the write's.
type AnyInput = dyn Any + Send + Sync;
type CreateFn<U> =
    dyn for<'a> Fn(&str, Map<String, Value>, &'a AnyInput, &'a U) -> BoxFuture<'a, ErasedRecord<'static>> + Send + Sync;
type SaveFn<U> = dyn for<'a> Fn(ErasedRecord<'static>, Map<String, Value>, &'a AnyInput, &'a U) -> BoxFuture<'a, ErasedRecord<'static>>
    + Send
    + Sync;
type DeleteFn<U> = dyn for<'a> Fn(ErasedRecord<'static>, &'a U) -> BoxFuture<'a, ()> + Send + Sync;

/// The create by a `U` that replaces the model's insert for one action (S-AC-27). The write path still
/// authorizes, validates, runs `mutate_before_create`, opens the transaction, then calls it in place of
/// the insert, and runs the after hooks, the write events and the log as for the insert.
pub struct ReplacedCreate<U> {
    write: Arc<CreateFn<U>>,
    input: WriteInput,
}

/// The update by a `U` that replaces the model's for one action, inside the write path, as
/// [`ReplacedCreate`] replaces an insert.
pub struct ReplacedSave<U> {
    write: Arc<SaveFn<U>>,
    input: WriteInput,
}

/// The delete by a `U` that replaces the model's for one action, between the `before_delete` and
/// `after_delete` hooks and before `RecordDeleted`, as [`ReplacedCreate`] replaces an insert.
pub struct ReplacedDelete<U> {
    write: Arc<DeleteFn<U>>,
    // The write's type, which names it whole when the write holds no value: a function or a closure that captures
    // nothing.
    function: Option<TypeId>,
}

/// The type of the extra input that a replaced write takes.
#[derive(Debug, Clone, Copy)]
struct WriteInput {
    id: TypeId,
    name: &'static str,
}

impl WriteInput {
    fn of<I: 'static>() -> Self {
        Self {
            id: TypeId::of::<I>(),
            name: type_name::<I>(),
        }
    }

    fn read<I: 'static>(input: &AnyInput) -> laravel::Result<&I> {
        input.downcast_ref().ok_or_else(|| {
            laravel::Error::msg(format!(
                "the replaced write takes a `{}`, which isn't the form's extra input",
                type_name::<I>()
            ))
        })
    }

    fn mismatch<I: 'static>(self) -> Option<&'static str> {
        (self.id != TypeId::of::<I>()).then_some(self.name)
    }
}

impl<U: Sync + 'static> ReplacedCreate<U> {
    /// The create that `write` makes.
    pub fn new<M, I, F>(write: F) -> Self
    where
        M: Send + Sync + 'static,
        I: Send + Sync + 'static,
        F: for<'a> CreateWrite<'a, M, I, U> + Send + Sync + 'static,
    {
        Self {
            write: Arc::new(move |resource, values, input, user| {
                let resource = resource.to_owned();
                let created = WriteInput::read(input).map(|input| write(FormData::from_values(values), input, user));
                Box::pin(async move { Ok(ErasedRecord::owned(resource, created?.await?)) })
            }),
            input: WriteInput::of::<I>(),
        }
    }

    /// Creates the record of the resource whose slug is `resource` from the form's `values` and its extra
    /// `input` for `user`.
    pub fn call<'a>(
        &self,
        resource: &str,
        values: Map<String, Value>,
        input: &'a (dyn Any + Send + Sync),
        user: &'a U,
    ) -> BoxFuture<'a, ErasedRecord<'static>> {
        (self.write)(resource, values, input, user)
    }

    /// The name of the extra input's type that the write takes, when it isn't `I`, the form's.
    pub fn mismatched_input<I: 'static>(&self) -> Option<&'static str> {
        self.input.mismatch::<I>()
    }
}

impl<U: Sync + 'static> ReplacedSave<U> {
    /// The update that `write` makes.
    pub fn new<M, I, F>(write: F) -> Self
    where
        M: Send + Sync + 'static,
        I: Send + Sync + 'static,
        F: for<'a> SaveWrite<'a, M, I, U> + Send + Sync + 'static,
    {
        Self {
            write: Arc::new(move |record, values, input, user| {
                let resource = record.resource().to_owned();
                let saved = record.downcast().and_then(|record| {
                    WriteInput::read(input).map(|input| write(record, FormData::from_values(values), input, user))
                });
                Box::pin(async move { Ok(ErasedRecord::owned(resource, saved?.await?)) })
            }),
            input: WriteInput::of::<I>(),
        }
    }

    /// Saves `record` with the form's `values` and its extra `input` for `user`.
    pub fn call<'a>(
        &self,
        record: ErasedRecord<'static>,
        values: Map<String, Value>,
        input: &'a (dyn Any + Send + Sync),
        user: &'a U,
    ) -> BoxFuture<'a, ErasedRecord<'static>> {
        (self.write)(record, values, input, user)
    }

    /// The name of the extra input's type that the write takes, when it isn't `I`, the form's.
    pub fn mismatched_input<I: 'static>(&self) -> Option<&'static str> {
        self.input.mismatch::<I>()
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
                    Self {
                        write: Arc::clone(&self.write),
                        input: self.input,
                    }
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
