//! The test samples of docs/users-and-access/registration.md.

mod test_registration {
    //#region users-and-access/registration/5
    use app::models::User;
    use halogen_react::React;
    use laravel::testing::prelude::*;
    use users_and_access::registration::collect_additional_requirements::RegisterPage;
    use users_and_access::registration::register_page_verification_gate::with_registration;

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

mod register_applications_verification_handler {
    //#region users-and-access/registration/email-verification-3
    use laravel::auth::EmailVerification;
    use laravel::http::middleware::Throttle;
    use laravel::prelude::*;

    use crate::models::User;

    pub fn routes(route: &mut Router) {
        route.get("/", home);
        route
            .get("/verify-email/{id}/{hash}", verify)
            .middleware(Throttle::per_minute(6));
    }

    /// The shop's address leads to the panel.
    pub async fn home() -> Redirect {
        Redirect::to("/admin")
    }

    #[laravel::auth::page(verify_email)]
    pub async fn verify(
        verification: EmailVerification<User>,
    ) -> laravel::Result<Redirect> {
        verification.verify().await?;

        Ok(Redirect::intended(home, ()))
    }
    //#endregion users-and-access/registration/email-verification-3
}
