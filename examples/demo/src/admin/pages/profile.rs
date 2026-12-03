use halogen::action::{PageAction, PageActions};
use halogen::entries::TextEntry;
use halogen::form::{Form, Section, TextInput};
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input, Notification, Status};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::admin::actions::ProposeMeetup;
use crate::models::User;
use crate::policies::AdminPolicy;

/// What the profile page shows of the logged-in user.
#[derive(Input, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub email: String,
}

/// The logged-in user's own profile: a singular resource, which a schema page reads in `mount` and
/// writes in `submit`, with no Node in the host.
#[halogen::page(policy = AdminPolicy::edit_profile, navigation_icon = Icon::UserCog, navigation_group = "Account")]
impl ProfilePage {
    fn components(form: Form<Profile>) -> Form<Profile> {
        form.components((Section::new("Account").schema((
            TextInput::new(Profile::name).required().max_length(255),
            TextEntry::new(Profile::email),
        )),))
    }

    fn mount(user: &User) -> laravel::Result<Profile> {
        Ok(Profile {
            name: user.name.clone(),
            email: user.email.clone(),
        })
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.add::<RegenerateApiToken>().add::<ProposeMeetup>()
    }

    async fn submit(user: &User, profile: Profile) -> laravel::Result<ActionResult> {
        user.clone().update().name(profile.name).await?;
        Ok(ActionResult {
            notification: Some(Notification::new("Profile saved.").status(Status::Success)),
            ..ActionResult::default()
        })
    }
}

/// Replaces the user's API token, after they confirm. Authors hold none.
#[derive(Action)]
pub struct RegenerateApiToken;

impl PageAction<ProfilePage> for RegenerateApiToken {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Regenerate API token")
            .icon(Icon::KeyRound)
            .requires_confirmation()
            .modal_description("Apps that use the current token stop working.")
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(match user.is_author() {
            true => Access::deny("Authors can't hold API tokens."),
            false => Access::allow(),
        })
    }

    async fn handle(user: &User, _input: ()) -> laravel::Result<ActionResult> {
        user.clone().update().api_token(Some(laravel::str::random(40))).await?;
        Ok(ActionResult {
            notification: Some(Notification::new("API token regenerated.").status(Status::Success)),
            ..ActionResult::default()
        })
    }
}
