//! The samples of docs/rust/tenancy/set-up.md.

pub mod define_tenant_membership {
    //#region tenancy/set-up/1
    use halogen::{HasTenants, Tenant};
    use laravel::model::{BelongsToMany, model};
    use laravel::time::Timestamp;

    use crate::models::User;

    /// A store of the shop, whose team belongs to it through the `store_user` table.
    #[model(route_key = "slug")]
    pub struct Store {
        pub id: i64,
        pub name: String,
        pub slug: String,
        pub logo: Option<String>,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,

        #[belongs_to_many]
        pub users: BelongsToMany<User>,
    }

    impl Tenant for Store {
        fn name(&self) -> String {
            self.name.clone()
        }

        fn avatar_url(&self) -> Option<String> {
            self.logo.clone()
        }
    }

    impl HasTenants<Store> for User {
        async fn tenants(&self) -> laravel::Result<Vec<Store>> {
            let query = Store::query().order_by(Store::name.asc());
            if self.is_admin() {
                return query.get().await;
            }
            query
                .has_where(Store::users, User::id.eq(self.id))
                .get()
                .await
        }

        async fn can_access_tenant(&self, store: &Store) -> laravel::Result<bool> {
            if self.is_admin() {
                return Ok(true);
            }
            Store::query()
                .has_where(Store::users, User::id.eq(self.id))
                .filter(Store::id.eq(store.id))
                .exists()
                .await
        }
    }
    //#endregion tenancy/set-up/1
}

pub mod register_tenant_model {
    //#region tenancy/set-up/2
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::{Store, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .tenant::<Store>()
    }
    //#endregion tenancy/set-up/2
}

pub mod choose_url_key {
    use crate::models::{Store, User};
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    //#region tenancy/set-up/3
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .tenant::<Store>()
            .tenant_slug_attribute(Store::slug)
            .tenant_route_prefix("store")
    }
    //#endregion tenancy/set-up/3
}

pub mod read_selected_store {
    //#region tenancy/set-up/4
    use crate::models::Store;

    /// The store that the request's URL names, which the panel checked the user belongs
    /// to.
    pub async fn current_store() -> laravel::Result<Store> {
        let key = halogen::tenancy::key::<Store>()?;
        Store::find(key).await?.ok_or_else(|| laravel::abort(404))
    }
    //#endregion tenancy/set-up/4
}
