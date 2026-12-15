//! The samples of docs/rust/tables/saved-views.md.

pub mod store_views {
    //#region tables/saved-views/2
    use halogen::schema::props::TableState;
    use laravel::db::Json;
    use laravel::model::model;
    use laravel::str::Ulid;
    use laravel::time::Timestamp;

    use crate::models::User;

    /// A list's state that a user keeps under a name, which the list's Views menu
    /// applies.
    #[model(table = "saved_views")]
    #[derive(halogen::SavedViewStore)]
    #[saved_view(user = User)]
    pub struct SavedView {
        pub id: Ulid,
        pub user_id: i64,
        pub panel: String,
        pub resource: String,
        pub name: String,
        pub state: Json<TableState>,
        pub shared: bool,
        pub is_default: bool,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,
    }
    //#endregion tables/saved-views/2
}

pub mod store_views_2 {
    use laravel::model::model;
    #[model(table = "saved_views")]
    #[derive(halogen::SavedViewStore)]
    #[saved_view(user = User)]
    pub struct SavedView {
        pub id: laravel::str::Ulid,
        pub user_id: i64,
        pub panel: String,
        pub resource: String,
        pub name: String,
        pub state: laravel::db::Json<halogen::schema::props::TableState>,
        pub shared: bool,
        pub is_default: bool,
        pub created_at: laravel::time::Timestamp,
        pub updated_at: laravel::time::Timestamp,
    }
    //#region tables/saved-views/3
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .saved_views::<SavedView>()
    }
    //#endregion tables/saved-views/3
}

pub mod share_views_team {
    //#region tables/saved-views/4
    use laravel::auth::policy;

    use crate::models::User;

    pub struct OrderPolicy;

    #[policy]
    impl OrderPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }

        /// Admins share their views of the orders with the team.
        pub fn share_views(user: &User) -> bool {
            user.is_admin()
        }
    }
    //#endregion tables/saved-views/4
}

pub mod leave_list_without_views {
    use crate::models::*;
    use halogen::table::*;
    fn table(table: Table<Customer>) -> Table<Customer> {
        //#region tables/saved-views/5
        table.without_saved_views().without_query_persistence()
        //#endregion tables/saved-views/5
    }
}
