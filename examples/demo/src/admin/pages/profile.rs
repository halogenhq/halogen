use halogen::action::{PageAction, PageActions};
use halogen::form::{Form, Section, TextInput};
use halogen::json::{Map, Value};
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input, Notification, Status};
use laravel::auth::{Access, Authenticatable};
use laravel::time::Timestamp;
use laravel::validation::{DatabaseRules, InvalidInput, Rule, Rules};
use serde::{Deserialize, Serialize};

use crate::admin::actions::ProposeMeetup;
use crate::models::User;
use crate::policies::AdminPolicy;

/// What the profile page edits of the logged-in user.
#[derive(Input, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub email: String,
    /// The current password, which a new email needs, and which the page never shows.
    #[serde(default, skip_serializing)]
    pub current_password: Option<String>,
}

/// The logged-in user's own profile, which leads the user menu: a singular resource, which a schema
/// page reads in `mount` and writes in `submit`, with no Node in the host. `make:halogen-page
/// EditProfile --profile` writes the same page.
#[halogen::page(policy = AdminPolicy::edit_profile)]
impl ProfilePage {
    fn components(form: Form<Profile>) -> Form<Profile> {
        form.components((Section::new("Account").schema((
            TextInput::new(Profile::name).required().max_length(255),
            TextInput::new(Profile::email).email().required().max_length(255),
            TextInput::new(Profile::current_password)
                .label("Current password")
                .password()
                .hint("Needed to change your email address."),
        )),))
    }

    fn mount(user: &User) -> laravel::Result<Profile> {
        Ok(Profile {
            name: user.name.clone(),
            email: user.email.clone(),
            current_password: None,
        })
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.add::<RegenerateApiToken>().add::<ProposeMeetup>()
    }

    /// Saves the name and the email. A new email needs the current password, mustn't be another
    /// user's, and is unverified until the user opens the link that the panel sends it.
    async fn submit(user: &User, profile: Profile) -> laravel::Result<ActionResult> {
        let is_new_email = profile.email != user.email;
        if is_new_email {
            let current = profile.current_password.unwrap_or_default();
            let is_current = match user.auth_password() {
                Some(hash) => laravel::hash::check(&current, hash).await,
                None => false,
            };
            if !is_current {
                return Err(InvalidInput::new()
                    .with("current_password", "The password is incorrect.")
                    .into());
            }
            let input = Map::from_iter([("email".to_owned(), Value::from(profile.email.as_str()))]);
            Rules::new()
                .field("email", [Rule::unique(User::email).ignore(user.id)])
                .validate(&input)
                .await?;
        }

        let mut user = user.clone();
        let mut update = user.update().name(profile.name).email(profile.email);
        if is_new_email {
            update = update.email_verified_at(None::<Timestamp>);
        }
        update.await?;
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
