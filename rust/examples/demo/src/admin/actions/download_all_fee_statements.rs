use halogen::action::ResourceAction;
use halogen::{Action, ActionDefinition, ActionResult, BulkCollectionAction, Icon};
use laravel::auth::Access;

use super::download_fee_statement::access;
use super::download_fee_statements::DownloadFeeStatements;
use crate::admin::resources::StaffResource;
use crate::models::User;

/// Makes one file of what every writer was ever paid, which the auditors ask for at the end of the year. The archive
/// takes longer than a request to read, so the admin learns in the bell that the file is ready.
#[derive(Action)]
pub struct DownloadAllFeeStatements;

impl ResourceAction<StaffResource> for DownloadAllFeeStatements {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Download all fee statements")
            .icon(Icon::Download)
            .downloads()
            .queued()
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(access(user))
    }

    async fn handle(user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let mut staff = User::query().get().await?;
        DownloadFeeStatements::handle(&mut staff, user, &()).await
    }
}
