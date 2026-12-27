// What the listeners read of the run that dispatches a write event: an entry has the name of the action that wrote the
// record, and the records of one run share a batch.

use std::any::Any;
use std::sync::Arc;

use laravel::context::{self, Context};
use serde_json::Value;

use crate::PanelUser;
use crate::macro_support::dispatch_write;
use crate::schema::BuiltinActionName;

const BATCH: &str = "halogen.activity.batch";

const ACTION: &str = "halogen.activity.action";

const UNLOGGED: &str = "halogen.activity.unlogged";

tokio::task_local! {
    static WRITTEN: Written;
}

/// The user of a write and the record that it left, whose entry names the records that it relates as the user's form
/// shows them.
#[derive(Debug, Clone)]
pub struct Written {
    user: Arc<dyn Any + Send + Sync>,
    record: Arc<Value>,
}

impl Written {
    pub(crate) fn by<U: PanelUser>(user: &U) -> Self {
        Self {
            user: Arc::new(user.clone()),
            record: Arc::default(),
        }
    }

    /// `record`, as the model serializes it.
    pub(crate) fn of(mut self, record: Value) -> Self {
        self.record = Arc::new(record);
        self
    }

    /// Runs `dispatch`, which dispatches the event of the write.
    pub(crate) async fn during<T>(self, dispatch: impl Future<Output = T>) -> T {
        WRITTEN.scope(self, dispatch).await
    }
}

/// The user and the record of the write whose event the panel dispatches.
pub(crate) fn written<U: PanelUser>() -> Option<(Arc<U>, Arc<Value>)> {
    let Written { user, record } = WRITTEN.try_with(Written::clone).ok()?;
    Some((user.downcast().ok()?, record))
}

/// The event of the entry that a reordering leaves.
pub const REORDER: &str = "reorder";

/// Whether the record event that the built-in `action` dispatches is its entry, so that its `ActionRan` leaves none.
pub(crate) fn logs_its_write(action: &str) -> bool {
    [
        BuiltinActionName::Delete,
        BuiltinActionName::Restore,
        BuiltinActionName::ForceDelete,
    ]
    .iter()
    .any(|builtin| builtin.as_str() == action)
}

/// Dispatches the record event of a write that `action` made, whose entry has that name.
///
/// # Errors
///
/// Fails when a listener does, as `dispatch_write` does.
pub async fn dispatch_as<E: Send + Sync + 'static>(action: &str, event: E) -> laravel::Result<()> {
    if Context::current().is_none() {
        return dispatch_write(event).await;
    }
    context::add_hidden(ACTION, action.to_owned());
    let dispatched = dispatch_write(event).await;
    context::forget_hidden(ACTION);
    dispatched
}

/// Dispatches the record event of a write that the log leaves out, such as that of a record that made room for the one that
/// the user moved.
///
/// # Errors
///
/// Fails when a listener does, as `dispatch_write` does.
pub async fn dispatch_unlogged<E: Send + Sync + 'static>(event: E) -> laravel::Result<()> {
    if Context::current().is_none() {
        return dispatch_write(event).await;
    }
    context::add_hidden(UNLOGGED, true);
    let dispatched = dispatch_write(event).await;
    context::forget_hidden(UNLOGGED);
    dispatched
}

pub(crate) fn is_unlogged() -> bool {
    Context::current().is_some() && context::get_hidden::<bool>(UNLOGGED).is_some()
}

pub(crate) fn action() -> Option<String> {
    Context::current()?;
    context::get_hidden(ACTION)
}

pub(crate) fn batch() -> Option<String> {
    Context::current()?;
    context::get_hidden(BATCH)
}

/// Holds the batch of a queued run for the rest of its job.
pub(crate) fn enter_batch(id: String) {
    context::add_hidden(BATCH, id);
}

/// The batch of a run on several records, which ends with it.
#[derive(Debug)]
#[must_use = "the batch ends as it drops"]
pub struct Batch {
    begins: bool,
}

impl Batch {
    /// Begins a batch, or keeps the queued run's own.
    pub fn begin() -> Self {
        let begins = Context::current().is_some() && batch().is_none();
        if begins {
            enter_batch(laravel::str::ulid().to_string());
        }
        Self { begins }
    }
}

impl Drop for Batch {
    fn drop(&mut self) {
        if self.begins && Context::current().is_some() {
            context::forget_hidden(BATCH);
        }
    }
}
