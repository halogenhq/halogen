//! Samples for docs/testing/resources.md.

mod read_exports_rows {
    //#region test-and-deploy/test-resources/exports-and-imports-1
    use app::admin::resources::OrderResource;
    use app::models::{Order, OrderStatus, User};
    use halogen::testing::ExportChoice;
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_pending_orders_export_alone(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let pending = Order::factory().create().await?;
        let shipped = create!(Order::factory() { status: OrderStatus::Shipped }).await?;
        let panel = app.halogen();

        let rows = panel
            .clone()
            // The seed's orders wait on the tab too, so the search keeps this one.
            .query([("tab", "pending"), ("search", pending.number.as_str())])
            .export_rows::<OrderResource>(&staff)
            .await?;
        assert_eq!(rows.len(), 2, "the header and one order");
        assert!(
            rows[1]
                .iter()
                .any(|cell| cell == &format!("#{}", pending.number))
        );

        let choice = ExportChoice::new()
            .columns(["number"])
            .keys([shipped.number.as_str()]);
        let rows = panel
            .export_rows_with::<OrderResource>(&staff, choice)
            .await?;
        assert_eq!(rows[1], [format!("#{}", shipped.number)]);
        Ok(())
    }
    //#endregion test-and-deploy/test-resources/exports-and-imports-1
}

mod write_imports_row {
    //#region test-and-deploy/test-resources/exports-and-imports-2
    use app::admin::resources::CustomerResource;
    use app::models::{Customer, User};
    use halogen::testing::prelude::*;
    use halogen::testing::{ImportMapping, ImportOutcome};
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_sign_up_sheet_adds_its_customers(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let panel = app.halogen();
        let mapping = || ImportMapping::new().column(Customer::name, "Full name");

        let added = panel
            .import_row::<CustomerResource>(
                &staff,
                [
                    ("Full name", "Mai Pham"),
                    ("Email", "mai@example.com"),
                    ("Country", "Vietnam"),
                ],
                mapping(),
            )
            .await?;
        assert_eq!(added, ImportOutcome::Imported);

        let refused = panel
            .import_row::<CustomerResource>(
                &staff,
                [
                    ("Full name", "Sam Rivera"),
                    ("Email", "not an address"),
                    ("Country", "Canada"),
                ],
                mapping(),
            )
            .await?;
        assert_eq!(
            refused,
            ImportOutcome::Failed(
                "The email field must be a valid email address.".into()
            )
        );
        Ok(())
    }
    //#endregion test-and-deploy/test-resources/exports-and-imports-2
}

mod send_file_import_dialog {
    //#region test-and-deploy/test-resources/exports-and-imports-3
    use app::admin::resources::CustomerResource;
    use app::models::{Customer, User};
    use halogen::testing::ImportMapping;
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_sign_up_sheet_is_imported(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let sheet = "Full name,Email,Country\nMai Pham,mai@example.com,Vietnam\n";

        app.halogen()
            .import::<CustomerResource>(
                sheet,
                ImportMapping::new().column(Customer::name, "Full name"),
            )
            .acting_as(&staff)
            .from("/admin/customers")
            .follow_redirects()
            .await
            .assert_halogen()
            .equals("queuedRuns.0.notification.title", "Import finished");
        let mai = Customer::query()
            .filter(Customer::email.eq("mai@example.com"))
            .first()
            .await?
            .expect("Mai is imported");
        assert_eq!(mai.country, "Vietnam");
        Ok(())
    }
    //#endregion test-and-deploy/test-resources/exports-and-imports-3
}
