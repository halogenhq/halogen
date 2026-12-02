pub mod actions;
pub mod relation_managers;
pub mod resources;

use halogen::Panel;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .database_transactions()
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
