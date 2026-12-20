use halogen::form::{AiAccess, Form, TextInput};
use halogen::i18n::Catalog;
use halogen::{ActionResult, Input};
use serde::{Deserialize, Serialize};

use super::Portal;
use crate::models::User;
use crate::policies::PortalPolicy;

/// What a writer's portal profile edits: the byline printed under their articles.
#[derive(Input, Serialize, Deserialize)]
pub struct Byline {
    pub name: String,
}

/// A writer's own page in the portal, first in its user menu: their byline, and their AI access, the tokens with
/// which an AI client such as Claude Code reads their drafts as them through the portal's MCP server. A token of the
/// portal reaches their drafts alone: the newsroom's MCP server and API refuse it, as the portal refuses the
/// newsroom's.
#[halogen::page(slug = "profile", title = Portal::Profile, policy = PortalPolicy::view_portal)]
impl halogen::Page for PortalProfilePage {
    fn components(form: Form<Byline>) -> Form<Byline> {
        form.components((
            TextInput::new(Byline::name)
                .required()
                .max_length(255)
                .helper_text(Portal::SignUpByline),
            AiAccess::new(),
        ))
    }

    async fn mount(user: &User) -> laravel::Result<Option<Byline>> {
        Ok(Some(Byline {
            name: user.name.clone(),
        }))
    }

    async fn submit(user: &User, byline: Byline) -> laravel::Result<ActionResult> {
        user.clone().update().name(byline.name).await?;
        Ok(ActionResult::success(Portal::ProfileSaved.message()))
    }
}
