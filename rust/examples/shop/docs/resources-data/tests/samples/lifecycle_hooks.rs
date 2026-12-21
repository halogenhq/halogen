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
