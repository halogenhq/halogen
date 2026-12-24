use halogen::form::{AiAccess, FileUpload, FileVisibility, Form, Radio, Section, TextInput, Textarea};
use halogen::i18n::Label;
use halogen::json::{Map, Value};
use halogen::{ActionResult, Input};
use laravel::lang;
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
/// laptop's fingerprint reader. Their AI access follows: the personal access tokens with which their AI
/// clients work in the newsroom as them, such as an editor's read-only token for Claude Code.
#[halogen::page(title = "Profile", policy = AdminPolicy::view_panel)]
impl halogen::Page for ProfilePage {
    fn components(form: Form<Profile>) -> Form<Profile> {
        form.components((
            // Each section beside its heading, as the panel's own on this page.
            Section::new("Account").aside().columns(2).schema((
                TextInput::new(Profile::name).required().max_length(255),
                TextInput::new(Profile::email).email().required().max_length(255),
                TextInput::new(Profile::current_password)
                    .password()
                    .current_password()
                    .revealable()
                    .helper_text("Needed to change your email address."),
            )),
            Section::new("About you").aside().schema((
                // The staff form's portrait: a square that the editor crops round.
                FileUpload::new(Profile::avatar)
                    .label("Portrait")
                    .avatar()
                    .circle_cropper()
                    .disk("public")
                    .directory("avatars")
                    .visibility(FileVisibility::Public)
                    .max_size(1024),
                Textarea::new(Profile::bio)
                    .rows(3)
                    .max_length(500)
                    .helper_text("Printed under your articles."),
                Radio::new(Profile::locale)
                    .label("Language")
                    .options([("en", "English"), ("vi", "Tiếng Việt")].map(|(code, name)| (code, own_name(&name))))
                    .required()
                    .inline(),
            )),
            // The tokens with which a staff member's AI clients, such as Claude Code, work in the newsroom as
            // them, and the clients they connected.
            AiAccess::new(),
        ))
    }

    async fn mount(user: &User) -> laravel::Result<Option<Profile>> {
        Ok(Some(Profile {
            name: user.name.clone(),
            email: user.email.clone(),
            current_password: None,
            avatar: user.avatar.clone(),
            bio: user.bio.clone(),
            locale: user.locale.clone(),
        }))
    }

    /// Saves the profile. A new email needs the current password, which the field has already
    /// checked, and mustn't be another user's. It waits aside: the panel mails it a link, and the old
    /// address a notice that can take the change back, and the address changes once the link is
    /// opened.
    async fn submit(user: &User, profile: Profile) -> laravel::Result<ActionResult> {
        if profile.email != user.email {
            let input = Map::from_iter([
                ("current_password".to_owned(), Value::from(profile.current_password)),
                ("email".to_owned(), Value::from(profile.email.as_str())),
            ]);
            Rules::new()
                .field("current_password", [Rule::required()])
                .field("email", [Rule::unique(User::email).ignore(user.id)])
                .validate(&input)
                .await?;
            halogen::accounts::request_email_change(user, &profile.email).await?;
        }

        user.clone()
            .update()
            .name(profile.name)
            .avatar(profile.avatar)
            .bio(profile.bio)
            .locale(profile.locale)
            .await?;
        Ok(ActionResult::success(lang::get!("Profile saved.")))
    }
}

// As a value of the label, which no translation replaces: a reader finds their language by its own name.
fn own_name(language: &dyn std::fmt::Display) -> Label {
    Label::with(":language", &[("language", language)])
}
