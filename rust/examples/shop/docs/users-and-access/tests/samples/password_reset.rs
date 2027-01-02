//! The command of docs/users/password-reset.md, which Laravel Rust discovers.

//#region users-and-access/password-reset/set-password
use laravel::console::{Console, command};
use laravel::model::update;

use crate::models::User;

/// Set the password of a user who can't sign in.
#[command("user:password")]
pub async fn set_password(
    /// The email address of the user.
    email: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let mut user = User::query()
        .filter(User::email.eq(&email))
        .first_or_fail()
        .await?;
    let password = console.password("New password").required(true).await?;
    update!(user {
        password: &password
    })
    .await?;
    console.success(format!("{email} may sign in with the new password."));
    Ok(())
}
//#endregion users-and-access/password-reset/set-password

mod password_command {
    use app::models::User;
    use laravel::hash;
    use laravel::testing::prelude::*;

    // The app finds the commands of its own crate by itself, and this one is the sample's.
    fn with_the_command() -> Application {
        app::testing::configure(app::configure())
            .with_commands(|commands, _| {
                commands.discover(env!("CARGO_CRATE_NAME"));
            })
            .create()
    }

    #[laravel::test(app = with_the_command)]
    async fn a_password_is_set_from_the_server(app: Application) -> laravel::Result<()> {
        let sam = User::factory().staff().create().await?;
        app.command_args(["user:password", sam.email.as_str()])
            .expects_password("New password", "replacement-password")
            .await
            .assert_successful();
        let sam = User::find_or_fail(sam.id).await?;
        assert!(hash::check("replacement-password", &sam.password).await);
        Ok(())
    }
}
