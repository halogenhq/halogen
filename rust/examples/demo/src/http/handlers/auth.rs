use laravel::auth::Auth;
use laravel::auth::events::LoginThrottled;
use laravel::event::{Event, listener};
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::session::Session;
use laravel::view::{View, view};

use crate::http::handlers::welcome;
use crate::jobs::WarnOfGuesses;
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

/// Logs a writer in, five attempts a minute for one address from one IP, and takes them back to the page they asked
/// for, such as the portal. The staff panel, which the same login opens, counts from it.
pub async fn login(auth: Auth<User>, session: Session, login: Valid<Login>) -> laravel::Result<Redirect> {
    let user = auth
        .attempt(&login.email, &login.password)
        .remember(login.remember)
        .throttle(Limit::per_minute(5))
        .await?;
    halogen::accounts::record_login(&session, &user)?;

    Ok(Redirect::intended(welcome::show, ()))
}

/// Hears of each login that the website or a panel holds off after too many wrong passwords, and queues a warning to
/// the address, at most one an hour.
#[listener]
pub async fn watch_for_guesses(event: Event<LoginThrottled>) -> laravel::Result<()> {
    let login = event.login.to_lowercase();
    if rate_limit::attempt(&format!("guesses:{login}"), Limit::per_hour(1))
        .await?
        .is_ok()
    {
        // The job looks the address up, so the response takes as long for one that nobody has.
        WarnOfGuesses { login, ip: event.ip }.dispatch().await?;
    }
    Ok(())
}
