---
title: Verify email changes
description: Verify a replacement email address before saving it, and let the old address reverse or block the change.
type: how-to
related:
  - users-and-access/profile
  - users-and-access/auth-pages
  - reference/events
  - testing/accounts
prerequisites:
  - users-and-access/profile
filament: emailChangeVerification
---

Verify a replacement email address before saving it, with a separate link that lets the old address block or reverse the change.

Before you start: add a [profile](profile.md) that requires the current password for email changes. This address receives password resets and emailed authentication codes.

## Enable verified email changes

Register `email_change_verification()` on the panel:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;

use crate::admin::pages::ProfilePage;
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .email_change_verification()
        .profile::<ProfilePage>()
}
# fn main() {}
```

The user model needs `MustVerifyEmail`, conversion into a mail `Address`, and `HasEmailChangeVerification`. The first two requirements are shared with [email verification](auth-pages.md#verify-email-addresses). Implement the change trait on your model:

```rust,standalone_crate {title="src/models/user.rs"}
# use app::*;
use halogen::auth::HasEmailChangeVerification;
use laravel::auth::{Authenticatable, MustVerifyEmail, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::model;
use laravel::time::Timestamp;

#[model]
#[derive(Authenticatable, MustVerifyEmail)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
}

/// A new address replaces the old one only once its owner opens the link mailed to it.
impl HasEmailChangeVerification for User {
    async fn change_email(&mut self, email: &str) -> laravel::Result<()> {
        self.update()
            .email(email)
            .email_verified_at(laravel::now())
            .await
    }

    async fn find_for_email_change(id: i64) -> laravel::Result<Option<Self>> {
        User::find(id).await
    }
}
# fn main() {}
```

`change_email` saves the verified address. Keep a unique index on that column to reject an address taken by a concurrent change. `find_for_email_change` retrieves the user for the old address's link, which accepts guests.

## Request the change from the profile

Call `halogen::auth::request_email_change` instead of writing the email column. Use this submit function with the [profile form](profile.md#generate-the-profile):

```rust,standalone_crate {title="src/admin/pages/profile.rs"}
# use app::*;
use halogen::ActionResult;
use halogen::json::{Map, Value};
use laravel::validation::{DatabaseRules, Rule, Rules};

use crate::admin::pages::Profile;
use crate::models::User;

async fn submit(user: &User, profile: Profile) -> laravel::Result<ActionResult> {
    if profile.email != user.email {
        let input = Map::from_iter([
            (
                "current_password".to_owned(),
                Value::from(profile.current_password),
            ),
            ("email".to_owned(), Value::from(profile.email.as_str())),
        ]);
        Rules::new()
            .field("current_password", [Rule::required()])
            .field("email", [Rule::unique(User::email).ignore(user.id)])
            .validate(&input)
            .await?;
        halogen::auth::request_email_change(user, &profile.email).await?;
    }

    user.clone().update().name(profile.name).await?;
    Ok(ActionResult::success("Profile saved."))
}
# fn main() {}
```

The form's `current_password()` rule checks the password when supplied. This submit method requires it for an email change and checks that the replacement address is free. It saves the name independently of verification.

`request_email_change` queues a verification email to the replacement address and a notice to the stored address. The verification link lasts 60 minutes; the notice's reversal link lasts 24 hours. The stored address stays intact while verification is pending. The success toast identifies the destination.

Each user can request 2 changes a minute. Further requests return `429` with a toast. Both emails require a [queue worker](../production/workers.md), and failure to queue either propagates to the request. Calling the helper without enabling the feature fails with "`request_email_change` needs the panel's `email_change_verification()`".

## Follow or reverse the change

The signed links carry the user key and both addresses rather than using a pending database row. Both routes allow 6 openings a minute per IP and per user. Signature validation rejects expired links before the handler runs.

The verification link requires the intended user to be logged in. Another user receives `403`. While the stored address still matches the original and the change is not blocked, opening the link saves the replacement as verified and redirects home. Reusing it or opening a blocked link redirects home with "This link is invalid or has expired."

The reversal link requires no login. If verification has completed, it restores the original address; if verification is pending, it blocks that change. It redirects to login with a toast naming the address kept. This lets the owner recover even without access to the active session.

Requesting, verifying and reversing dispatch `EmailChangeRequested`, `EmailChanged` and `EmailChangeReverted`. Each carries the user key; the last two also carry the client IP. Reversal logs at `warn`. [Events](../reference/events.md) lists the payloads.

## Test verification

Use `EmailChangeLinks` with `mail::fake()` to retrieve the mailed URLs:

```rust,no_run,test_harness {title="tests/profile.rs"}
use app::admin::pages::{Profile, ProfilePage};
use app::models::User;
use halogen::events::EmailChanged;
use halogen::testing::assert_security_event;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use laravel::{event, mail};

#[laravel::test]
async fn a_new_address_waits_for_its_link(app: Application) -> laravel::Result<()> {
    let (mail, events) = (mail::fake(), event::fake());
    let olivia = User::factory().create().await?;

    let input = FormData::new()
        .set(Profile::name, olivia.name.clone())
        .set(Profile::email, "olivia@shop.test")
        .set(Profile::current_password, Some("password".to_owned()));
    app.halogen()
        .submit::<ProfilePage>(input)
        .acting_as(&olivia)
        .await
        .assert_redirect();
    assert_ne!(
        User::find_or_fail(olivia.id).await?.email,
        "olivia@shop.test"
    );

    let link = mail.email_change_verification_url("olivia@shop.test");
    app.get(link.as_str())
        .acting_as(&olivia)
        .await
        .assert_redirect_to("/admin");
    assert_eq!(
        User::find_or_fail(olivia.id).await?.email,
        "olivia@shop.test"
    );
    assert_security_event::<EmailChanged>(&events, |event| {
        event.actor == json!(olivia.id)
    });
    Ok(())
}
```

`mail.email_change_verification_url(email)` reads the verification link. `mail.email_change_revert_url(&user)` reads the reversal link for tests of both pending and completed changes.

## See also

- Reference: [Events](../reference/events.md)
- Testing: [Test account flows](../testing/accounts.md)
- How-to: [Login, password reset and email verification](auth-pages.md)
