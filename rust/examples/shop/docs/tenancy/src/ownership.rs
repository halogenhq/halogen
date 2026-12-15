//! The samples of docs/rust/tenancy/ownership.md.

pub mod own_records_through_tenant {
    //#region tenancy/ownership/2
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
    //#endregion tenancy/ownership/2
}

pub mod share_resource_deliberately {
    //#region tenancy/ownership/3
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
    //#endregion tenancy/ownership/3
}

pub mod own_records_through_join {
    //#region tenancy/ownership/4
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
    //#endregion tenancy/ownership/4
}
