//! The actions that delete for good the records in the trash of a resource that
//! [soft-deletes](SoftDeletes) its records.

use laravel::auth::Access;

use super::{Action, ActionDefinition, ActionName, ActionResult, BulkAction};
use crate::http::PanelUser;
use crate::resource::{RecordAbility, SoftDeletes};
use crate::schema::BuiltinActionName;
use crate::{Color, Icon};

/// Deletes a record in the trash from the database, after the user confirms, for the users whom the
/// policy's `force_delete` allows, then goes to the list. It shows on the records in the trash alone,
/// which a [`TrashedFilter`](crate::table::TrashedFilter) lists.
#[derive(Debug)]
pub struct ForceDeleteAction;

/// Deletes the selected records in the trash from the database, after the user confirms, each under
/// the policy's `force_delete`. It is named `force-delete` among the bulk actions, and refuses a
/// record that isn't in the trash.
#[derive(Debug)]
pub struct ForceDeleteBulkAction;

impl ActionName for ForceDeleteAction {
    const NAME: &'static str = BuiltinActionName::ForceDelete.as_str();
}

impl ActionName for ForceDeleteBulkAction {
    const NAME: &'static str = BuiltinActionName::ForceDelete.as_str();
}

impl<R: SoftDeletes<User: PanelUser>> Action<R> for ForceDeleteAction {
    type Input = ();

    fn definition(definition: ActionDefinition<R::Model>) -> ActionDefinition<R::Model> {
        definition
            .icon(Icon::Trash)
            .color(Color::Danger)
            .requires_confirmation()
            .destructive()
            .visible_with(R::is_trashed)
    }

    async fn authorize(user: &R::User, record: &R::Model) -> laravel::Result<Access> {
        if !R::is_trashed(record) {
            return Ok(Access::deny_as_not_found());
        }
        R::check(user, record, RecordAbility::ForceDelete).await
    }

    async fn handle(record: &mut R::Model, user: &R::User, _input: ()) -> laravel::Result<ActionResult> {
        R::force_delete(user, record).await?;
        let panel = crate::panel::current::<R::User>().await?;
        Ok(ActionResult::success(panel.trans("resources.force_deleted", &[]))
            .redirect(R::page_url(crate::ResourcePage::Index)?))
    }
}

impl<R: SoftDeletes> BulkAction<R> for ForceDeleteBulkAction {
    type Input = ();

    fn definition(definition: ActionDefinition<R::Model>) -> ActionDefinition<R::Model> {
        definition
            .icon(Icon::Trash)
            .color(Color::Danger)
            .requires_confirmation()
            .destructive()
            .deselect_records_after_completion()
    }

    async fn authorize(user: &R::User, record: &R::Model) -> laravel::Result<Access> {
        if !R::is_trashed(record) {
            return Ok(Access::deny_as_not_found());
        }
        R::check(user, record, RecordAbility::ForceDelete).await
    }

    async fn handle(record: &mut R::Model, user: &R::User, _input: &()) -> laravel::Result<()> {
        R::force_delete(user, record).await
    }
}
