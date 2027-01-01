---
title: Registration
description: Let colleagues create their own account, choose who may, and ask them to verify their email address.
---

## Introduction

By default, you create the accounts of your team yourself, or [invite each colleague](inviting-colleagues.md). To let colleagues sign up on their own, add a registration page to the panel. Create one with this command:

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

:::php
```shell
php artisan make:halogen-page Register --registration
```
:::

The page has two parts: a form, and a :rust[function]:go[function]:php[method] that creates the user. This one accepts anyone with a work address and gives them the staff role:

::include[../../rust/examples/shop/docs/users-and-access/src/registration.rs#users-and-access/registration/2]{meta='title="src/admin/pages/register.rs" preview="A sign-up form with Name, Email address, Password and Confirm password fields."'}

::include[../../go/examples/shop/docs/users-and-access/registration/admin/register.go#users-and-access/registration/2]{meta='title="admin/register.go"'}

::include[../../php/examples/shop/docs/app/Users/Registration/RegisterPage.php#users-and-access/registration/2]{meta='title="app/Admin/Pages/RegisterPage.php"'}

::include[../../php/examples/shop/docs/app/Users/Registration/RegisterData.php#users-and-access/registration/2]{meta='title="app/Admin/Pages/RegisterData.php"'}

Pass it to the panel's :rust[`registration`]:go[`Registration`]:php[`registration`] method:

::include[../../rust/examples/shop/docs/users-and-access/src/registration.rs#users-and-access/registration/3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/registration/admin/panel.go#users-and-access/registration/3]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/registration/3]{meta='title="app/Providers/AdminPanelProvider.php"'}

The page is at `/admin/register`, and a "Sign up" link on the login page leads there. Once the account exists, the user is logged in. In this example they then have to [verify their email address](#email-verification) before the panel opens.

If your panel uses your application's own login page, add the link there yourself.

## Building the form

:::rust
Implement the `Registration` trait. Its `form` method receives the panel's fields as `RegistrationFields`: `name`, `login`, `password` and `password_confirmation`. You may arrange them and add your own rules. You may leave out the name. If another one is missing, your application doesn't start and tells you which.
:::

:::go
Pass your form to `accounts.NewRegistration`. It must have the column your team logs in with, or your application doesn't start. Don't add the password. The panel puts it and its confirmation below your fields, and checks both.
:::

:::php
Extend `Halogen\Accounts\Registration` and return your fields from the `form` method. Their values go into the class that you name as `$data`, so each of its parameters needs a field of the same name. Don't add the password. The panel puts it and its confirmation below your fields, and checks both.
:::

Two accounts must not share an address. The form doesn't know your table, so tell it where to look using :rust[`unique_in`]:go[`UniqueIn`]:php[`uniqueIn`]. Keep a unique index on the column too, in case two people sign up at the same moment.

The sample also turns the email address into lowercase before it checks and saves it, using :rust[`dehydrate_state_with`]:go[`DehydrateStateFunc`]:php[`dehydrateStateUsing`]. That way, `Ana@Example.com` and `ana@example.com` are one account. [Ignore capitals on the login page](login.md#lowercase-login) as well, so that a user can type either one.

### Asking for something else

You may add fields that aren't part of the account. :rust[Declare them in a struct that derives `Input`, and name it as the page's `Data`. If you ask for nothing else, write `type Data = ()`, as the first sample does.]:go[Declare them in the same type as the name and the address.]:php[Declare them in the page's data class, beside the name and the address.]

Here colleagues must also accept the rules of the team, using :rust[`accepted`]:go[`Accepted`]:php[`accepted`]. The form itself refuses an address from outside, using :rust[`ends_with`]:go[`EndsWith`]:php[`endsWith`]:

::include[../../rust/examples/shop/docs/users-and-access/src/registration.rs#users-and-access/registration/4]{meta='title="src/admin/pages/register.rs" preview="A sign-up form with Name, Email address, a checkbox to accept the rules of the team, Password and Confirm password."'}

::include[../../go/examples/shop/docs/users-and-access/registration/rules/register.go#users-and-access/registration/4]{meta='title="admin/register.go"'}

::include[../../php/examples/shop/docs/app/Users/Registration/Rules/RegisterPage.php#users-and-access/registration/4]{meta='title="app/Admin/Pages/RegisterPage.php"'}

::include[../../php/examples/shop/docs/app/Users/Registration/Rules/RegisterData.php#users-and-access/registration/4]{meta='title="app/Admin/Pages/RegisterData.php"'}

:rust[Your own values are in `account.data`.]:go[Your own values arrive with the others, in the type you declared.]:php[Your own values arrive with the others, in the page's data class.] A form with mistakes shows all of them at once, also those of the password.

## Creating the user

:::rust
The `register` method receives a `NewAccount` with the `name`, `login`, `password` and `data` of the form. Return the user you created. Laravel hashes the password when it saves the model.
:::

:::go
The second argument of `accounts.NewRegistration` receives the values of the form and the password. Hash the password with `hash.Make`, and return the user you created.
:::

:::php
The `register` method receives the values of the form and the password. Halogen has hashed the password, so save it as it is. Return the user you created. The method runs in a database transaction.
:::

Set the user's role here and not in the form, so that nobody can choose their own. If you can't accept someone, :rust[return `InvalidInput`]:go[return a `*web.InputError`]:php[throw a `ValidationException`] with a message for a field, as the first sample does.

Your [access rule](index.md#panel-access) must let the user in. Don't ask for a verified address there, or a colleague who signs up can't reach the page that verifies it.

Each panel takes two attempts a minute from one network, and two for one login. A form with mistakes counts as an attempt too.

## Inviting someone

The registration page is open to anyone who finds its address, and your code decides who gets an account. It has no invitation links. To let in one particular person, [invite them](inviting-colleagues.md) instead: an admin creates the account, and the colleague gets an email and chooses a password.

You may use both in one panel. Colleagues with a work address sign up on their own, and an admin invites a freelancer who has another address.

An invited colleague has an account already, so the registration page refuses their address as taken. They choose their password through "Forgot password?" on the login page.

## Email verification

Anyone can type an address that isn't theirs. Use :rust[`email_verification`]:go[`EmailVerification`]:php[`emailVerification`] to keep a user out of the panel until they open a link sent to them:

::include[../../rust/examples/shop/docs/users-and-access/src/registration.rs#users-and-access/registration/email-verification-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/registration/email-verification/admin/panel.go#users-and-access/registration/email-verification-1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/registration/email-verification-1]{meta='title="app/Providers/AdminPanelProvider.php"'}

This works without a registration page too. A user you created yourself then has to verify their address after their first login.

Until then, every page of the panel leads to `/admin/verify-email`. There they may ask for another link, twice a minute. A JSON request gets a `403`.

Halogen sends the link from the queue, so [run a worker](../production/queues-and-files.md) and set up the mail of your application.

### Preparing the user

The panel needs to know who has verified their address. :rust[Derive `MustVerifyEmail` on your user model, which reads its `email_verified_at` field:]:go[Implement `auth.MustVerifyEmail` on your user model with these two methods:]:php[Implement Laravel's `Illuminate\Contracts\Auth\MustVerifyEmail` on your user model, as in `class User extends Authenticatable implements MustVerifyEmail`. It reads the `email_verified_at` column.]

::include[../../rust/examples/shop/docs/users-and-access/src/registration.rs#users-and-access/registration/email-verification-2]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/models/user.go#users-and-access/registration/email-verification-2]{meta='title="models/user.go"'}

:rust[The user also needs a [mail address](password-reset.md#telling-halogen-where-to-send-the-link), which the link goes to.]:go[Give the methods a value receiver, as in the sample. The user also needs a [mail address](password-reset.md#telling-halogen-where-to-send-the-link), which the link goes to. If one of the two is missing, your application doesn't start.]:php[The model also needs the `Notifiable` trait, which the `User` model of Laravel's skeleton has. If one of the two is missing, the panel's test fails, and the panel shows an error while `APP_DEBUG` is on.]

### Opening the link

The link opens a page of the panel, `/admin/verify-email/verify`. It saves the time in `email_verified_at` and brings the user back to the page they first asked for. If they aren't logged in, they log in first.

The link works for 60 minutes:php[, or for the minutes in `auth.verification.expire`]. It only works in this panel, for the user it was sent to, while they still have that address. Any other link leads back to `/admin/verify-email`, with a message that it doesn't work. A user may open six links a minute.

:::rust
Laravel needs one page in your application to save the time. Halogen has one, so add it to your application with `auth.discover`:
:::

::include[../../rust/examples/shop/src/app.rs#users-and-access/registration/email-verification-3]{meta='title="src/app.rs"'}

:::rust
If your application has a page of its own, marked with `#[laravel::auth::page(verify_email)]`, keep it and leave out `auth.discover`. The panel sends the user through your page.
:::

:::go
If your application has a page of its own for `auth.VerifyEmail`, it keeps working for the links that your application sends. `accounts.VerificationPrompt` returns the panel's address to go back to.
:::

To verify an address that a user changes later, see [email changes](profile.md#email-change).

## Testing registration

Send the form as a colleague would, then look at the user. This test checks that the account exists and that its address isn't verified yet:

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/registration.rs#users-and-access/registration/5]{meta='title="tests/registration.rs"'}

::include[../../go/examples/shop/docs/users-and-access/registration/admin/register_test.go#users-and-access/registration/5]{meta='title="admin/register_test.go"'}

::include[../../php/examples/shop/tests/Samples/RegistrationTest.php#users-and-access/registration/5]{meta='title="tests/Feature/RegistrationTest.php"'}

:rust[Halogen dispatches `halogen::events::Registered` after a sign-up, beside Laravel's own `Registered` event. Listen for one of them]:go[Halogen dispatches `accounts.Registered` after a sign-up, beside Laravel's own `Registered` event. Listen for one of them]:php[Halogen dispatches Laravel's own `Registered` event after a sign-up, and `Verified` once the address is verified. Listen for them] to welcome a colleague or tell an admin.

## Available methods

These are the methods of the panel:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Registration page | `registration` | `Registration` | `registration` | Let people create an account. |
| Email verification | `email_verification` | `EmailVerification` | `emailVerification` | Ask for a verified email address. |

The page uses these:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Page | `Registration` | `accounts.NewRegistration` | `Registration` | Declare the page. |
| Extra fields | `Data` | The type your form edits | `$data` | Name the type that holds your fields. |
| Form | `form` | The first argument | `form` | Arrange the fields. |
| Account | `register` | The second argument | `register` | Create the user. |
| Way back | `Redirect::intended` | `accounts.VerificationPrompt` | | Return to the panel from a verification page of your own. |
