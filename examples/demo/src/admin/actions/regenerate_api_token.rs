use halogen::{Action, ActionDefinition, ActionResult, Icon, Notification, Status};
use laravel::auth::Access;

use crate::admin::resources::StaffResource;
use crate::models::{User, UserPolicy};

/// Replaces a staff member's API token, such as a departing writer's, after the admin confirms.
#[derive(Action)]
pub struct RegenerateApiToken;

impl Action<StaffResource> for RegenerateApiToken {
    type Input = ();

    fn definition(definition: ActionDefinition<User, ()>) -> ActionDefinition<User, ()> {
        definition
            .label("Regenerate API token")
            .icon(Icon::KeyRound)
            .requires_confirmation()
            .modal_description("Apps that use the current token stop working.")
    }

    async fn authorize(user: &User, record: &User) -> laravel::Result<Access> {
        Ok(UserPolicy::regenerate_api_token(user, record))
    }

    async fn handle(record: &mut User, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        record.update().api_token(Some(laravel::str::random(40))).await?;
        Ok(ActionResult {
            notification: Some(Notification::new("API token regenerated.").status(Status::Success)),
            ..ActionResult::default()
        })
    }
}
