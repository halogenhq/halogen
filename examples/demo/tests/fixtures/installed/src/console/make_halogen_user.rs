use laravel::console::{Console, command};
use laravel::model::create;

use crate::models::User;

/// Create a user who logs in to the admin panel.
#[command("make:halogen-user")]
pub async fn make_halogen_user(
    /// The user's name.
    #[arg(long)]
    name: Option<String>,
    /// The email address that the user logs in with.
    #[arg(long)]
    email: Option<String>,
    /// The user's password. Without it, the command asks for it and hides what you type.
    #[arg(long)]
    password: Option<String>,
    /// Mark the user's email address as verified.
    #[arg(long)]
    verified: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let name = match name {
        Some(name) => name,
        None => console.ask("Name").required(true).await?,
    };
    let email = match email {
        Some(email) => email,
        None => {
            console
                .ask("Email address")
                .required(true)
                .validate(|email: &String| is_email(email))
                .await?
        }
    };
    if let Err(message) = is_email(&email) {
        console.error(message);
        return Ok(1);
    }
    if User::query()
        .filter(User::email.eq(&email))
        .exists()
        .await?
    {
        console.error(format!(
            "A user with the email address {email} already exists."
        ));
        return Ok(1);
    }
    let password = match password {
        Some(password) => password,
        None => console.password("Password").required(true).await?,
    };

    create!(User {
        name: &name,
        email: &email,
        password: &password,
        email_verified_at: verified.then(laravel::now),
    })
    .await?;
    console.success(format!("Created {email}."));
    Ok(0)
}

fn is_email(email: &str) -> Result<(), &'static str> {
    match email.contains('@') {
        true => Ok(()),
        false => Err("Enter an email address."),
    }
}
