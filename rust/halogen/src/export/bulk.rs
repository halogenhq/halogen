use laravel::auth::Access;

use crate::Icon;
use crate::action::{ActionDefinition, ActionName, BulkActionOf};
use crate::resource::ModelResource;
use crate::schema::BuiltinActionName;

/// Exports the selected records, through the resource's `fn export`: the bulk bar opens the export's
/// dialog, whose file holds the selected records alone, among those that the list's search, filters
/// and tab select and the resource's `query` scope holds, with the same columns, formats, row cap and
/// queue as the list's export. The policy's `export`, or its `view_any` without one, decides who may
/// run it ([`ResourceAbility::Export`](crate::ResourceAbility::Export)). It is named `export` among
/// the bulk actions, and the panel fails to boot when the resource has no `fn export`.
///
/// ```ignore
/// fn toolbar_actions(actions: BulkActions<SubscriberResource>) -> BulkActions<SubscriberResource> {
///     actions.add::<ExportBulkAction>().add::<DeleteBulkAction>()
/// }
/// ```
#[derive(Debug)]
pub struct ExportBulkAction;

impl ActionName for ExportBulkAction {
    const NAME: &'static str = BuiltinActionName::Export.as_str();
}

impl<R: ModelResource> BulkActionOf<R> for ExportBulkAction {
    type Model = R::Model;
    type User = R::User;
    type Input = ();

    fn definition(definition: ActionDefinition<R::Model>) -> ActionDefinition<R::Model> {
        definition.icon(Icon::Download)
    }

    async fn authorize(user: &R::User, _record: &R::Model) -> laravel::Result<Access> {
        R::check_export(user).await
    }

    /// The export's endpoint writes the file, rather than the action's run.
    async fn handle(_record: &mut R::Model, _user: &R::User, _input: &()) -> laravel::Result<()> {
        Err(laravel::Error::msg(
            "an `ExportBulkAction` runs through the export's dialog, which writes the selected records' file",
        ))
    }
}
