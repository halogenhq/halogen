//! The actions that take records out of the trash of a resource that [soft-deletes](SoftDeletes) its
//! records.

use laravel::auth::Access;

use super::{Action, ActionDefinition, ActionName, ActionResult, BulkAction};
use crate::Icon;
use crate::http::PanelUser;
use crate::resource::{RecordAbility, SoftDeletes};
use crate::schema::BuiltinActionName;

/// Takes a record out of the trash, for the users whom the policy's `restore` allows. It shows on the
/// records in the trash alone, which a [`TrashedFilter`](crate::table::TrashedFilter) lists, and the
/// toast of a delete on a soft-deleting resource offers it to the users who may restore what it
/// deleted.
///
/// ```ignore
/// actions.add::<EditAction>().add::<DeleteAction>().add::<RestoreAction>().add::<ForceDeleteAction>()
/// ```
#[derive(Debug)]
pub struct RestoreAction;

/// Takes the selected records out of the trash, each under the policy's `restore`. It is named
/// `restore` among the bulk actions, and refuses a record that isn't in the trash.
#[derive(Debug)]
pub struct RestoreBulkAction;

impl ActionName for RestoreAction {
    const NAME: &'static str = BuiltinActionName::Restore.as_str();
}

impl ActionName for RestoreBulkAction {
    const NAME: &'static str = BuiltinActionName::Restore.as_str();
}

impl<R: SoftDeletes<User: PanelUser>> Action<R> for RestoreAction {
    type Input = ();

    fn definition(definition: ActionDefinition<R::Model>) -> ActionDefinition<R::Model> {
        definition.icon(Icon::RotateCcw).visible_with(R::is_trashed)
    }

    async fn authorize(user: &R::User, record: &R::Model) -> laravel::Result<Access> {
        if !R::is_trashed(record) {
            return Ok(Access::deny_as_not_found());
        }
        R::check(user, record, RecordAbility::Restore).await
    }

    async fn handle(record: &mut R::Model, user: &R::User, _input: ()) -> laravel::Result<ActionResult> {
        R::restore(user, record).await?;
        let panel = crate::panel::current::<R::User>().await?;
        Ok(ActionResult::success(panel.trans("resources.restored", &[])))
    }
}

impl<R: SoftDeletes> BulkAction<R> for RestoreBulkAction {
    type Input = ();

    fn definition(definition: ActionDefinition<R::Model>) -> ActionDefinition<R::Model> {
        definition.icon(Icon::RotateCcw).deselect_records_after_completion()
    }

    async fn authorize(user: &R::User, record: &R::Model) -> laravel::Result<Access> {
        if !R::is_trashed(record) {
            return Ok(Access::deny_as_not_found());
        }
        R::check(user, record, RecordAbility::Restore).await
    }

    async fn handle(record: &mut R::Model, user: &R::User, _input: &()) -> laravel::Result<()> {
        R::restore(user, record).await
    }
}
