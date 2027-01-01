//! Tests of the samples of docs/tables/relationship-columns.md.

use app::models::{Customer, Order, OrderStatus, User};
use app::policies::AdminPolicy;
use halogen::Panel;
use halogen_react::React;
use laravel::model::create;
use laravel::testing::prelude::*;
use tables_columns::relationship_columns::open_orders::CustomerResource;

fn with_open_orders() -> Application {
    app::testing::create_with(
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<CustomerResource>(),
    )
}

#[laravel::test(app = with_open_orders)]
async fn a_count_with_a_condition_leaves_out_the_other_orders_and_sorts(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let busy = create!(Customer::factory() { name: "Busy" }).await?;
    for status in [
        OrderStatus::Pending,
        OrderStatus::Pending,
        OrderStatus::Pending,
        OrderStatus::Pending,
        OrderStatus::Processing,
        OrderStatus::Delivered,
        OrderStatus::Cancelled,
    ] {
        create!(Order::factory() { customer_id: busy.id, status: status }).await?;
    }

    for (sort, place) in [("-open_orders_count", 0), ("open_orders_count", 1)] {
        let quiet = create!(Customer::factory() { name: "Quiet" }).await?;
        create!(Order::factory() {
            customer_id: quiet.id,
            status: OrderStatus::Shipped
        })
        .await?;
        let page = app
            .get(format!("/admin/customers?per_page=100&sort={sort}"))
            .acting_as(&admin)
            .await
            .assert_ok()
            .assert_inertia();
        let counts: Vec<(i64, i64)> = page
            .prop("records.data")
            .and_then(|records| records.as_array())
            .expect("the records")
            .iter()
            .map(|customer| {
                (
                    customer["id"].as_i64().expect("an ID"),
                    customer["open_orders_count"].as_i64().expect("a count"),
                )
            })
            .collect();
        assert!(counts.contains(&(busy.id, 5)), "{counts:?}");
        assert!(counts.contains(&(quiet.id, 0)), "{counts:?}");
        let first = if place == 0 {
            counts[0]
        } else {
            counts[counts.len() - 1]
        };
        assert_eq!(first, (busy.id, 5), "{sort}: {counts:?}");
    }
    Ok(())
}
