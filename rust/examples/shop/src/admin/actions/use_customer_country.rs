use halogen::action::FormAction;
use halogen::form::FormState;
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;

use crate::models::{Customer, Order, OrderPolicy, User};

/// Fills an order's shipping country from its customer's, where their orders ship unless
/// they ask for another. The form shows the country at once, and the save writes it.
#[derive(Action)]
pub struct UseCustomerCountry;

impl FormAction<Order> for UseCustomerCountry {
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Use the customer's country")
            .icon(Icon::MapPin)
            .icon_button()
    }

    async fn authorize(user: &User, order: Option<&Order>) -> laravel::Result<Access> {
        Ok(match order {
            Some(order) => OrderPolicy::update(user, order).into(),
            None => OrderPolicy::create(user).into(),
        })
    }

    async fn handle(
        state: &mut FormState<Order>,
        _user: &User,
        _: (),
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
