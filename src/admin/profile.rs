use halogen::form::{FileUpload, FileVisibility, Form, Radio, Section, TextInput, Textarea};
use halogen::json::{Map, Value};
use halogen::{ActionResult, Input};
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
    /// The round portrait beside their articles, on the `public` disk.
    #[serde(default)]
    pub avatar: Option<String>,
    /// The few lines the website prints under their articles.
    #[serde(default)]
    pub bio: Option<String>,
    /// The language the panel speaks to them.
    pub locale: String,
}

/// A staff member's own profile, which leads the user menu: a schema page that reads it in `mount`
/// and writes it in `submit`, below which the panel offers to change the password and, in its
/// multi-factor authentication section, to set up the second factors that the panel offers: the
/// authenticator app with its recovery codes, codes by email, and passkeys, such as the admin's
/// laptop's fingerprint reader.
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
                    .current_password()
                    .hint("Needed to change your email address."),
            )),
            Section::new("About you").schema((
                // The staff form's portrait: a square that the editor crops round.
                FileUpload::new(Profile::avatar)
                    .label("Portrait")
                    .avatar()
                    .circle_cropper()
                    .disk("public")
                    .directory("avatars")
                    .visibility(FileVisibility::Public)
                    .max_size_kb(1024),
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
            avatar: user.avatar.clone(),
            bio: user.bio.clone(),
            locale: user.locale.clone(),
        })
    }

    /// Saves the profile. A new email needs the current password, which the field has already
    /// checked, mustn't be another user's, and is unverified until the user opens the link that the
    /// panel sends it.
    async fn submit(user: &User, profile: Profile) -> laravel::Result<ActionResult> {
        let is_new_email = profile.email != user.email;
        if is_new_email {
            let input = Map::from_iter([
                ("current_password".to_owned(), Value::from(profile.current_password)),
                ("email".to_owned(), Value::from(profile.email.as_str())),
            ]);
            Rules::new()
                .field("current_password", [Rule::required()])
                .field("email", [Rule::unique(User::email).ignore(user.id)])
                .validate(&input)
                .await?;
        }

        let mut user = user.clone();
        let mut update = user
            .update()
            .name(profile.name)
            .email(profile.email)
            .avatar(profile.avatar)
            .bio(profile.bio)
            .locale(profile.locale);
        if is_new_email {
            update = update.email_verified_at(None::<Timestamp>);
        }
        update.await?;
        Ok(ActionResult::success("Profile saved."))
    }
}
