use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;
use laravel::view::{View, view};

use crate::http::handlers::welcome;
use crate::models::User;

/// The magazine's login page, where the contributors' portal sends its guests, since the portal has no login page
/// of its own. It links new freelance writers to the portal's sign-up.
#[laravel::auth::page(login)]
pub async fn show_login() -> View {
    view("auth.login", ())
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

/// Logs a writer in, five failed attempts a minute for one address from one IP, and takes them back to the page
/// they asked for, such as the portal.
pub async fn login(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email, login.request().ip());
    rate_limit::check(&key, limit).await??;
    if let Err(error) = auth
        .attempt(&login.email, &login.password)
        .remember(login.remember)
        .await
    {
        rate_limit::hit(&key, limit).await?;
        return Err(error);
    }
    rate_limit::clear(&key).await?;

    Ok(Redirect::intended(welcome::show, ()))
}
