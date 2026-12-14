//! The samples of docs/rust/users-and-access/policies.md.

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
            match user.is_admin() {
                true => Access::allow(),
                false => Access::deny("Only an admin deletes an order."),
            }
        }

        pub fn ship(_user: &User, order: &Order) -> Access {
            match order.status.is_open() {
                true => Access::allow(),
                false => Access::deny("Only a pending or processing order ships."),
            }
        }
    }
    //#endregion users-and-access/policies/1
}
