//! The `make:halogen-user` that `halogen:install` writes, with the staff member's role, which The
//! Forge's `User` requires and the installer can't fill.

use halogen::HasOptions;
use halogen::json::{Map, Value};
use laravel::console::{Choice, Console, command};
use laravel::model::create;
use laravel::validation::{DatabaseRules, Rule, Rules, ValidationError};

use crate::models::{Role, User};

/// Create a staff member who logs in to the admin panel.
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
    /// What the staff member does at the magazine: `admin`, `editor`, `author`, `contributor`,
    /// `moderator` or `viewer`.
    #[arg(long)]
    role: Option<String>,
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
        None => console.ask("Email address").required(true).await?,
    };
    let password = match password {
        Some(password) => password,
        None => console.password("Password").required(true).await?,
    };

    // The email rule of the panel's forms, and the application's password rule, which the panel's
    // password reset and profile enforce.
    let input = Map::from_iter([
        ("email".to_owned(), Value::from(email.as_str())),
        ("password".to_owned(), Value::from(password.as_str())),
    ]);
    let rules = Rules::new()
        .field("email", (Rule::required(), Rule::email(), Rule::unique(User::email)))
        .field("password", [Rule::required(), Rule::password()]);
    match rules.validate(&input).await {
        Ok(()) => {}
        Err(ValidationError::Invalid(errors)) => {
            for message in errors.errors().values().flatten() {
                console.error(message);
            }
            return Ok(1);
        }
        Err(ValidationError::Failed(error)) => return Err(error),
    }
    let role = match role {
        Some(role) => match serde_json::from_value::<Role>(role.clone().into()) {
            Ok(role) => role,
            Err(_) => {
                console.error(format!("There's no role `{role}`."));
                return Ok(1);
            }
        },
        None => {
            let roles = Role::options()
                .into_iter()
                .map(|(role, label)| Choice::new(role, label.text()));
            console.choice("Role", roles).await?
        }
    };

    create!(User {
        name: &name,
        email: &email,
        password: &password,
        email_verified_at: verified.then(laravel::now),
        role,
    })
    .await?;
    console.success(format!("Created {email}."));
    Ok(0)
}
