# Password Reset

Email a link to someone who forgot their password, and change the two pages that lead to a new one.

## Introduction

If someone forgets their password, you may let them choose another one. Call the `password_reset` method on your panel:

```rs title="src/admin/mod.rs" preview="A form with one Email address field, which asks for a password reset link."
.password_reset()
```

The login page then shows a "Forgot password?" link, which opens this form at `/admin/forgot-password`. The user enters their email address and gets a link to a page where they set a new password.

They always enter their email address here, even if they [log in with a username](login.md#logging-in-with-a-username).

## Telling Halogen where to send the link

Halogen emails the user, so it needs their address. Implement `From<&User>` for Laravel's `Address`:

```rs title="src/models/user.rs"
use laravel::mail::Address;

/// Where the panel mails the user, such as a password reset link.
impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}
```

The email is queued. Set up your application's mail and [run a queue worker](../production/queues-and-files.md), or nothing arrives.

If you load users with a provider of your own and they log in with another column, implement `UserProvider::find_by_email` on it. A provider whose users log in with their email address already has it.

## What the user sees

After a valid address, the form gives way to this answer: "If sam@example.com has an account, a reset link is on its way", with the address they entered. The answer is the same if no account has the address, or if your [access rule](index.md#panel-access) refuses the user. It also takes at least [the time you set for logins](login.md#make-every-attempt-take-as-long). The user may then send the link again, or enter another address.

The link works once, for 60 minutes. After that, the page offers to send another one. A user gets at most one email a minute, and each link replaces the one before it.

When the password is saved, the user is logged out everywhere else and returns to the login page.

Both forms have a limit. One network may send each of them twice a minute, and the second form may only be sent twice a minute for one address.

### Access tokens and connected apps

A reset also ends the user's [access tokens](../ai-and-api/access-tokens.md) and disconnects their [connected apps](../ai-and-api/oauth.md). This covers every panel with the same user type, not only the one with the reset page. A script or an app is refused at its next call, and it can't renew its access.

Why? People often reset a password because someone else got into their account. That person may have created a token of their own, which would keep working after the password changed.

If anything ended, the login page tells the user: "Your access tokens and connected apps have stopped working. Set up again the ones you still need." The [activity log](../resources/activity-log.md#changes-to-an-account) has an entry for each one.

[Changing the password](profile.md#changing-the-password) on the profile keeps them, because the user has just typed their old password.

:::warning
Halogen only does this for a reset on the panel's own page. If your application has another reset page, or lets an admin set a colleague's password, [revoke the tokens in your code](../ai-and-api/access-tokens.md#revoking-tokens-in-code).
:::

If a script must keep working whatever happens to a colleague's password, create its token as a user made for that script.

## Changing the forms

You may replace both pages, the same way you [change the login form](login.md#changing-the-login-form). Implement `RequestPasswordReset` for the first one. Its `form` method receives the email field as `RequestPasswordResetFields`:

```rs title="src/admin/forgot_password.rs" preview="An information notice headed Use your work address, saying The link goes to the address you log in with, above the Email address field."
use halogen::Status;
use halogen::accounts::{RequestPasswordReset, RequestPasswordResetFields};
use halogen::form::{Callout, Form};

use crate::models::User;

pub struct ForgotPassword;

impl RequestPasswordReset for ForgotPassword {
    type User = User;
    type Data = ();

    fn form(form: Form<()>, fields: RequestPasswordResetFields<()>) -> Form<()> {
        form.components([Callout::new("Use your work address")
            .description("The link goes to the address you log in with.")
            .status(Status::Info)])
            .components(fields)
    }
}
```

Implement `ResetPassword` for the second one, whose `ResetPasswordFields` hold the email address, the password and its confirmation:

```rs title="src/admin/new_password.rs" preview="A form with a read-only Email address, a New password field with the line Choose a strong password under it, and a Confirm password field."
use halogen::accounts::{ResetPassword, ResetPasswordFields};
use halogen::form::Form;

use crate::models::User;

pub struct NewPassword;

impl ResetPassword for NewPassword {
    type User = User;
    type Data = ();

    fn form(form: Form<()>, fields: ResetPasswordFields<()>) -> Form<()> {
        let ResetPasswordFields {
            email,
            password,
            password_confirmation,
            ..
        } = fields;
        form.components((
            email,
            password.helper_text("Choose a strong password."),
            password_confirmation,
        ))
    }
}
```

The address comes from the link, so the user can't change it.

Then pass both pages to `password_reset_pages`. It turns password reset on, so you don't need `password_reset` as well:

```rs title="src/admin/mod.rs"
.password_reset_pages::<
    forgot_password::ForgotPassword,
    new_password::NewPassword,
>()
```

Keep the email field on the first page, and both password fields on the second. Without them, your application doesn't start.

### Checking the request first

Each page may refuse a request, as a [login page](login.md#checking-the-request-first) can. Use the trait's `authenticate` method. This store only sends links to people in its office:

```rs title="src/admin/forgot_password.rs"
use std::net::{IpAddr, Ipv4Addr};

use halogen::accounts::RequestPasswordReset;
use laravel::http::Request;
use laravel::validation::InvalidInput;

use crate::models::User;

/// The office's address.
const OFFICE: IpAddr = IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10));

pub struct ForgotPassword;

impl RequestPasswordReset for ForgotPassword {
    type User = User;
    type Data = ();

    async fn authenticate(_data: (), request: &Request) -> laravel::Result<()> {
        if request.ip() == OFFICE {
            return Ok(());
        }
        Err(InvalidInput::new()
            .with("email", "Ask for a link from the office.")
            .into())
    }
}
```

On the first page, the check runs before Halogen looks for the account. On the second, it runs before Halogen checks the link.

Each page may also have [fields of its own](login.md#asking-for-something-else), whose type you name as `Data`. The check receives their values. Don't name one `email`, or on the second page `password`, `password_confirmation` or `token`, because the panel uses these names.

## Listening for resets

Halogen dispatches two events, which are in `halogen::events`:

- `PasswordResetRequested` each time Halogen accepts a request for a link, for an unknown address too. This helps you notice someone trying many of them. It isn't dispatched for an invalid form, a request that your own check refuses, or one over the limit.
- `PasswordReset` once a password is saved.

## Available methods

These are the methods of the panel:

| Option | Method | Does |
|---|---|---|
| Password reset | `password_reset` | Add the two pages and the link on the login page. |
| Pages of your own | `password_reset_pages` | Use your own forms. |

A page of your own has these:

| Option | Method | Does |
|---|---|---|
| First page | `RequestPasswordReset` | Declare the page that asks for a link. |
| Second page | `ResetPassword` | Declare the page that sets the password. |
| Extra fields | `Data` | Declare fields of your own. |
| Form | `form` | Arrange the fields. |
| Check | `authenticate` | Refuse a request first. |
