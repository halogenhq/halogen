//! The test samples of docs/rust/users-and-access/registration.md.

mod test_registration {
    //#region users-and-access/registration/5
    use app::docs::users_and_access::registration::collect_additional_requirements::RegisterPage;
    use app::docs::users_and_access::registration::register_page_verification_gate::with_registration;
    use app::models::User;
    use halogen_react::React;
    use laravel::testing::prelude::*;

    /// The shop's team with the page's sign-up, which asks for the rules and verifies the
    /// address.
    /// Shop's `create_with` serves this panel in place of the shop's own. A test of the
    /// app's own panel leaves out `app = ..`, and `#[laravel::test]` serves its app.
    fn with_sign_up() -> Application {
        app::testing::create_with(with_registration::<RegisterPage>().renderer::<React>())
    }

    #[laravel::test(app = with_sign_up)]
    async fn a_colleague_signs_up_with_an_unverified_address(
        app: Application,
    ) -> laravel::Result<()> {
        app.post("/admin/register")
            .json(json!({
                "name": "Ana Lima",
                "email": "ana@example.com",
                "password": "correct horse battery staple",
                "password_confirmation": "correct horse battery staple",
                "accepts_rules": true,
            }))
            .await
            .assert_redirect_to("/admin/verify-email");

        let ana = User::query()
            .filter(User::email.eq("ana@example.com"))
            .first()
            .await?;
        assert!(ana.is_some_and(|ana| ana.email_verified_at.is_none()));
        Ok(())
    }
    //#endregion users-and-access/registration/5
}
