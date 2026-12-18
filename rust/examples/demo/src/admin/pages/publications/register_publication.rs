use halogen::form::{Form, TextInput};
use halogen::i18n::Catalog;
use halogen::{ActionResult, Input};
use laravel::model::create;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use crate::admin::newsroom::Newsroom;
use crate::models::{Publication, User};
use crate::policies::PublicationPolicy;

/// What a new title starts with.
#[derive(Input, Serialize, Deserialize)]
pub struct NewPublication {
    pub name: String,
    /// The title's address in the panel, as `/admin/anvil`.
    pub slug: String,
    #[serde(default)]
    pub tagline: Option<String>,
}

/// The page that launches a new title of the publisher, at the panel's `/new`, which the publication menu links
/// to. `submit` creates it, under the policy's `create`, with the admin as its first member, and takes them there. A
/// slug that another title has is refused.
#[halogen::page(slug = "new", title = Newsroom::PublicationsRegister, policy = PublicationPolicy::create)]
impl halogen::Page for RegisterPublicationPage {
    fn components(form: Form<NewPublication>) -> Form<NewPublication> {
        form.components((
            TextInput::new(NewPublication::name)
                .label(Newsroom::PublicationsName)
                .required()
                .max_length(255),
            TextInput::new(NewPublication::slug)
                .label(Newsroom::PublicationsSlug)
                .required()
                .alpha_dash()
                .max_length(255)
                .unique_in(Publication::slug),
            TextInput::new(NewPublication::tagline)
                .label(Newsroom::PublicationsTagline)
                .max_length(255)
                .helper_text(Newsroom::PublicationsTaglineHelp),
        ))
    }

    fn submit_label(_user: &User, _data: Option<&NewPublication>) -> Option<String> {
        Some(Newsroom::PublicationsRegister.message())
    }

    async fn submit(user: &User, data: NewPublication) -> laravel::Result<ActionResult> {
        // A slug that is one of the panel's own paths, such as `new` or `logout`, would be shadowed by its route.
        if halogen::tenancy::is_reserved_slug(&data.slug) {
            return Err(InvalidInput::new()
                .with("slug", Newsroom::PublicationsSlugReserved.message())
                .into());
        }
        let publication = create!(Publication {
            name: &data.name,
            slug: &data.slug,
            tagline: data.tagline,
        })
        .await?;
        publication.users().attach(user).await?;
        Ok(ActionResult::none().redirect(halogen::tenancy::url(&publication)?))
    }
}
