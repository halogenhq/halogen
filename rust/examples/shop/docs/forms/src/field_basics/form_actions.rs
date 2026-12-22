//! The samples of docs/forms/field-basics.md.

pub mod usage {
    //#region forms/field-basics/form-actions-1
    use halogen::action::FormAction;
    use halogen::form::FormState;
    use halogen::{Action, ActionDefinition, ActionResult, Icon};
    use laravel::auth::Access;

    use crate::models::{Customer, Order, OrderPolicy, User};

    #[derive(Action)]
    pub struct UseCustomerCountry;

    impl FormAction<Order> for UseCustomerCountry {
        type User = User;

        fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
            definition
                .label("Use the customer's country")
                .icon(Icon::MapPin)
                .icon_button()
        }

        async fn authorize(
            user: &User,
            order: Option<&Order>,
        ) -> laravel::Result<Access> {
            Ok(match order {
                Some(order) => OrderPolicy::update(user, order).into(),
                None => OrderPolicy::create(user).into(),
            })
        }

        async fn handle(
            state: &mut FormState<Order>,
            _user: &User,
        ) -> laravel::Result<ActionResult> {
            let customer = match state.get(Order::customer_id) {
                Some(id) => Customer::find(id).await?,
                None => None,
            };
            let Some(customer) = customer else {
                return Err(laravel::abort_with(422, "Choose the customer first."));
            };
            state.set(Order::shipping_country, customer.country);
            Ok(ActionResult::none())
        }
    }
    //#endregion forms/field-basics/form-actions-1
}

pub mod usage_2 {
    //#region forms/field-basics/form-actions-2
    use halogen::form::*;

    use crate::admin::actions::UseCustomerCountry;
    use crate::models::Order;

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::shipping_country)
            .required()
            .max_length(100)
            .suffix_action::<UseCustomerCountry>(),))
    }
    //#endregion forms/field-basics/form-actions-2
}

pub mod actions {
    //#region forms/field-basics/form-actions-3
    use halogen::action::ClientAction;
    use halogen::form::*;

    use crate::admin::actions::UseCustomerCountry;
    use crate::models::Order;

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((FormActions::new()
            .add::<UseCustomerCountry>()
            .add_client(ClientAction::copy("Copy order number", Order::number)),))
    }
    //#endregion forms/field-basics/form-actions-3
}

pub mod clientactionset {
    //#region forms/field-basics/form-actions-4
    use halogen::action::ClientAction;
    use halogen::form::*;

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::slug).hint_client_action(
            ClientAction::set(
                "Generate from name",
                Product::slug,
                Product::name,
                Derive::Slug,
            ),
        ),))
    }
    //#endregion forms/field-basics/form-actions-4
}

pub mod clientactioncopy {
    //#region forms/field-basics/form-actions-5
    use halogen::Icon;
    use halogen::action::ClientAction;
    use halogen::form::*;

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::sku).suffix_client_action(
            ClientAction::copy("Copy SKU", Product::sku).icon(Icon::Copy),
        ),))
    }
    //#endregion forms/field-basics/form-actions-5
}
