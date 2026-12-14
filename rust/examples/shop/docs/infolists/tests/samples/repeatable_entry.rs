//! The test samples of docs/rust/infolists/repeatable-entry.md.

mod testing {
    //#region infolists/repeatable-entry/10
    use app::admin::resources::CustomerResource;
    use app::models::{Address, Customer, User};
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
        let customer = create!(Customer::factory() {
            addresses: Some(Json(vec![home])),
        })
        .await?;

        app.halogen()
            .show::<CustomerResource>(customer.id)
            .acting_as(&admin)
            .await
            .assert_halogen()
            .equals("record.addresses.0.values.city", "Austin")
            .missing("record.addresses.0.values.postal_code");
        Ok(())
    }
    //#endregion infolists/repeatable-entry/10
}
