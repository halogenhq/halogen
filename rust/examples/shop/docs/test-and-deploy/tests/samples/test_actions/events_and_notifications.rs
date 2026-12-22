//! Samples for docs/testing/actions-and-accounts.md.

mod assert_write_event {
    //#region test-and-deploy/test-actions/events-and-notifications-1
    use app::admin::actions::MarkAsShipped;
    use app::admin::resources::{CustomerResource, OrderResource};
    use app::models::{Customer, Order, User};
    use halogen::events::{ActionRan, RecordUpdated};
    use halogen::testing::assert_write_event;
    use halogen::testing::prelude::*;
    use laravel::event;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_move_and_a_shipment_leave_their_events(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let customer = Customer::factory().create().await?;
        let order = Order::factory().create().await?;

        let edit = app
            .halogen()
            .edit::<CustomerResource>(customer.id)
            .acting_as(&staff)
            .await
            .assert_halogen()
            .resource::<CustomerResource>();
        let events = event::fake();
        app.halogen()
            .update::<CustomerResource>(
                customer.id,
                edit.submitted().set(Customer::country, "Japan"),
            )
            .acting_as(&staff)
            .await
            .assert_redirect();
        assert_write_event::<RecordUpdated>(&events, |event| {
            event.actor == json!(staff.id)
                && event
                    .change("country")
                    .is_some_and(|change| change.new == "Japan")
        });

        app.halogen()
            .call_action::<OrderResource, MarkAsShipped>(&order.number, ())
            .acting_as(&staff)
            .await
            .assert_redirect();
        assert_write_event::<ActionRan>(&events, |event| {
            event.actor == json!(staff.id)
                && event.resource == "orders"
                && event
                    .change("status")
                    .is_some_and(|change| change.new == "shipped")
        });
        Ok(())
    }
    //#endregion test-and-deploy/test-actions/events-and-notifications-1
}

mod assert_security_event {
    //#region test-and-deploy/test-actions/events-and-notifications-2
    use app::models::User;
    use halogen::events::LoginFailed;
    use halogen::testing::assert_security_event;
    use laravel::event;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_wrong_password_is_on_the_trail(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;

        let events = event::fake();
        app.post("/admin/login")
            .json(json!({ "email": staff.email, "password": "wrong" }))
            .await
            .assert_unprocessable();
        assert_security_event::<LoginFailed>(&events, |event| event.login == staff.email);
        Ok(())
    }
    //#endregion test-and-deploy/test-actions/events-and-notifications-2
}
