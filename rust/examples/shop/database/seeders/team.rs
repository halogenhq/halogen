//#region getting-started/tutorial/set-up-9
use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Role, User};

/// The shop's team: an admin and one of the staff, who both log in with the password
/// `password`.
const TEAM: [(&str, &str, Role); 2] = [
    ("Olivia Martin", "admin@example.com", Role::Admin),
    ("Sam Rivera", "staff@example.com", Role::Staff),
];

#[seeder]
pub async fn team() -> laravel::Result<()> {
    for (name, email, role) in TEAM {
        create!(User {
            name,
            email,
            email_verified_at: laravel::now(),
            password: "password",
            role,
        })
        .await?;
    }

    Ok(())
}
//#endregion getting-started/tutorial/set-up-9
