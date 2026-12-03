pub mod actions;
pub mod relation_managers;
pub mod resources;

use halogen::{Colors, Icon, NavigationGroup, NavigationItem, Panel, ThemeColor};

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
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
}
