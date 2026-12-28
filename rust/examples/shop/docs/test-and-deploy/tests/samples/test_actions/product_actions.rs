//! Samples for docs/testing/actions-and-accounts.md.

mod fill_form {
    //#region testing/actions-and-accounts/form-action
    use app::admin::actions::UseCustomerCountry;
    use app::admin::resources::OrderResource;
    use app::models::{Customer, Order, User};
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_button_fills_the_customers_country(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let mai = create!(Customer::factory() { country: "Vietnam" }).await?;

        app.halogen()
            .call_form_action::<OrderResource, UseCustomerCountry>(
                FormData::new().set(Order::customer_id, mai.id),
            )
            .acting_as(&staff)
            .await
            .assert_set(Order::shipping_country, "Vietnam");
        Ok(())
    }
    //#endregion testing/actions-and-accounts/form-action
}

mod open_modal {
    //#region testing/actions-and-accounts/modal
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;
    use test_and_deploy::product_actions::{
        ProductResource, Restock, RestockInput, panel,
    };

    /// Shop's `create_with` serves this panel in place of the shop's own. A test of the
    /// app's own panel leaves out `app = ..`, and `#[laravel::test]` serves its app.
    fn with_restock() -> Application {
        app::testing::create_with(panel())
    }

    #[laravel::test(app = with_restock)]
    async fn a_delivery_adds_to_the_stock(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let product = Product::factory().create().await?;
        let products = app.halogen();
        let restock = |quantity| {
            products
                .call_action::<ProductResource, Restock>(
                    &product.slug,
                    RestockInput { quantity },
                )
                .acting_as(&admin)
        };

        let modal = products
            .action_modal::<ProductResource, Restock>(&product.slug)
            .acting_as(&admin)
            .await
            .assert_action_modal();
        assert_eq!(modal.fill.expect("the input")["quantity"], 10);

        restock(0)
            .await
            .assert_unprocessable()
            .assert_invalid(&["quantity"]);
        restock(12).await.assert_redirect();
        let restocked = Product::find_or_fail(product.id).await?;
        assert_eq!(restocked.stock, product.stock + 12);
        Ok(())
    }
    //#endregion testing/actions-and-accounts/modal
}

mod run_queued_action {
    //#region testing/actions-and-accounts/queued-action
    use app::models::{DatabaseNotification, Product, ProductStatus, User};
    use halogen::Notification;
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;
    use laravel::{notification, queue};
    use test_and_deploy::product_actions::{ArchiveSelected, ProductResource, panel};

    /// Shop's `create_with` serves this panel in place of the shop's own. A test of the
    /// app's own panel leaves out `app = ..`, and `#[laravel::test]` serves its app.
    fn with_archive() -> Application {
        app::testing::create_with(panel())
    }

    #[laravel::test(app = with_archive)]
    async fn the_queue_archives_the_products(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let product = Product::factory().create().await?;
        let (queue, notifications) = (queue::fake(), notification::fake());
        let panel = app.halogen();

        panel
            .call_bulk_action::<ProductResource, ArchiveSelected>([&product.slug], ())
            .acting_as(&admin)
            .from(&panel.index_url::<ProductResource>())
            .follow_redirects()
            .await
            .assert_halogen()
            .equals("queuedRuns.0.label", "Archive")
            .missing("queuedRuns.0.notification");
        queue
            .assert_action_queued::<ArchiveSelected>()
            .assert_bulk_batch(1);

        let (jobs, finished) =
            queue.queued_run::<ProductResource, DatabaseNotification, _>();
        for job in jobs {
            app.job(job).await.assert_succeeded();
        }
        app.callback(finished).finally().await?;
        app.job(queue.queued_run_finish::<DatabaseNotification>())
            .await
            .assert_succeeded();

        let archived = Product::find_or_fail(product.id).await?;
        assert_eq!(archived.status, ProductStatus::Archived);
        notifications.assert_database_notification_sent::<Notification>(&admin, |sent| {
            sent.title == "Archive: done for 1"
        });
        Ok(())
    }
    //#endregion testing/actions-and-accounts/queued-action
}
