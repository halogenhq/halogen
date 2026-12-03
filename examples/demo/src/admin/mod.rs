pub mod actions;
pub mod components;
pub mod dashboard;
pub mod pages;
pub mod relation_managers;
pub mod resources;
pub mod widgets;

use halogen::{Colors, Icon, MenuItem, NavigationGroup, NavigationItem, Panel, ThemeColor};
use laravel::http::middleware::CacheHeaders;

use crate::models::{DatabaseNotification, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        // Guests reset their password, and users verify their email before they use the panel.
        .password_reset()
        .email_verification()
        .brand_logo("/logo.svg")
        .dark_mode_brand_logo("/logo-dark.svg")
        .brand_logo_height("2rem")
        .favicon("/favicon.ico")
        // Tailwind's blue-700 and blue-400, which keep 4.5:1 against their foregrounds and the page.
        .colors(
            Colors::new()
                .primary(ThemeColor::new("oklch(0.488 0.243 264.376)").dark("oklch(0.707 0.165 254.624)"))
                .primary_foreground(ThemeColor::new("oklch(0.985 0 0)").dark("oklch(0.205 0 0)")),
        )
        .database_transactions()
        .navigation_groups([
            NavigationGroup::new("Content").icon(Icon::PenLine),
            NavigationGroup::new("Community").icon(Icon::Handshake).collapsible(),
        ])
        .navigation_item(
            NavigationItem::new("Website")
                .url("/")
                .icon(Icon::Globe)
                .group("Community")
                .visible(AdminPolicy::view_website),
        )
        .user_menu_items([MenuItem::new("Documentation")
            .url("https://laravel.com/rust")
            .icon(Icon::BookOpen)
            .visible(AdminPolicy::view_website)])
        // Admins wear their role beside their name, and the admins' avatar.
        .user_name(|user: &User| match user.is_admin() {
            true => format!("{} (admin)", user.name),
            false => user.name.clone(),
        })
        .user_avatar(|user: &User| user.is_admin().then(|| "/avatars/admin.svg".to_owned()))
        .unsaved_changes_alerts()
        // Each user's notifications, such as the author's when a post is published, under the bell.
        .database_notifications::<DatabaseNotification>()
        // The browser revalidates the panel's pages, and never stores those of a logged-in user, which
        // set their `Cache-Control` first.
        .middleware(CacheHeaders::new().private().no_cache())
        .auth_middleware(CacheHeaders::new().private().no_store())
        .translations("vi", include_str!("../../resources/lang/halogen/vi.json"))
        // The browser's first language, such as `vi-VN`, which Halogen matches to the `vi` messages.
        .locale_using(|request, _| {
            let language = request.header("accept-language")?.split([',', ';']).next()?;
            Some(language.trim().to_owned())
        })
        .resource(resources::UserResource::new())
        .resource(resources::PostResource::new())
        .resource(resources::CategoryResource::new())
        .resource(resources::AnnouncementResource::new())
        .resource(resources::MeetupResource::new())
        .resource(resources::CommentResource::new())
        .resource(resources::TagResource::new())
        .resource(resources::AgendaItemResource::new())
        .dashboard::<dashboard::AdminDashboard>()
        .profile::<pages::ProfilePage>()
        // The demo's asset module, written by hand as a plain ES module, so that the demo still runs without Node.
        .asset_module("/build/halogen-extensions.js")
        .custom_page::<pages::ReportsPage>()
}
