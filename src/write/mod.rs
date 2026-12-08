//! The contributors' portal at `/write`, beside the staff's panel: where the magazine's writers, staff and
//! freelance, pitch and draft their posts, in Vietnamese, and where a new freelance writer signs up.

mod portal;
mod sign_up;

use halogen::{Panel, PanelId};
use halogen_react::React;
use laravel::http::middleware::CacheHeaders;

pub use self::portal::Portal;
pub use self::sign_up::SignUpPage;
use crate::models::User;
use crate::policies::PortalPolicy;

/// The portal's type, which names it wherever one panel is meant among several:
/// `PostResource::url_in::<Write>(page)` links into it, and `app.halogen().panel::<Write>()` tests it.
pub struct Write;

impl PanelId for Write {
    const ID: &'static str = "write";
}

/// Where the portal answers, which the staff panel's user menu links writers to.
pub const PATH: &str = "/write";

/// The portal, in Vietnamese only, with its own words from the [`Portal`] catalog. It has no login page of its own:
/// writers log in on the magazine's login page, `/login`, which links new freelance writers to the portal's sign-up.
pub fn panel() -> Panel<User, Write> {
    Panel::new(PortalPolicy::view_portal)
        .id::<Write>()
        .path(PATH)
        .renderer::<React>()
        .favicon("/favicon.ico")
        .without_login()
        .registration::<SignUpPage>()
        .email_verification()
        .locale("vi")
        .translations("vi", include_str!("../../resources/lang/halogen/vi.json"))
        .catalog::<Portal>()
        .timezone("Asia/Ho_Chi_Minh")
        // The portal's few pages fit in a row of the topbar.
        .top_navigation()
        .middleware(CacheHeaders::new().private().no_cache())
        .auth_middleware(CacheHeaders::new().private().no_store())
}
