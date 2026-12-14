//! The test samples of docs/rust/users-and-access/mfa.md.

mod test_challenge {
    //#region users-and-access/mfa/6
    use app::admin::resources::OrderResource;
    use app::models::User;
    use halogen::auth::HasEmailAuthentication;
    use halogen::testing::prelude::*;
    use laravel::mail;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn an_emailed_code_logs_the_admin_in(app: Application) -> laravel::Result<()> {
        let mail = mail::fake();
        let mut olivia = User::factory().create().await?;
        olivia.save_email_authentication(true).await?;

        let login = app
            .post("/admin/login")
            .json(json!({ "email": olivia.email, "password": "password" }))
            .await;
        login.assert_redirect_to("/admin/multi-factor-authentication/challenge");
        // The challenge mails the code as it opens.
        app.get("/admin/multi-factor-authentication/challenge")
            .with_cookies_from(&login)
            .await
            .assert_ok();
        app.post("/admin/multi-factor-authentication/challenge")
            .with_cookies_from(&login)
            .json(json!({
                "provider": "email",
                "code": mail.email_authentication_code(&olivia),
            }))
            .await
            .assert_redirect_to("/admin");

        // Requests sent as a user skip the login, so they say the challenge passed.
        app.halogen()
            .index::<OrderResource>()
            .acting_as(&olivia)
            .with_multi_factor_challenge_passed(&olivia)
            .await
            .assert_ok();
        Ok(())
    }
    //#endregion users-and-access/mfa/6
}
