//! The contributors' portal at `/write`, beside the staff's panel: where the magazine's writers, staff and
//! freelance, pitch and draft their posts for the publications they write for, in Vietnamese, and where a new
//! freelance writer signs up.

mod drafts;
mod portal;
mod sign_up;

use halogen::custom::CustomPage;
use halogen::{AssetModule, Panel, PanelId, ResourcePage};
use halogen_react::React;
use laravel::http::middleware::CacheHeaders;

pub use self::drafts::DraftResource;
pub use self::portal::Portal;
pub use self::sign_up::SignUpPage;
use crate::admin::pages::CalendarPage;
use crate::models::{Publication, User};
use crate::policies::PortalPolicy;

/// The portal's type, which names it wherever one panel is meant among several:
/// `DraftResource::url_in::<Write>(page)` links into it, and `app.halogen().panel::<Write>()` tests it.
pub struct Write;

impl PanelId for Write {
    const ID: &'static str = "write";
}

/// Where the portal answers, which the staff panel's user menu links writers to.
pub const PATH: &str = "/write";

/// The portal, in Vietnamese only, with its own words from the [`Portal`] catalog. It has no login page of its own:
/// writers log in on the magazine's login page, `/login`, which links new freelance writers to the portal's sign-up,
/// whose own link to log in leads back there. A writer works under each publication they write for and starts on
/// their drafts, as `/write/forge/drafts`, and a freelance writer whom no editor added to one yet reads that they
/// wait for an editor.
pub fn panel() -> Panel<User, Write> {
    Panel::new(PortalPolicy::view_portal)
        .id::<Write>()
        .path(PATH)
        .renderer::<React>()
        .favicon("/favicon.ico")
        .without_login()
        .registration::<SignUpPage>()
        .email_verification()
        .tenant::<Publication>()
        // The portal has no dashboard: a writer comes to write.
        .home_url_using(|_| DraftResource::url_in::<Write>(ResourcePage::Index))
        .locale("vi")
        .translations("vi", include_str!("../../resources/lang/halogen/vi.json"))
        .catalog::<Portal>()
        .timezone("Asia/Ho_Chi_Minh")
        // The portal's few pages fit in a row of the topbar.
        .top_navigation()
        .database_transactions()
        .resource::<DraftResource>()
        // The staff's Calendar, in the portal's top bar rather than under the staff's Events desk, with the meetups
        // that writers pitch around.
        .custom_page_with::<CalendarPage>(|page| {
            page.navigation_label("Gặp mặt")
                .without_navigation_group()
                .navigation_badge_using(|_| Box::pin(CalendarPage::week_badge("Gặp mặt tuần này")))
        })
        .asset_module(AssetModule::new::<React>("/build/halogen-extensions.js").pages([CalendarPage::COMPONENT]))
        .theme("/build/halogen/theme.css")
        .middleware(CacheHeaders::new().private().no_cache())
        .auth_middleware(CacheHeaders::new().private().no_store())
}
