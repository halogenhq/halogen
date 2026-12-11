---
title: "Verify email changes"
description: Verify a replacement address before storing it and let the original address block or reverse the change.
type: how-to
related:
  - users-and-access/profile
  - users-and-access/login
  - reference/events
  - testing/accounts
prerequisites:
  - users-and-access/profile
filament: emailChangeVerification
---

Keep the stored email usable until its replacement is verified. Start with a [profile](profile.md) that requires the current password before requesting an address change.

## Enable the flow and model contract

Register the feature:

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

The user supplies mail addressing, verification and persistence through `HasEmailChangeVerification`:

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

`change_email` saves a verified address; `find_for_email_change` retrieves the user for an original-address link that can be opened as a guest. Keep the email's database unique index for concurrent changes.

## Request verification from the profile

Use `request_email_change` instead of updating email directly:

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

The form validates a supplied current password, and submit requires it when changing email. Name changes can save independently. The helper queues a verification link to the replacement address and a notice with a reversal link to the stored address.

Verification lasts 60 minutes; reversal lasts 24 hours. Each user may request two changes a minute. Queue failures propagate to the request. Run a worker for both messages. Calling the helper without the panel feature fails with a message naming `email_change_verification()`.

## Verify or reverse the address

Signed links contain the user and both addresses. Their routes permit six openings a minute per IP and per user. Verification requires the intended logged-in user; another user receives `403`.

The original address must still match and the change must not be blocked. Success saves the replacement as verified. Reusing or opening a blocked link gives invalid-link feedback.

The reversal link needs no login. Before verification it blocks the change; after verification it restores the original address. Its response leads to login and identifies the address retained. This route lets the original owner recover without controlling the active session.

`EmailChangeRequested`, `EmailChanged` and `EmailChangeReverted` describe the transitions. Events contain user keys and applicable client IPs, not passwords.

## Test both links

Read mailed URLs through `EmailChangeLinks` and a mail fake:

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

Test reversal both before and after verification, and verify the stored address for each outcome. Include a different signed-in user and expired links.


## See also

- Explanation: [Users and access](index.md)
- Reference: [Security events](../reference/events.md)
- Testing: [Test account flows](../testing/accounts.md)
