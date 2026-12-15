use halogen::form::{Form, TextInput};
use halogen::{ActionResult, Input};
use serde::{Deserialize, Serialize};

use crate::models::User;
use crate::policies::AdminPolicy;

/// What the Newsletter page edits.
#[derive(Input, Serialize, Deserialize)]
pub struct Newsletter {
    pub title: String,
}

/// A schema page whose form `mount` fills and `submit` saves, in the panel's transaction, which needs no
/// Node. Add the page's fields to `Newsletter` and the form, read them in `mount` and write them in
/// `submit`.
#[halogen::page(policy = AdminPolicy::view_panel)]
impl halogen::Page for NewsletterPage {
    fn components(form: Form<Newsletter>) -> Form<Newsletter> {
        form.components((TextInput::new(Newsletter::title).required().max_length(255),))
    }

    async fn mount(_user: &User) -> laravel::Result<Option<Newsletter>> {
        Ok(Some(Newsletter {
            title: "Newsletter".to_owned(),
        }))
    }

    async fn submit(_user: &User, _data: Newsletter) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}
