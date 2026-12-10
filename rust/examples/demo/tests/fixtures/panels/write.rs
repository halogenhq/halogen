use halogen::{Panel, PanelId};

use crate::models::User;
use crate::policies::AdminPolicy;

/// The Write panel's type, which names it wherever one panel is meant among several:
/// `PostResource::url_in::<Write>(page)` links into it, and `app.halogen().panel::<Write>()` tests it.
pub struct Write;

impl PanelId for Write {
    const ID: &'static str = "write";
}

/// The Write panel at `/write`, beside the admin panel. Register its resources and pages here, and let in
/// the users it serves with a rule of its own in place of `AdminPolicy::view_panel`.
pub fn panel() -> Panel<User, Write> {
    Panel::new(AdminPolicy::view_panel)
        .id::<Write>()
        .path("/write")
        .renderer::<halogen_react::React>()
}
