//! The test samples of docs/rust/forms/select.md.

mod testing {
    //#region forms/select/25
    use app::docs::forms::select::usage::CustomerResource;
    use app::models::{Customer, User};
    use app::policies::AdminPolicy;
    use halogen::Panel;
    use halogen::testing::prelude::*;
    use halogen_react::React;
    use laravel::testing::prelude::*;

    /// The shop's panel with the page's customers, whose country is one of five.
    /// Shop's `create_with` serves this panel in place of the shop's own. A test of the
    /// app's own panel leaves out `app = ..`, and `#[laravel::test]` serves its app.
    fn with_country_select() -> Application {
        let panel = Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<CustomerResource>();
        app::testing::create_with(panel)
    }

    #[laravel::test(app = with_country_select)]
    async fn an_unshipped_country_is_refused(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let input = FormData::new()
            .set(Customer::name, "Ada Lovelace")
            .set(Customer::email, "ada@example.com")
            .set(Customer::country, "Atlantis");

        app.halogen()
            .store::<CustomerResource>(input)
            .acting_as(&staff)
            .submitted_from(&app.halogen().create_url::<CustomerResource>())
            .await
            .assert_redirect_back_with_errors(&["country"]);
        app.assert_database_missing("customers", json!({ "email": "ada@example.com" }))
            .await;
        Ok(())
    }
    //#endregion forms/select/25
}
