use std::future::Future;

use halogen::PanelUser;
use laravel::auth::Access;
use laravel::lang;

use crate::Tasks;

/// What the plugin asks of the application's user, as `impl OperationsUser for User`. The queue and
/// the workflows serve every tenant of the application, so answer for its own staff, never for a
/// tenant's administrators.
pub trait OperationsUser: PanelUser {
    /// Whether the user sees the queued work, whose errors may quote what a job worked on.
    fn can_view_operations(&self) -> bool;

    /// Whether the user forgets a failed job, cancels a batch or a workflow's run, and retries a run,
    /// which does its work again.
    fn can_manage_operations(&self) -> bool;

    /// The work that the staff starts from the Tasks page, none by default. Each is a queued `halogen::Action` on the
    /// plugin's [`Task`](crate::Task), whose own `authorize` says who starts it:
    ///
    /// ```ignore
    /// fn tasks(tasks: Tasks<Self>) -> Tasks<Self> {
    ///     tasks.add::<RebuildSearchIndex>()
    /// }
    /// ```
    fn tasks(tasks: Tasks<Self>) -> Tasks<Self> {
        tasks
    }

    /// The user whose key is `id`, by whom the pages name who started a task, as `User::find(id).await` gives them. By
    /// default the pages show the key.
    fn find_for_operations(id: Self::Id) -> impl Future<Output = laravel::Result<Option<Self>>> + Send {
        let _ = id;
        async { Ok(None) }
    }
}

/// Who sees the queued work and who changes it, as [`OperationsUser`] answers.
pub struct OperationsPolicy;

impl OperationsPolicy {
    /// Opens the pages and their lists.
    pub fn view_any<U: OperationsUser>(user: &U) -> Access {
        if user.can_view_operations() {
            Access::allow()
        } else {
            Access::deny(lang::get!("You can't see the application's queued work."))
        }
    }

    /// Opens the page of a job, a batch or a run, which shows its error.
    pub fn view<U: OperationsUser, R>(user: &U, _record: &R) -> Access {
        Self::view_any(user)
    }

    /// Only the application adds to its queued work.
    pub fn create<U: OperationsUser>(_user: &U) -> bool {
        false
    }

    /// Nobody edits a job, a batch or a run.
    pub fn update<U: OperationsUser, R>(_user: &U, _record: &R) -> bool {
        false
    }

    /// Forgets a failed job.
    pub fn delete<U: OperationsUser, R>(user: &U, _record: &R) -> Access {
        Self::manage(user)
    }

    /// Cancels a batch or a run, and retries a run.
    pub fn manage<U: OperationsUser>(user: &U) -> Access {
        if user.can_manage_operations() {
            Access::allow()
        } else {
            Access::deny(lang::get!("You can't change the application's queued work."))
        }
    }
}
