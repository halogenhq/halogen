use halogen::form::{AiAccess, Form, TextInput};
use halogen::json::{Map, Value};
use halogen::{ActionResult, Input};
use laravel::validation::{DatabaseRules, Rule, Rules};
use serde::{Deserialize, Serialize};

use crate::models::User;
use crate::policies::AdminPolicy;

/// What the profile edits of the logged-in member of the team.
#[derive(Input, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub email: String,
    /// The current password, which a new email needs, and which the page never shows.
    #[serde(default, skip_serializing)]
    pub current_password: Option<String>,
}

/// The logged-in user's own page, first in the user menu. Below its form, the panel
/// offers to change the password and to turn second factors on and off.
#[halogen::page(slug = "profile", title = "Profile", policy = AdminPolicy::view_panel)]
impl halogen::Page for ProfilePage {
    fn components(form: Form<Profile>) -> Form<Profile> {
        form.components((
            TextInput::new(Profile::name).required().max_length(255),
            TextInput::new(Profile::email)
                .email()
                .required()
                .max_length(255),
            TextInput::new(Profile::current_password)
                .label("Current password")
                .password()
                .current_password()
                .hint("Needed to change your email address."),
            AiAccess::new(),
        ))
    }

    async fn mount(user: &User) -> laravel::Result<Option<Profile>> {
        Ok(Some(Profile {
            name: user.name.clone(),
            email: user.email.clone(),
            current_password: None,
        }))
    }

    /// A new address needs the current password, which its field checked, and mustn't be
    /// another user's. It waits for its owner to open the link that the panel mails it.
    async fn submit(user: &User, profile: Profile) -> laravel::Result<ActionResult> {
        if profile.email != user.email {
            let input = Map::from_iter([
                (
                    "current_password".to_owned(),
                    Value::from(profile.current_password),
                ),
                ("email".to_owned(), Value::from(profile.email.as_str())),
            ]);
            Rules::new()
                .field("current_password", [Rule::required()])
                .field("email", [Rule::unique(User::email).ignore(user.id)])
                .validate(&input)
                .await?;
            halogen::accounts::request_email_change(user, &profile.email).await?;
        }

        user.clone().update().name(profile.name).await?;
        Ok(ActionResult::success("Profile saved."))
    }
}
