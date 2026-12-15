use halogen::Input;
use halogen::entries::TextEntry;
use halogen::form::Form;
use serde::{Deserialize, Serialize};

use crate::models::User;
use crate::policies::AdminPolicy;

/// What the Usage page shows.
#[derive(Input, Serialize, Deserialize)]
pub struct Usage {
    pub title: String,
}

/// A read-only schema page, whose entries show what `mount` reads, which needs no Node. Add what the
/// page shows to `Usage` and the form, and read it in `mount`.
#[halogen::page(policy = AdminPolicy::view_panel)]
impl halogen::Page for UsagePage {
    fn components(form: Form<Usage>) -> Form<Usage> {
        form.components((TextEntry::new(Usage::title),))
    }

    async fn mount(_user: &User) -> laravel::Result<Option<Usage>> {
        Ok(Some(Usage {
            title: "Usage".to_owned(),
        }))
    }
}
