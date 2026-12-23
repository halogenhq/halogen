use halogen::accounts::{HasAppAuthentication, HasAppAuthenticationRecovery, HasEmailAuthentication, HasPasskeys};
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
use laravel::auth::Access;
use laravel::lang;

use crate::admin::resources::StaffResource;
use crate::models::{User, UserPolicy};

/// Turns every second factor of a colleague off, for someone who lost their phone and their recovery
/// codes: their authenticator app, their recovery codes, their email codes and their passkeys. As an
/// admin or an editor, they then set one up again as they next log in, before the panel lets them on.
#[derive(Action)]
pub struct ResetMultiFactorAuthentication;

impl Action<StaffResource> for ResetMultiFactorAuthentication {
    type Input = ();

    fn definition(definition: ActionDefinition<User, ()>) -> ActionDefinition<User, ()> {
        definition
            .label("Reset multi-factor authentication")
            .past_label("Reset their multi-factor authentication")
            .icon(Icon::ShieldOff)
            .color(Color::Danger)
            .requires_confirmation()
            .modal_description("They set up a new second factor as they next log in.")
            .visible_with(User::has_multi_factor_authentication)
    }

    async fn authorize(user: &User, member: &User) -> laravel::Result<Access> {
        Ok(UserPolicy::reset_multi_factor_authentication(user, member))
    }

    async fn handle(member: &mut User, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        member.save_app_authentication_secret(None).await?;
        member.save_app_authentication_recovery_codes(None).await?;
        member.save_email_authentication(false).await?;
        member
            .change_passkeys(|passkeys| {
                let had = !passkeys.is_empty();
                passkeys.clear();
                had
            })
            .await?;
        Ok(ActionResult::success(lang::get!(
            ":name's multi-factor authentication is off.",
            name = member.name
        )))
    }
}
