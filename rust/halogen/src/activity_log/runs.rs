// What the listeners read of the run that dispatches a write event: an entry has the name of the action that wrote the
// record, and the records of one run share a batch.

use laravel::context::{self, Context};

use crate::macro_support::dispatch_write;
use crate::schema::BuiltinActionName;

const BATCH: &str = "halogen.activity.batch";

const ACTION: &str = "halogen.activity.action";

/// The event of an entry that a reordering leaves.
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
