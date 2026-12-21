//! The samples of docs/users-and-access/policies.md.

pub mod policy_signatures {
    //#region users-and-access/policies/1
    use laravel::auth::{Access, policy};

    use crate::models::{Order, User};

    pub struct OrderPolicy;

    #[policy]
    impl OrderPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }

        pub fn create(_user: &User) -> bool {
            true
        }

        pub fn update(_user: &User, _order: &Order) -> bool {
            true
        }

        pub fn delete(user: &User, _order: &Order) -> Access {
            if user.is_admin() {
                Access::allow()
            } else {
                Access::deny("Only an admin deletes an order.")
            }
        }

        pub fn share_views(user: &User) -> bool {
            user.is_admin()
        }

        pub fn discuss(_user: &User, order: &Order) -> Access {
            if order.status.is_open() {
                Access::allow()
            } else {
                Access::deny("This order's discussion is closed.")
            }
        }

        pub fn moderate_discussion(user: &User, _order: &Order) -> bool {
            user.is_admin()
        }
    }
    //#endregion users-and-access/policies/1
}
