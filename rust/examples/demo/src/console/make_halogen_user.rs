//! The `make:halogen-user` that `halogen:install` writes for The Forge's `User`.

use halogen::HasOptions;
use halogen::json::{Map, Value, from_value};
use laravel::console::{Choice, Console, command};
use laravel::db;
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
    /// Mark the user's email address as verified.
    #[arg(long)]
    verified: bool,
    /// What the staff member does at the magazine: `admin`, `editor`, `author`, `contributor`,
    /// `moderator` or `viewer`.
    #[arg(long)]
    role: Option<String>,
    /// Create the user even when no panel lets them in.
    #[arg(long)]
    force: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    if !db::default_connection()?.schema().has_table("users").await? {
        console.error("The database has no users table. Run laravel migrate first.");
        return Ok(1);
    }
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
        Some(value) => match from_value::<Role>(Value::from(value.as_str())) {
            Ok(role) => role,
            Err(_) => {
                console.error(format!("The user's role can't be `{value}`."));
                return Ok(1);
            }
        },
        None => {
            let mut options = Role::options();
            let labels = options
                .iter()
                .enumerate()
                .map(|(at, (_, label))| Choice::new(at, label.text()));
            let chosen = console.choice("Role", labels).await?;
            options.swap_remove(chosen).0
        }
    };

    // The panel's access rule may read the user from the database, so it answers before the commit.
    let (user, url) = db::transaction(async |_| {
        let user = create!(User {
            name: &name,
            email: &email,
            password: &password,
            email_verified_at: verified.then(laravel::now),
            role,
        })
        .await?;
        if force {
            return Ok((user, None));
        }
        if let Some(url) = halogen::panel_url_for(&user).await? {
            return Ok((user, Some(url)));
        }
        Err(laravel::Error::msg(
            "No panel lets this user in, so the user wasn't created. A panel's access rule decides, such as \
             `AdminPolicy::view_panel`. Pass what the rule reads, or `--force` to create the user anyway.",
        ))
    })
    .await?;
    // With `--force` the user stays, whatever an access rule fails on.
    let url = match url {
        None => halogen::panel_url_for(&user).await.unwrap_or_default(),
        url => url,
    };
    console.success(match url {
        Some(url) => format!("User {email} created. Log in at {url}"),
        None => format!("User {email} created."),
    });
    Ok(0)
}
