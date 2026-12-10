use halogen::form::{Form, TextInput};
use halogen::json::{Map, Value};
use halogen::{ActionResult, Input};
use laravel::model::create;
use laravel::validation::{DatabaseRules, InvalidInput, Rule, Rules};
use serde::{Deserialize, Serialize};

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
/// to. `submit` creates it, under the policy's `create`, with the admin as its first member, and takes them there.
#[halogen::page(slug = "new", title = "Register publication", policy = PublicationPolicy::create)]
impl RegisterPublicationPage {
    fn components(form: Form<NewPublication>) -> Form<NewPublication> {
        form.components((
            TextInput::new(NewPublication::name).required().max_length(255),
            TextInput::new(NewPublication::slug)
                .required()
                .alpha_dash()
                .max_length(255),
            TextInput::new(NewPublication::tagline)
                .max_length(255)
                .helper_text("The line under the title on the website's masthead."),
        ))
    }

    fn submit_label(_user: &User, _data: Option<&NewPublication>) -> Option<String> {
        Some("Register publication".to_owned())
    }

    async fn submit(user: &User, data: NewPublication) -> laravel::Result<ActionResult> {
        // A slug that is one of the panel's own paths, such as `new` or `logout`, would be shadowed by its route.
        if halogen::tenancy::is_reserved_slug(&data.slug) {
            return Err(InvalidInput::new()
                .with("slug", "The panel uses this address for a page of its own.")
                .into());
        }
        let input = Map::from_iter([("slug".to_owned(), Value::from(data.slug.as_str()))]);
        Rules::new()
            .field("slug", [Rule::unique(Publication::slug)])
            .validate(&input)
            .await?;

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
