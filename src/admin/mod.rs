pub mod resources;

use halogen::Panel;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .database_transactions()
        .resource(resources::UserResource::new())
        .resource(resources::PostResource::new())
        .resource(resources::CategoryResource::new())
        .resource(resources::AnnouncementResource::new())
}
