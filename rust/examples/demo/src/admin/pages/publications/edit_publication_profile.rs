use halogen::form::{ColorPicker, FileUpload, FileVisibility, Form, TextInput};
use halogen::{ActionResult, Input};
use serde::{Deserialize, Serialize};

use crate::models::{Publication, User};
use crate::policies::PublicationPolicy;

/// What the profile edits of the current title.
#[derive(Input, Serialize, Deserialize)]
pub struct PublicationProfile {
    pub name: String,
    #[serde(default)]
    pub tagline: Option<String>,
    /// The logo on the `public` disk, which the publication menu shows.
    #[serde(default)]
    pub logo: Option<String>,
    #[serde(default)]
    pub color: Option<String>,
}

/// The current title's profile, at `{publication}/publication` beside the user's own `profile`, which the publication
/// menu links to for the admins, whom the policy's `update` lets edit it: its name, its tagline, its logo and its
/// accent.
#[halogen::page(slug = "publication", title = "Publication profile", policy = PublicationPolicy::update)]
impl halogen::Page for EditPublicationProfilePage {
    fn components(form: Form<PublicationProfile>) -> Form<PublicationProfile> {
        form.components((
            TextInput::new(PublicationProfile::name).required().max_length(255),
            TextInput::new(PublicationProfile::tagline)
                .max_length(255)
                .helper_text("The line under the title on the website's masthead."),
            FileUpload::new(PublicationProfile::logo)
                .image()
                .disk("public")
                .directory("publications")
                .visibility(FileVisibility::Public)
                .max_size(512),
            ColorPicker::new(PublicationProfile::color)
                .label("Accent")
                .helper_text("The title's accent on the website."),
        ))
    }

    async fn mount(_user: &User) -> laravel::Result<Option<PublicationProfile>> {
        let publication = current().await?;
        Ok(Some(PublicationProfile {
            name: publication.name,
            tagline: publication.tagline,
            logo: publication.logo,
            color: publication.color,
        }))
    }

    async fn submit(_user: &User, profile: PublicationProfile) -> laravel::Result<ActionResult> {
        current()
            .await?
            .update()
            .name(profile.name)
            .tagline(profile.tagline)
            .logo(profile.logo)
            .color(profile.color)
            .await?;
        Ok(ActionResult::success("Publication saved."))
    }
}

/// The title that the request's URL names, which the panel checked the user belongs to.
async fn current() -> laravel::Result<Publication> {
    let key = halogen::tenancy::key::<Publication>()?;
    Publication::find(key).await?.ok_or_else(|| laravel::abort(404))
}
