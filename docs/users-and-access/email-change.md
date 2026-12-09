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

Keep a user's email address as it is until the new one proves to be theirs, and give the old address a way to undo a change it didn't ask for.

Before you start: the change starts from the user's [profile](profile.md).

Password resets and email codes go to this address. Require the current password before requesting a change, as the profile below does. Verification proves control of the replacement address; the notice lets the owner of the old address block or reverse the change.

## Turn it on

`email_change_verification()` turns the flow on. The user model derives `MustVerifyEmail` and converts into a mail `Address`, as for [email verification](auth-pages.md#verify-email-addresses), and implements `HasEmailChangeVerification`:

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

`change_email` writes the verified address. A unique index on the column refuses an address that another user took meanwhile. `find_for_email_change` reads the user again for the old address's link, which works without a login.

## Ask for the change from the profile

The profile's `submit` calls `halogen::auth::request_email_change` in place of writing the address. Use this submit function with the [profile form](profile.md#generate-the-profile). Its `current_password()` field rule checks a supplied password before submission. The submit function requires that field for an email change and checks uniqueness:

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

`request_email_change` then:

1. mails the new address a link that makes it the user's address, verified. It works once, for 60 minutes, for the logged-in user it was sent to;
2. mails the old address a notice with a link that puts it back, which works for a day, even without a login;
3. shows a toast that says where the link went: "We've emailed a link to ana@example.com. Your address changes once you open it."

The address stays unchanged until the verification link opens. The signed links carry the addresses and user key; there is no pending database row. Each user may request two changes a minute. A third request gets `429` with a toast.

Both emails go through the queue, so a [worker](../production/workers.md) must run. A failure to queue either email propagates to the request.

Without `email_change_verification()` on the panel, `request_email_change` fails with: "`request_email_change` needs the panel's `email_change_verification()`".

## What each link does

Both links require a valid signature and allow 6 openings a minute per IP and per user. An expired signature is refused before the handler runs.

- **The new address's link** makes the address the user's, verified, and leads home with "Your email address is now ana@example.com." It is among the logged-in routes: opened by another user, it is a `403`. Opened twice, or after the old address blocked it, it leads home with "This link is invalid or has expired."
- **The old address's link** puts the old address back when the change went through, and blocks the new address's link when it hasn't, then leads to the login page with "The email address olivia@example.com is kept." It works without a login, as after a stolen session.

Asking, verifying and reverting dispatch `EmailChangeRequested`, `EmailChanged` and `EmailChangeReverted`, which carry the user's key, and the last two the client's address. `EmailChangeReverted` logs at `warn`, since the owner of the old address didn't want the change. [Events](../reference/events.md) lists their fields.

## Test the change

`EmailChangeLinks` reads both links from `mail::fake()`:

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

`mail.email_change_revert_url(&user)` reads the old address's link the same way.

## See also

- How-to: [Profile and account page](profile.md)
- Reference: [Events](../reference/events.md)
- Testing: [Test account flows](../testing/accounts.md)
