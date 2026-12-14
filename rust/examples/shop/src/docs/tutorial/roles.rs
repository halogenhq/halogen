//! The samples of docs/rust/tutorial/roles.md.

pub mod category_writes_require_admin {
    //#region tutorial/roles/1
    use laravel::auth::{Access, policy};

    use crate::models::{Category, User};

    /// The catalog is the admins'; the rest of the team reads it.
    pub struct CategoryPolicy;

    #[policy]
    impl CategoryPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }

        pub fn create(user: &User) -> Access {
            keeps_catalog(user)
        }

        pub fn update(user: &User, _category: &Category) -> Access {
            keeps_catalog(user)
        }

        pub fn delete(user: &User, _category: &Category) -> Access {
            keeps_catalog(user)
        }
    }

    /// Whether the user may change the catalog, which only admins do.
    pub fn keeps_catalog(user: &User) -> Access {
        match user.is_admin() {
            true => Access::allow(),
            false => Access::deny("Only an admin changes the catalog."),
        }
    }
    //#endregion tutorial/roles/1
}

pub mod product_writes_require_admin {
    //#region tutorial/roles/2
    use laravel::auth::{Access, policy};

    use crate::models::{Product, User, keeps_catalog};

    /// The catalog is the admins'; the rest of the team reads it.
    pub struct ProductPolicy;

    #[policy]
    impl ProductPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }

        pub fn create(user: &User) -> Access {
            keeps_catalog(user)
        }

        pub fn update(user: &User, _product: &Product) -> Access {
            keeps_catalog(user)
        }

        pub fn delete(user: &User, _product: &Product) -> Access {
            keeps_catalog(user)
        }
    }
    //#endregion tutorial/roles/2
}
