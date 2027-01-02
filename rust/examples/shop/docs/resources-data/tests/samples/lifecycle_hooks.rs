//! Tests and samples for docs/resources/lifecycle-hooks.md.

use app::models::{Customer, User};
use app::policies::AdminPolicy;
use halogen::Panel;
use halogen::action::DeleteAction;
use halogen::testing::prelude::*;
use halogen_react::React;
use laravel::testing::prelude::*;
use resources_data::lifecycle_hooks::replace_one_actions_write::CustomerResource;

fn with_erasing_customers() -> Application {
    let panel = Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<CustomerResource>();
    app::testing::create_with(panel)
}

#[laravel::test(app = with_erasing_customers)]
async fn a_precognitive_delete_stops_before_the_write_that_replaces_it(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let delete = || {
        app.halogen::<User>()
            .call_action::<CustomerResource, DeleteAction>(customer.id, ())
            .acting_as(&admin)
    };

    delete()
        .precognitive()
        .await
        .assert_successful_precognition();
    assert_eq!(
        Customer::find_or_fail(customer.id).await?.name,
        customer.name
    );
    delete().await.assert_redirect();
    assert_eq!(
        Customer::find_or_fail(customer.id).await?.name,
        "Erased customer"
    );
    Ok(())
}

mod refuse_an_overlap {
    use app::admin::resources::CategoryResource;
    use app::models::{Category, Product, User};
    use app::policies::AdminPolicy;
    use halogen::Panel;
    use halogen::testing::prelude::*;
    use halogen_react::React;
    use laravel::model::create;
    use laravel::testing::prelude::*;
    use laravel::time::{Timestamp, ToSpan};
    use resources_data::lifecycle_hooks::check_other_records::ProductResource;

    fn with_sales() -> Application {
        let panel = Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<CategoryResource>()
            .resource::<ProductResource>();
        app::testing::create_with(panel)
    }

    #[laravel::test(app = with_sales)]
    async fn a_category_has_one_sale_at_a_time(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let category = Category::factory().create().await?;
        let noon: Timestamp = "2026-11-10T12:00:00Z".parse()?;
        let kettle = create!(Product::factory() {
            name: "Kettle",
            category: &category,
            sale_starts_at: Some(noon),
            sale_ends_at: Some(noon + 48.hours()),
        })
        .await?;
        let toaster = create!(Product::factory() { category: &category }).await?;
        let sell = async |product: &Product, category: i64, starts_at: Timestamp| {
            app.halogen()
                .update::<ProductResource>(
                    &product.slug,
                    FormData::new()
                        .set(Product::name, &product.name)
                        .set(Product::category_id, category)
                        .set(Product::sale_starts_at, Some(starts_at))
                        .set(Product::sale_ends_at, Some(starts_at + 24.hours())),
                )
                .acting_as(&admin)
                .await
        };

        sell(&toaster, category.id, noon + 24.hours())
            .await
            .assert_unprocessable()
            .assert_invalid_messages(&[("sale_starts_at", "Kettle is on sale then.")]);
        assert_eq!(
            Product::find_or_fail(toaster.id).await?.sale_starts_at,
            None
        );

        // After the other sale, in another category, and the sale's own new dates.
        sell(&toaster, category.id, noon + 48.hours())
            .await
            .assert_redirect();
        sell(&kettle, category.id, noon + 12.hours())
            .await
            .assert_redirect();
        let elsewhere = Category::factory().create().await?;
        sell(&toaster, elsewhere.id, noon).await.assert_redirect();
        Ok(())
    }
}

mod test_conflicting_requests {
    //#region resources/lifecycle-hooks/stale-saves-4
    use app::admin::resources::OrderResource;
    use app::models::{Order, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_save_another_save_overtook_writes_nothing(
        app: Application,
    ) -> laravel::Result<()> {
        let olivia = User::factory().create().await?;
        let sam = User::factory().staff().create().await?;
        let order = Order::factory().create().await?;
        let edit = app
            .halogen::<User>()
            .edit_url::<OrderResource>(&order.number);
        let opened = app
            .halogen()
            .edit::<OrderResource>(&order.number)
            .acting_as(&sam)
            .await
            .assert_halogen()
            .resource::<OrderResource>();

        app.halogen()
            .update::<OrderResource>(
                &order.number,
                opened
                    .submitted()
                    .set(Order::notes, Some("Gift wrap".to_owned())),
            )
            .acting_as(&olivia)
            .from(&edit)
            .await
            .assert_redirect_to(&edit);

        app.halogen()
            .update::<OrderResource>(
                &order.number,
                opened
                    .submitted()
                    .set(Order::notes, Some("Leave at the door".to_owned())),
            )
            .acting_as(&sam)
            .from(&edit)
            .follow_redirects()
            .await
            .assert_halogen()
            .flash("conflict.theirs.notes", "Gift wrap");
        assert_eq!(
            Order::find_or_fail(order.id).await?.notes.as_deref(),
            Some("Gift wrap")
        );
        Ok(())
    }
    //#endregion resources/lifecycle-hooks/stale-saves-4
}
