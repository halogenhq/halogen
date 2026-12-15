//! The test samples of docs/rust/users-and-access/password-confirmation.md.

mod test_requirement {
    //#region users-and-access/password-confirmation/3
    use app::models::User;
    use halogen::events::PasswordConfirmed;
    use halogen::testing::assert_security_event;
    use halogen::testing::prelude::*;
    use laravel::event;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_password_confirms_the_logged_in_user(
        app: Application,
    ) -> laravel::Result<()> {
        let events = event::fake();
        let olivia = User::factory().create().await?;

        app.post("/admin/confirm-password")
            .acting_as(&olivia)
            .json(json!({ "password": "password" }))
            .await
            .assert_redirect_to("/admin");

        assert_security_event::<PasswordConfirmed>(&events, |event| {
            event.actor == json!(olivia.id)
        });
        Ok(())
    }
    //#endregion users-and-access/password-confirmation/3
}
