use halogen::form::{Form, TextInput, Toggle};
use halogen::{ActionResult, Icon, Input};
use serde::{Deserialize, Serialize};

use crate::models::{Setting, User};
use crate::policies::AdminPolicy;

/// What the Settings page edits of the publication's settings.
#[derive(Input, Serialize, Deserialize)]
pub struct Settings {
    pub site_name: String,
    pub tagline: Option<String>,
    pub contact_email: String,
    pub comments_enabled_by_default: bool,
}

/// The publication's settings: a singular resource, which the page reads in `mount` and writes in
/// `submit`.
#[halogen::page(
    policy = AdminPolicy::view_settings,
    navigation_icon = Icon::Settings,
    navigation_group = "Administration"
)]
impl SettingsPage {
    fn components(form: Form<Settings>) -> Form<Settings> {
        form.components((
            TextInput::new(Settings::site_name).required().max_length(100),
            TextInput::new(Settings::tagline).max_length(255),
            TextInput::new(Settings::contact_email).email().required(),
            Toggle::new(Settings::comments_enabled_by_default).label("Open new posts for comments"),
        ))
    }

    async fn mount(_user: &User) -> laravel::Result<Settings> {
        let setting = Setting::current().await?;
        Ok(Settings {
            site_name: setting.site_name,
            tagline: setting.tagline,
            contact_email: setting.contact_email,
            comments_enabled_by_default: setting.comments_enabled_by_default,
        })
    }

    async fn submit(user: &User, settings: Settings) -> laravel::Result<ActionResult> {
        if !AdminPolicy::update_settings(user) {
            return Err(laravel::abort_with(403, "Only editors change the settings."));
        }
        Setting::current()
            .await?
            .update()
            .site_name(settings.site_name)
            .tagline(settings.tagline)
            .contact_email(settings.contact_email)
            .comments_enabled_by_default(settings.comments_enabled_by_default)
            .await?;
        Ok(ActionResult::default())
    }
}
