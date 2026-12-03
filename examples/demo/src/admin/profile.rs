use halogen::form::{Form, Radio, Section, TextInput, Textarea};
use halogen::json::{Map, Value};
use halogen::{ActionResult, Input, Notification, Status};
use laravel::time::Timestamp;
use laravel::validation::{DatabaseRules, Rule, Rules};
use serde::{Deserialize, Serialize};

use crate::models::User;
use crate::policies::AdminPolicy;

/// What the profile page edits of the logged-in staff member.
#[derive(Input, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub email: String,
    /// The current password, which a new email needs, and which the page never shows.
    #[serde(default, skip_serializing)]
    pub current_password: Option<String>,
    /// The few lines the website prints under their articles.
    #[serde(default)]
    pub bio: Option<String>,
    /// The language the panel speaks to them.
    pub locale: String,
}

/// A staff member's own profile, which leads the user menu: a schema page that reads it in `mount`
/// and writes it in `submit`, below which the panel offers to change the password.
#[halogen::page(policy = AdminPolicy::view_panel)]
impl ProfilePage {
    fn components(form: Form<Profile>) -> Form<Profile> {
        form.components((
            Section::new("Account").schema((
                TextInput::new(Profile::name).required().max_length(255),
                TextInput::new(Profile::email).email().required().max_length(255),
                TextInput::new(Profile::current_password)
                    .label("Current password")
                    .password()
                    .hint("Needed to change your email address."),
            )),
            Section::new("About you").schema((
                Textarea::new(Profile::bio)
                    .rows(3)
                    .max_length(500)
                    .helper_text("Printed under your articles."),
                Radio::new(Profile::locale)
                    .label("Language")
                    .options([("en", "English"), ("vi", "Tiếng Việt")])
                    .required()
                    .inline(),
            )),
        ))
    }

    fn mount(user: &User) -> laravel::Result<Profile> {
        Ok(Profile {
            name: user.name.clone(),
            email: user.email.clone(),
            current_password: None,
            bio: user.bio.clone(),
            locale: user.locale.clone(),
        })
    }

    /// Saves the profile. A new email needs the current password, mustn't be another user's, and
    /// is unverified until the user opens the link that the panel sends it.
    async fn submit(user: &User, profile: Profile) -> laravel::Result<ActionResult> {
        let is_new_email = profile.email != user.email;
        if is_new_email {
            // Counts against the budget of guesses that the panel's password update shares.
            halogen::check_current_password(user, &profile.current_password.unwrap_or_default()).await?;
            let input = Map::from_iter([("email".to_owned(), Value::from(profile.email.as_str()))]);
            Rules::new()
                .field("email", [Rule::unique(User::email).ignore(user.id)])
                .validate(&input)
                .await?;
        }

        let mut user = user.clone();
        let mut update = user
            .update()
            .name(profile.name)
            .email(profile.email)
            .bio(profile.bio)
            .locale(profile.locale);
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
