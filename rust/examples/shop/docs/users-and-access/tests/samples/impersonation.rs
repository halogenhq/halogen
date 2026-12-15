//! The test samples of docs/rust/users-and-access/impersonation.md.

mod test_restoration_denied_targets {
    //#region users-and-access/impersonation/4
    use app::admin::resources::OrderResource;
    use app::models::User;
    use halogen::events::ImpersonationStopped;
    use halogen::testing::assert_security_event;
    use halogen::testing::prelude::*;
    use laravel::event;
    use laravel::testing::prelude::*;

    /// The shop's panel, where an admin may act as a colleague.
    /// Shop's `create_with` serves this panel in place of the shop's own. A test of the
    /// app's own panel leaves out `app = ..`, and `#[laravel::test]` serves its app.
    fn with_impersonation() -> Application {
        app::testing::create_with(app::admin::panel().impersonation())
    }

    #[laravel::test(app = with_impersonation)]
    async fn an_admin_stops_acting_as_a_colleague(
        app: Application,
    ) -> laravel::Result<()> {
        let events = event::fake();
        let (olivia, sam) = (
            User::factory().create().await?,
            User::factory().staff().create().await?,
        );

        app.halogen()
            .index::<OrderResource>()
            .acting_as(&sam)
            .impersonated_by(&olivia)
            .await
            .assert_ok();

        app.delete("/admin/impersonation")
            .acting_as(&sam)
            .impersonated_by(&olivia)
            .await
            .assert_redirect_to("/admin")
            .assert_not_impersonating();
        assert_security_event::<ImpersonationStopped>(&events, |event| {
            event.actor == json!(olivia.id) && event.impersonated == json!(sam.id)
        });
        Ok(())
    }
    //#endregion users-and-access/impersonation/4
}
