//! The samples of docs/rust/resources/activity-log.md.

pub mod define_log_storage {
    //#region resources/activity-log/1
    use halogen::events::{FieldChange, Origin};
    use laravel::db::Json;
    use laravel::model::model;
    use laravel::str::Ulid;
    use laravel::time::Timestamp;

    use crate::models::User;

    /// An entry of the shop's activity log: who did what to which record, and what
    /// changed.
    #[model(table = "activity_log")]
    #[derive(halogen::ActivityLogStore)]
    #[activity_log(user = User)]
    pub struct ActivityEntry {
        pub id: Ulid,
        pub user_id: Option<i64>,
        pub panel: String,
        pub resource: Option<String>,
        pub record_key: Option<String>,
        pub event: String,
        pub batch: Option<String>,
        pub tenant: Option<String>,
        pub origin: Option<Json<Origin>>,
        pub changes: Json<Vec<FieldChange>>,
        pub created_at: Timestamp,
    }
    //#endregion resources/activity-log/1
}

pub mod register_storage_access {
    //#region resources/activity-log/2
    use halogen::Panel;
    use halogen_react::React;
    use laravel::auth::policy;
    use laravel::time::ToSpan;

    use crate::models::{ActivityEntry, User};
    use crate::policies::AdminPolicy;

    pub struct ActivityPolicy;

    #[policy]
    impl ActivityPolicy {
        pub fn view_activity(user: &User) -> bool {
            user.is_admin()
        }
    }

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .activity_log::<ActivityEntry>()
            .activity_log_page(ActivityPolicy::view_activity)
            .activity_log_retention(1.year())
    }
    //#endregion resources/activity-log/2
}

pub mod authorize_record_history {
    //#region resources/activity-log/3
    use laravel::auth::policy;

    use crate::models::{Order, User};

    pub struct OrderPolicy;

    #[policy]
    impl OrderPolicy {
        /// The staff ship orders; only admins read who changed a total.
        pub fn view_activity(user: &User, _order: &Order) -> bool {
            user.is_admin()
        }
    }
    //#endregion resources/activity-log/3
}

pub mod expose_activity_page {
    //#region resources/activity-log/4
    use halogen::{NavigationItem, Panel};
    use halogen_react::React;
    use laravel::auth::policy;

    use crate::admin::Department;
    use crate::models::{ActivityEntry, User};
    use crate::policies::AdminPolicy;

    pub struct ActivityPolicy;
    #[policy]
    impl ActivityPolicy {
        pub fn view_activity(user: &User) -> bool {
            user.is_admin()
        }
    }

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .activity_log::<ActivityEntry>()
            .activity_log_page(ActivityPolicy::view_activity)
            .navigation_item(NavigationItem::activity().group(Department::Sales).sort(3))
    }
    //#endregion resources/activity-log/4
}

pub mod link_one_members_entries {
    //#region resources/activity-log/6
    use halogen::activity_log::ActivityUrl;
    use halogen::{Icon, NavigationItem, Panel};
    use halogen_react::React;
    use laravel::auth::policy;

    use crate::models::{ActivityEntry, User};
    use crate::policies::AdminPolicy;

    pub struct ActivityPolicy;
    #[policy]
    impl ActivityPolicy {
        pub fn view_activity(user: &User) -> bool {
            user.is_admin()
        }
    }

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .activity_log::<ActivityEntry>()
            .activity_log_page(ActivityPolicy::view_activity)
            .navigation_item(
                NavigationItem::new("My changes")
                    .url_with(|user: &User| ActivityUrl::new().actor(user).url())
                    .icon(Icon::ScrollText)
                    .visible_for(ActivityPolicy::view_activity),
            )
    }
    //#endregion resources/activity-log/6
}
