//! A customer's View page: their orders as the rows of a table, and their addresses, of
//! which the page receives only the fields that its entries show.

use app::admin::resources::CustomerResource;
use app::models::{Address, Customer, Order, User};
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_customer_shows_their_addresses(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let home = Address {
        label: "Home".into(),
        street: "1100 Congress Ave".into(),
        city: "Austin".into(),
        postal_code: Some("78701".into()),
        country: "United States".into(),
        primary: true,
    };
    let customer =
        create!(Customer::factory() { addresses: Some(Json(vec![home])) }).await?;

    app.halogen()
        .show::<CustomerResource>(customer.id)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("record.addresses.0.values.city", "Austin")
        .missing("record.addresses.0.values.postal_code");
    Ok(())
}

#[laravel::test]
async fn a_customer_shows_their_orders(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let customer = Customer::factory().create().await?;
    let order = create!(Order::factory() { customer: &customer }).await?;

    app.halogen()
        .show::<CustomerResource>(customer.id)
        .acting_as(&staff)
        .await
        .assert_halogen()
        .equals("record.orders.0.values.number", order.number.as_str())
        .has("record.orders.0.values.total");
    Ok(())
}
