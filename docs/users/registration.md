---
title: Registration
description: Let colleagues create their own account, choose who may, and ask them to verify their email address.
type: how-to
related:
  - users/login
  - users/password-reset
  - users/profile
  - users/index
  - testing/actions-and-accounts
api:
  rust: halogen::auth::Registration
  go: halogenhq.dev/halogen/accounts.NewRegistration
---

## Introduction

By default, you create the accounts of your team yourself. If you would rather let colleagues sign up, add a registration page to the panel. Generate one with this command:

:::rust
```shell
cargo run -- make:halogen-page Register --registration
```
:::

:::go
```shell
laravel make:halogen-page Register --registration
```
:::

The page has two parts: a form, and a function that creates the user. This one accepts anyone with a work address and gives them the staff role:

::include[../../rust/examples/shop/docs/users-and-access/src/registration.rs#users-and-access/registration/2]{meta='title="src/admin/pages/register.rs" preview="A sign-up form with Name, Email address, Password and Confirm password fields."'}

::include[../../go/examples/shop/docs/users-and-access/registration/admin/register.go#users-and-access/registration/2]{meta='title="admin/register.go"'}

Pass it to the panel's :rust[`registration`]:go[`Registration`] method:

::include[../../rust/examples/shop/docs/users-and-access/src/registration.rs#users-and-access/registration/3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/registration/admin/panel.go#users-and-access/registration/3]{meta='title="admin/panel.go"'}

The page is at `/admin/register`, and a "Sign up" link on the login page leads there. Once the account exists, the user is logged in. In this example they then have to [verify their email address](#email-verification) before the panel opens.

If your panel uses your application's own login page, add the link there yourself.

## Building the form

:::rust
Implement the `Registration` trait. Its `form` method receives the panel's fields as `RegistrationFields`: `name`, `login`, `password` and `password_confirmation`. You may arrange them and add your own rules. If you leave one out other than the name, your application doesn't start and tells you which.
:::

:::go
Pass your form to `accounts.NewRegistration`. It must have the column your team logs in with, or your application doesn't start. Don't add the password. The panel puts it and its confirmation below your fields, and checks both.
:::

Two accounts must not share an address. The form has no table of its own, so tell it where to look using :rust[`unique_in`]:go[`UniqueIn`]. Keep a unique index on the column too, in case two people sign up at the same moment.

The sample converts the email address to lowercase before checking and saving it, using :rust[`dehydrate_state_with`]:go[`DehydrateStateFunc`]. That way, `Ana@Example.com` and `ana@example.com` are one account.

### Asking for something else

You may add fields that aren't part of the account. :rust[Declare them in a struct that derives `Input`, and name it as the page's `Data`. The first sample has `type Data = ()`, because it asks for nothing else.]:go[Declare them in the same type as the name and the address.]

Here colleagues also accept the rules of the team, which :rust[`accepted`]:go[`Accepted`] requires. The form itself refuses an address from outside, using :rust[`ends_with`]:go[`EndsWith`]:

::include[../../rust/examples/shop/docs/users-and-access/src/registration.rs#users-and-access/registration/4]{meta='title="src/admin/pages/register.rs" preview="A sign-up form with Name, Email address, a checkbox to accept the rules of the team, Password and Confirm password."'}

::include[../../go/examples/shop/docs/users-and-access/registration/rules/register.go#users-and-access/registration/4]{meta='title="admin/register.go"'}

:rust[Your own values are in `account.data`.]:go[Your own values arrive with the others, in the type you declared.] A form with mistakes shows all of them at once, password included.

## Creating the user

:::rust
The `register` method receives a `NewAccount` with the `name`, `login`, `password` and `data` of the form. Return the user you created. Laravel hashes the password when it saves the model.
:::

:::go
The second argument of `accounts.NewRegistration` receives the values of the form and the password. Hash the password with `hash.Make`, and return the user you created.
:::

You decide what the account may do, so set the role here and not in the form. If you can't accept someone, return :rust[`InvalidInput`]:go[a `*web.InputError`] with a message for a field, as the first sample does.

Your [access rule](index.md#panel-access) must let the user in. If it asks for a verified address, a colleague who signs up can't reach the page that verifies it.

Each panel takes two attempts a minute from one network, and two for one login. A form with mistakes counts as an attempt too.

## Changing the address

The page is at `/register` under the panel. You may rename that part using :rust[`registration_route_slug`]:go[`RegistrationRouteSlug`]. Here colleagues sign up at `/admin/join`:

::include[../../rust/examples/shop/docs/users-and-access/src/registration.rs#users-and-access/registration/registration-route-slug]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/registration/slug/panel.go#users-and-access/registration/registration-route-slug]{meta='title="admin/panel.go"'}

## Email verification

Anyone can type an address that isn't theirs. Use :rust[`email_verification`]:go[`EmailVerification`] to keep a user out of the panel until they open a link sent to them:

::include[../../rust/examples/shop/docs/users-and-access/src/registration.rs#users-and-access/registration/email-verification-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/registration/email-verification/admin/panel.go#users-and-access/registration/email-verification-1]{meta='title="admin/panel.go"'}

It works without a registration page too. A user you created yourself has to verify their address after their first login.

Until then, every page of the panel leads to `/admin/verify-email`. There they may ask for another link, twice a minute. A JSON request gets a `403`.

Halogen sends the link from the queue, so [run a worker](../production/queues-and-files.md) and set up the mail of your application.

### Preparing the user

The panel needs to know who has verified their address. :rust[Derive `MustVerifyEmail` on your user model, which reads its `email_verified_at` field:]:go[Implement `auth.MustVerifyEmail` on your user model with these two methods:]

::include[../../rust/examples/shop/docs/users-and-access/src/registration.rs#users-and-access/registration/email-verification-2]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/models/user.go#users-and-access/registration/email-verification-2]{meta='title="models/user.go"'}

The user also needs a [mail address](password-reset.md#telling-halogen-where-to-send-the-link), which the link goes to. :go[Halogen checks both when your application starts. Give the methods a value receiver, as in the sample.]

### Opening the link

The link opens a page of your application, not of the panel. That way one page can serve every panel you have. :rust[Mark the handler with `#[laravel::auth::page(verify_email)]`, and call `verify()` to check the link and save the time:]:go[In a handler, call `auth.VerifyEmail` to check the link and save the time, then go back to the panel:]

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/registration.rs#users-and-access/registration/email-verification-3]{meta='title="src/http.rs"'}

::include[../../go/examples/shop/docs/users-and-access/registration/email-verification/routes/verify.go#users-and-access/registration/email-verification-3]{meta='title="routes/verify.go"'}

:::rust
`Redirect::intended` brings the user back to the page they first asked for.
:::

::::go
`accounts.VerificationPrompt` gives the prompt of the panel where the user signed up. Its second argument is the address for everyone else, such as a user you created yourself. From the prompt, the panel takes them to the page they first asked for.

Name the route `verification.verify`, with the `id` and the `hash` in its path:

::include[../../go/examples/shop/docs/users-and-access/registration/email-verification/routes/web.go#users-and-access/registration/email-verification-3]{meta='title="routes/web.go"'}

The handler has to know who is logged in. Add `auth.Session` to the web middleware if your application doesn't have it:

::include[../../go/examples/shop/docs/users-and-access/registration/email-verification/bootstrap/app.go#users-and-access/registration/email-verification-3]{meta='title="bootstrap/app.go"'}
::::

To verify an address that a user changes later, see [email changes](profile.md#email-change).

## Testing registration

Send the form as a colleague would, then look at the user. This test checks that the account exists and that its address isn't verified yet:

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/registration.rs#users-and-access/registration/5]{meta='title="tests/registration.rs"'}

::include[../../go/examples/shop/docs/users-and-access/registration/admin/register_test.go#users-and-access/registration/5]{meta='title="admin/register_test.go"'}

Halogen dispatches :rust[`halogen::events::Registered`]:go[`accounts.Registered`] after a sign-up, beside Laravel's own `Registered` event. Listen for one of them to welcome a colleague or tell an admin.

## Available methods

These are the methods of the panel:

| Option | Rust | Go | Does |
|---|---|---|---|
| Registration page | `registration` | `Registration` | Let people create an account. |
| Address | `registration_route_slug` | `RegistrationRouteSlug` | Rename the last part of the address. |
| Email verification | `email_verification` | `EmailVerification` | Ask for a verified email address. |

The page and the link use these:

| Option | Rust | Go | Does |
|---|---|---|---|
| Page | `Registration` | `accounts.NewRegistration` | Declare the page. |
| Extra fields | `Data` | The type your form edits | Name the type that holds your fields. |
| Form | `form` | The first argument | Arrange the fields. |
| Account | `register` | The second argument | Create the user. |
| Way back | `Redirect::intended` | `accounts.VerificationPrompt` | Return to the panel from the link. |
