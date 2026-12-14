//! The test samples of docs/rust/users-and-access/email-verification.md.

mod register_applications_verification_handler {
    //#region users-and-access/email-verification/3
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
    //#endregion users-and-access/email-verification/3
}
