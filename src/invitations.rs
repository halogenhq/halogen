//! How a new member of staff joins the panel: an account with a password that nobody knows, and a
//! mail that invites them to set their own. Staff's Create page and the Settings page's
//! `InviteStaff` both invite through it, so a colleague set up either way starts the same.

use halogen::HasLabel;
use laravel::db;
use laravel::mail::{self, Message};
use laravel::model::create;
use laravel::url;

use crate::models::{Role, User};

/// Opens the account of `name`, at `email`, who joins as `role`, and queues the mail that invites
/// them to set their password through the panel's password reset, after which they log in. Their
/// email stays unverified until then.
///
/// The account and its invitation go together: when the mail can't go out, such as to a name that
/// can't head an email, the account is rolled back with it.
pub async fn invite(name: &str, email: &str, role: Role) -> laravel::Result<User> {
    db::transaction(async |_| {
        // Nobody knows this password: the invitee sets their own through the reset link.
        let staff = create!(User {
            name,
            email: email.trim().to_lowercase(),
            password: laravel::str::random(40),
            role,
        })
        .await?;
        let link = url::to("/admin/forgot-password");
        let message = Message::new()
            .subject("You're invited to The Forge's panel")
            .text(format!(
                "Hi {},\n\nYou join The Forge as {}. Set your password at {link} with this address, then log in.",
                staff.name,
                staff.role.label().to_lowercase(),
            ));
        mail::to(&staff).queue(message).await?;
        Ok(staff)
    })
    .await
}
