//! The application's own `make:halogen-user` command and its admin policy.

use super::USER_MODEL;
use crate::console::model::{Kind, Model};
use crate::console::stub::MANAGED;

/// The columns of `User` that `make:halogen-user` fills in.
const USER_COLUMNS: [&str; 4] = ["name", "email", "password", "email_verified_at"];

/// The source of `make:halogen-user` for `user`, or why there's none.
pub(super) fn user_command(user: &Model) -> Result<String, String> {
    let has = |name: &str, kind: Kind| user.fields.iter().any(|f| f.name == name && f.kind == kind);
    if !has("email", Kind::Text) || !has("password", Kind::PasswordHash) {
        return Err(format!(
            "`User` in {USER_MODEL} has no `email: String` or no `password: PasswordHash` to log in with."
        ));
    }
    let (name, verified) = (has("name", Kind::Text), has("email_verified_at", Kind::Timestamp));
    let mut out = String::from(
        "use halogen::json::{Map, Value};
use laravel::console::{Console, command};
use laravel::model::create;
use laravel::validation::{DatabaseRules, Rule, Rules, ValidationError};

use crate::models::User;

/// Create a user who logs in to the admin panel.
#[command(\"make:halogen-user\")]
pub async fn make_halogen_user(
",
    );
    if name {
        out += "    /// The user's name.\n    #[arg(long)]\n    name: Option<String>,\n";
    }
    out += "    /// The email address that the user logs in with.
    #[arg(long)]
    email: Option<String>,
    /// The user's password. Without it, the command asks for it and hides what you type.
    #[arg(long)]
    password: Option<String>,
";
    if verified {
        out += "    /// Mark the user's email address as verified.\n    #[arg(long)]\n    verified: bool,\n";
    }
    out += "    console: &mut Console,
) -> laravel::Result<u8> {
";
    if name {
        out += "    let name = match name {
        Some(name) => name,
        None => console.ask(\"Name\").required(true).await?,
    };
";
    }
    out += "    let email = match email {
        Some(email) => email,
        None => console.ask(\"Email address\").required(true).await?,
    };
    let password = match password {
        Some(password) => password,
        None => console.password(\"Password\").required(true).await?,
    };

    // The email rule of the panel's forms, and the application's password rule, which the panel's
    // password reset and profile enforce.
    let input = Map::from_iter([
        (\"email\".to_owned(), Value::from(email.as_str())),
        (\"password\".to_owned(), Value::from(password.as_str())),
    ]);
    let rules = Rules::new()
        .field(\"email\", (Rule::required(), Rule::email(), Rule::unique(User::email)))
        .field(\"password\", [Rule::required(), Rule::password()]);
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

    create!(User {
";
    if name {
        out += "        name: &name,\n";
    }
    out += "        email: &email,\n        password: &password,\n";
    if verified {
        out += "        email_verified_at: verified.then(laravel::now),\n";
    }
    out += "    })
    .await?;
    console.success(format!(\"Created {email}.\"));
    Ok(0)
}
";
    Ok(out)
}

/// The required columns of `user` that `make:halogen-user` leaves unset, which a `create!` can't
/// leave out.
pub(super) fn unset_columns(user: &Model) -> Vec<&str> {
    user.fields
        .iter()
        .filter(|f| !f.nullable && !f.has_default && f.relation.is_none())
        .map(|f| f.name.as_str())
        .filter(|name| !MANAGED.contains(name) && !USER_COLUMNS.contains(name))
        .collect()
}

pub(super) fn admin_policy(verified: bool) -> String {
    let (doc, method) = match verified {
        true => (
            "Lets users with a verified email address into the panel, in local development and in tests only.\n\
             /// Replace it with your own rule, such as an `is_admin` column.",
            "pub fn view_panel(user: &User) -> bool {\n        \
             matches!(laravel::config().app.env, Environment::Local | Environment::Testing)\n            \
             && user.email_verified_at.is_some()\n    }",
        ),
        false => (
            "Lets every user into the panel, in local development and in tests only. Replace it with your own\n\
             /// rule, such as an `is_admin` column.",
            "pub fn view_panel(_user: &User) -> bool {\n        \
             matches!(laravel::config().app.env, Environment::Local | Environment::Testing)\n    }",
        ),
    };
    format!(
        "use laravel::auth::policy;
use laravel::config::app::Environment;

use crate::models::User;

pub struct AdminPolicy;

/// {doc}
#[policy]
impl AdminPolicy {{
    {method}
}}
"
    )
}
