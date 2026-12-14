//! The samples of docs/rust/concepts/authorization.md.

pub mod panel_entry_resource_abilities {
    //#region concepts/authorization/1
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

        /// Hands an order to the carrier, once it has been paid for or packed.
        pub fn ship(_user: &User, order: &Order) -> Access {
            match order.status.is_open() {
                true => Access::allow(),
                false => Access::deny("Only a pending or processing order ships."),
            }
        }
    }
    //#endregion concepts/authorization/1
}

pub mod actions_field_access {
    //#region concepts/authorization/2
    use halogen::form::{Form, TextInput};
    use laravel::auth::policy;

    use crate::models::{Customer, User};

    pub struct ContactDetailsPolicy;

    #[policy]
    impl ContactDetailsPolicy {
        /// The staff ship to a customer's address; only an admin calls them.
        pub fn view_phone(user: &User) -> bool {
            user.is_admin()
        }
    }

    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::phone)
                .tel()
                .max_length(32)
                .visible_for(ContactDetailsPolicy::view_phone),
        ))
    }
    //#endregion concepts/authorization/2
}
