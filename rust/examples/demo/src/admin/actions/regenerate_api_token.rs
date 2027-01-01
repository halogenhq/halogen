use halogen::action::FormAction;
use halogen::form::FormState;
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;

use crate::models::{User, UserPolicy};

/// Replaces the API token in a staff member's form, such as a departing writer's, after the admin
/// confirms. The form shows the new token at once, to copy, and the save writes it.
#[derive(Action)]
pub struct RegenerateApiToken;

impl FormAction<User> for RegenerateApiToken {
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Regenerate")
            .past_label("Regenerated the API token")
            .icon(Icon::RefreshCw)
            .icon_button()
            .requires_confirmation()
            .modal_heading("Regenerate the API token")
            .modal_description("Apps that use the current token stop working once you save")
    }

    async fn authorize(user: &User, _member: Option<&User>) -> laravel::Result<Access> {
        Ok(UserPolicy::manage_api_tokens(user))
    }

    async fn handle(state: &mut FormState<User>, _user: &User, _: ()) -> laravel::Result<ActionResult> {
        state.set(User::api_token, Some(laravel::str::random(40)));
        Ok(ActionResult::none())
    }
}
