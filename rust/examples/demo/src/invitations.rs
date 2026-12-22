//! How a new member of staff joins the panel: an account with a password that nobody knows, a place
//! on the staff of the title that invites them, and a mail that invites them to set their own.
//! Staff's Create page and the Settings page's `InviteStaff` both invite through it, so a colleague
//! set up either way starts the same.

use halogen::HasLabel;
use laravel::db;
use laravel::lang;
use laravel::mail::{self, Message};
use laravel::model::create;
use laravel::url;

use crate::models::{Publication, Role, User};

/// Opens the account of `name`, at `email`, who joins the request's title as `role`, and queues the
/// mail that invites them to set their password through the panel's password reset, after which they
/// log in to that title. Their email stays unverified until then.
///
/// The account and its invitation go together: when the mail can't go out, such as to a name that
/// can't head an email, the account is rolled back with it.
pub async fn invite(name: &str, email: &str, role: Role) -> laravel::Result<User> {
    let publication = halogen::tenancy::key::<Publication>()?;
    // Built off a debug build's stack: an action runs the invitation deep in the panel's request, and the new member's
    // roles open transactions inside this one.
    halogen::macro_support::boxed(|| {
        db::transaction(async |_| {
            // Nobody knows this password: the invitee sets their own through the reset link.
            let staff = create!(User {
                name,
                email: email.trim().to_lowercase(),
                password: laravel::str::random(40),
                role,
            })
            .await?;
            staff.publications().attach(publication).await?;
            let link = url::to("/admin/forgot-password");
            // The colleague reads no language yet, so the mail is in the inviter's.
            let message = Message::new()
                .subject(lang::get!("You're invited to The Forge's panel"))
                .text(lang::get!(
                    "Hi :name,\n\nYou join The Forge's staff as :role. Set your password at :link with this \
                     address, then log in.",
                    name = staff.name,
                    role = staff.role.label(),
                    link = link
                ));
            mail::to(&staff).queue(message).await?;
            Ok(staff)
        })
    })
    .await
}
