use halogen::form::Select;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input, Width};
use laravel::auth::Access;
use laravel::lang;
use serde::{Deserialize, Serialize};

use crate::admin::resources::StaffResource;
use crate::models::{Role, User, UserPolicy};

/// Gives a colleague another role at the magazine, which opens or closes whole parts of the panel to
/// them. Only an admin changes a role, never their own, so the magazine always keeps an admin, and
/// confirms it's them first: their password, or their second factor once they have one. The modal
/// opens on the colleague's current role.
#[derive(Action)]
pub struct ChangeRole;

#[derive(Input, Serialize, Deserialize)]
pub struct ChangeRoleInput {
    pub role: Role,
}

impl Action<StaffResource> for ChangeRole {
    type Input = ChangeRoleInput;

    fn definition(definition: ActionDefinition<User, ChangeRoleInput>) -> ActionDefinition<User, ChangeRoleInput> {
        definition
            .past_label("Changed their role")
            .icon(Icon::ShieldUser)
            .schema((Select::new(ChangeRoleInput::role).enum_options().required(),))
            .fill_with(|member, _: &User| ChangeRoleInput { role: member.role })
            .modal_heading("Change their role")
            .modal_description("Their role decides what they can open and change in the panel.")
            .modal_submit_action_label("Change role")
            .modal_icon(Icon::ShieldUser)
            .modal_width(Width::Medium)
            .requires_password_confirmation()
    }

    async fn authorize(user: &User, member: &User) -> laravel::Result<Access> {
        Ok(UserPolicy::change_role(user, member))
    }

    async fn handle(member: &mut User, _user: &User, input: ChangeRoleInput) -> laravel::Result<ActionResult> {
        if member.role == input.role {
            return Err(laravel::abort_with(
                409,
                lang::get!(":name already has this role.", name = member.name),
            ));
        }
        member.update().role(input.role).await?;
        Ok(ActionResult::success(lang::get!("Role changed.")))
    }
}
