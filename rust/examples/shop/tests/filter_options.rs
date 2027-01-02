//! Two filters of the orders: a select filter whose options the server reads as each visit of the
//! list asks, the countries that the orders ship to, which an admin reads with their count of
//! orders, while the schema that every user shares holds none, and a filter by the date that the
//! order's customer joined.

use std::collections::BTreeMap;

use app::models::{Customer, Order, OrderPolicy, User};
use app::policies::AdminPolicy;
use halogen::Panel;
use halogen::form::{Form, TextInput};
use halogen::table::{DateFilter, SelectFilter, Table, TextColumn};
use halogen::testing::prelude::*;
use halogen_react::React;
use laravel::db::Builder;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

#[halogen::resource(model = Order, policy = OrderPolicy, user = User, record_title_attribute = Order::number)]
impl halogen::ResourceHooks for ShipmentResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required(),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number),)).filters((
            DateFilter::query("customer_since").query_with(
                |query: Builder<Order>, _user: &User, period| {
                    let customers = period
                        .filter(Customer::query(), Customer::created_at)
                        .select_column(Customer::id);
                    query.filter(Order::customer_id.is_in(customers))
                },
            ),
            SelectFilter::new(Order::shipping_country).options_with(
                |user: User| async move {
                    let mut countries = BTreeMap::<String, usize>::new();
                    for country in Order::query().pluck(Order::shipping_country).await? {
                        *countries.entry(country).or_default() += 1;
                    }
                    Ok(countries
                        .into_iter()
                        .map(|(country, orders)| {
                            let label = if user.is_admin() {
                                format!("{country} ({orders})")
                            } else {
                                country.clone()
                            };
                            (country, label)
                        })
                        .collect::<Vec<_>>())
                },
            ),
        ))
    }
}

fn shipments() -> Application {
    app::testing::create_with(
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<ShipmentResource>(),
    )
}

/// The label that the list's `shipping_country` filter offers `country` under, and whether the
/// resource's schema holds options of its own.
async fn offered(app: &Application, user: &User, country: &str) -> (Value, bool) {
    let page = app
        .halogen()
        .index::<ShipmentResource>()
        .acting_as(user)
        .await
        .assert_halogen();
    let filter = |filters: Option<&Value>| {
        filters
            .and_then(Value::as_array)
            .and_then(|filters| {
                filters
                    .iter()
                    .find(|filter| filter["name"] == "shipping_country")
            })
            .cloned()
            .expect("the list's `shipping_country` filter")
    };
    let label = filter(page.prop("filters"))["options"][country].clone();
    let in_schema = filter(page.prop("resource.table.filters"))
        .get("options")
        .is_some();
    (label, in_schema)
}

#[laravel::test(app = shipments)]
async fn a_filters_options_come_from_its_closure_on_each_visit(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let staff = User::factory().staff().create().await?;
    let tuvalu = create!(Order::factory() { shipping_country: "Tuvalu" }).await?;
    let nauru = create!(Order::factory() { shipping_country: "Nauru" }).await?;

    assert_eq!(
        offered(&app, &admin, "Tuvalu").await,
        (json!("Tuvalu (1)"), false)
    );
    assert_eq!(
        offered(&app, &staff, "Tuvalu").await,
        (json!("Tuvalu"), false)
    );
    create!(Order::factory() { shipping_country: "Tuvalu" }).await?;
    assert_eq!(
        offered(&app, &admin, "Tuvalu").await,
        (json!("Tuvalu (2)"), false),
        "each visit reads the options again"
    );

    app.halogen()
        .filter(Order::shipping_country, "Nauru")
        .index::<ShipmentResource>()
        .acting_as(&staff)
        .await
        .assert_halogen()
        .assert_can_see_table_records([&nauru.number])
        .assert_can_not_see_table_records([&tuvalu.number]);
    Ok(())
}

#[laravel::test(app = shipments)]
async fn a_date_filter_of_a_query_keeps_the_records_of_the_chosen_period(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let order = async |joined: &str| -> laravel::Result<Order> {
        let joined: Timestamp = joined.parse()?;
        let customer = create!(Customer::factory() { created_at: joined }).await?;
        create!(Order::factory() { customer_id: customer.id }).await
    };
    let first = order("2025-11-03T00:00:00Z").await?;
    let last = order("2025-11-04T23:59:59Z").await?;
    let later = order("2025-11-05T00:00:00Z").await?;

    app.halogen()
        .filter_named("customer_since", "2025-11-03..2025-11-04")
        .index::<ShipmentResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .assert_can_see_table_records([&first.number, &last.number])
        .assert_can_not_see_table_records([&later.number]);
    Ok(())
}
