//! The samples of docs/users-and-access/tenancy.md.

pub mod define_tenant_membership {
    //#region users-and-access/tenancy/set-up-1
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
    //#endregion users-and-access/tenancy/set-up-1
}

pub mod register_tenant_model {
    //#region users-and-access/tenancy/set-up-2
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::{Store, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .tenant::<Store>()
    }
    //#endregion users-and-access/tenancy/set-up-2
}

pub mod choose_url_key {
    use crate::models::{Store, User};
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    //#region users-and-access/tenancy/set-up-3
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .tenant::<Store>()
            .tenant_slug_attribute(Store::slug)
            .tenant_route_prefix("store")
    }
    //#endregion users-and-access/tenancy/set-up-3
}

pub mod read_selected_store {
    //#region users-and-access/tenancy/set-up-4
    use crate::models::Store;

    /// The store that the request's URL names, which the panel checked the user belongs
    /// to.
    pub async fn current_store() -> laravel::Result<Store> {
        Store::find_or_fail(halogen::tenancy::key::<Store>()?).await
    }
    //#endregion users-and-access/tenancy/set-up-4
}

pub mod own_records_through_tenant {
    //#region users-and-access/tenancy/ownership-2
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use laravel::auth::policy;

    use crate::models::{Coupon, Store, User};

    pub struct CouponPolicy;

    #[policy]
    impl CouponPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }

        pub fn create(user: &User) -> bool {
            user.is_admin()
        }

        pub fn update(user: &User, _coupon: &Coupon) -> bool {
            user.is_admin()
        }

        pub fn delete(user: &User, _coupon: &Coupon) -> bool {
            user.is_admin()
        }
    }

    #[halogen::resource(
        model = Coupon,
        policy = CouponPolicy,
        tenant = Store,
        tenant_ownership_relationship = Coupon::store_id,
        record_title_attribute = Coupon::code
    )]
    impl halogen::ResourceHooks for CouponResource {
        fn form(form: Form<Coupon>) -> Form<Coupon> {
            form.components((
                TextInput::new(Coupon::code)
                    .required()
                    .max_length(32)
                    .unique(),
                TextInput::new(Coupon::percent_off)
                    .required()
                    .min_value(1)
                    .max_value(100),
            ))
        }

        fn table(table: Table<Coupon>) -> Table<Coupon> {
            table.columns((
                TextColumn::new(Coupon::code).searchable(),
                TextColumn::new(Coupon::percent_off).suffix("%"),
            ))
        }
    }
    //#endregion users-and-access/tenancy/ownership-2
}

pub mod share_resource_deliberately {
    //#region users-and-access/tenancy/ownership-3
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Category, CategoryPolicy};

    #[halogen::resource(
        model = Category,
        policy = CategoryPolicy,
        without_tenant_scope, // [!code ++]
        simple,
        record_title_attribute = Category::name
    )]
    impl halogen::ResourceHooks for CategoryResource {
        fn form(form: Form<Category>) -> Form<Category> {
            form.components((TextInput::new(Category::name).required(),))
        }

        fn table(table: Table<Category>) -> Table<Category> {
            table.columns((TextColumn::new(Category::name),))
        }
    }
    //#endregion users-and-access/tenancy/ownership-3
}

pub mod own_records_through_join {
    //#region users-and-access/tenancy/ownership-4
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use laravel::auth::policy;

    use crate::models::{Store, Supplier, User};

    pub struct SupplierPolicy;

    #[policy]
    impl SupplierPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }

        pub fn create(user: &User) -> bool {
            user.is_admin()
        }

        pub fn update(user: &User, _supplier: &Supplier) -> bool {
            user.is_admin()
        }

        pub fn delete(user: &User, _supplier: &Supplier) -> bool {
            user.is_admin()
        }
    }

    #[halogen::resource(
        model = Supplier,
        policy = SupplierPolicy,
        tenant = Store,
        tenant_ownership_relationship = Supplier::stores,
        record_title_attribute = Supplier::name
    )]
    impl halogen::ResourceHooks for SupplierResource {
        fn form(form: Form<Supplier>) -> Form<Supplier> {
            form.components((
                TextInput::new(Supplier::name).required().max_length(255),
                TextInput::new(Supplier::email).email().required(),
            ))
        }

        fn table(table: Table<Supplier>) -> Table<Supplier> {
            table.columns((
                TextColumn::new(Supplier::name).searchable(),
                TextColumn::new(Supplier::email),
            ))
        }
    }
    //#endregion users-and-access/tenancy/ownership-4
}
