//! The contributors' portal at `/write`, beside the staff's panel: where the magazine's writers, staff and
//! freelance, pitch and draft their posts for the publications they write for, in Vietnamese, and where a new
//! freelance writer signs up.

mod drafts;
mod meetups;
mod profile;
mod sign_up;

use halogen::ai::Mcp;
use halogen::i18n::chosen_locale;
use halogen::{Colors, Panel, PanelId, ResourcePage, ability};
use halogen_forge_theme::Forge;
use laravel::http::middleware::CacheHeaders;

pub use self::drafts::DraftResource;
pub use self::meetups::MeetupResource;
pub use self::profile::PortalProfilePage;
pub use self::sign_up::SignUpPage;
use crate::models::{AccessToken, Publication, User};
use crate::policies::PortalPolicy;
use crate::renderer::ForgeRenderer;

/// The portal's type, which names it wherever one panel is meant among several:
/// `DraftResource::url_in::<Write>(page)` links into it, and `app.halogen().panel::<Write>()` tests it.
pub struct Write;

impl PanelId for Write {
    const ID: &'static str = "write";
}

/// Where the portal answers, which the staff panel's user menu links writers to.
pub const PATH: &str = "/write";

/// The portal, in Vietnamese, or in English for a writer who chooses it in the user menu, which keeps the choice on
/// their account, with its own words from the Forge's `lang` files. It has no login page of its own:
/// writers log in on the magazine's login page, `/login`, which links new freelance writers to the portal's sign-up,
/// whose own link to log in leads back there. A writer works under each publication they write for and starts on
/// their drafts, as `/write/forge/drafts`, and a freelance writer whom no editor added to one yet reads that they
/// wait for an editor. A writer's AI client reads their drafts and the meetups through the portal's MCP server, with a token from
/// their portal profile that the newsroom refuses.
pub fn panel() -> Panel<User, Write> {
    let renderer = ForgeRenderer::chosen();
    renderer
        .draw(Panel::new(ability!(PortalPolicy::view_portal)))
        .id::<Write>()
        .path(PATH)
        .favicon("/favicon.ico")
        // A staff writer works in both panels, and tells the portal by its blue.
        .colors(Colors::new().primary("#1447e6"))
        .without_login()
        .registration::<SignUpPage>()
        .email_verification()
        // A writer keeps their byline and their AI access on their portal profile, where a freelance writer deletes
        // their account.
        .profile::<PortalProfilePage>()
        .account_deletion_for(ability!(PortalPolicy::delete_own_account))
        .tenant::<Publication>()
        // The portal has no dashboard: a writer comes to write.
        .home_url_with(|_| DraftResource::url_in::<Write>(ResourcePage::Index))
        .locale("vi")
        .locales(["vi", "en"])
        // A tenant is a publication, in English as in Vietnamese.
        .translations(
            "en",
            include_str!("../../../../../examples/forge/lang/overrides/en.json"),
        )
        .translations(
            "vi",
            include_str!("../../../../../examples/forge/lang/overrides/vi.json"),
        )
        // The writer's own choice, apart from the staff panel's language, or else the one this browser keeps.
        .locale_with(|request, user: Option<&User>| {
            user.and_then(|user| user.portal_locale.clone())
                .or_else(|| chosen_locale(request))
        })
        .on_locale_changed(|user: &User, locale| {
            Box::pin(async move {
                User::query()
                    .filter(User::id.eq(user.id))
                    .update()
                    .portal_locale(locale.to_owned())
                    .await?;
                Ok(())
            })
        })
        .timezone("Asia/Ho_Chi_Minh")
        // The portal's few pages fit in a row of the topbar.
        .top_navigation()
        .database_transactions()
        // A writer who lets an AI client such as Claude Code read their drafts and the meetups, and nothing else of the magazine,
        // connects it to the portal's MCP server with a token from their portal profile. The tokens share the
        // newsroom's table, and each panel accepts its own alone: a staff writer keeps one for each.
        .access_tokens::<AccessToken>()
        .mcp(Mcp::new())
        .resource::<DraftResource>()
        .resource::<MeetupResource>()
        .theme(renderer.theme())
        .theme_preset::<Forge>()
        .middleware(CacheHeaders::new().private().no_cache())
        .auth_middleware(CacheHeaders::new().private().no_store())
}
