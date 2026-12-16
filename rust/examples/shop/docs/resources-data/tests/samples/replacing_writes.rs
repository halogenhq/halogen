//! The tests of docs/rust/resources/replacing-writes.md, which no page includes.

use app::models::{Customer, User};
use app::policies::AdminPolicy;
use halogen::Panel;
use halogen::action::DeleteAction;
use halogen::testing::prelude::*;
use halogen_react::React;
use laravel::testing::prelude::*;
use resources_data::replacing_writes::replace_one_actions_write::CustomerResource;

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
