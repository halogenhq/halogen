---
title: Profile
description: Let users edit their own details, change their password or email address, and delete their account.
type: how-to
related:
  - users/login
  - users/multi-factor-authentication
  - panels/custom-pages
  - actions/modals
  - testing/actions-and-accounts
api:
  rust: halogen::Panel::profile
  go: halogenhq.dev/halogen.Panel.Profile
---

## Introduction

A profile is the page where users edit their own account. You decide what it shows. Generate one with this command:

:::rust
```shell
cargo run -- make:halogen-page Profile --profile
```
:::

:::go
```shell
laravel make:halogen-page Profile --profile
```
:::

:::php
```shell
php artisan make:halogen-page Profile --profile
```
:::

It is a [page with a form](../panels/custom-pages.md). :rust[`mount`]:go[`MountFunc`]:php[`mount`] fills the form for the user who is logged in, and :rust[`submit`]:go[`SubmitFunc`]:php[`submit`] saves it when they press the button. This one edits their name:

::include[../../rust/examples/shop/docs/users-and-access/src/profile.rs#users-and-access/profile/profile-page]{meta='title="src/admin/pages/profile.rs" preview="A profile form with one Name field holding Olivia Martin."'}

::include[../../go/examples/shop/docs/users-and-access/profile/page/profile.go#users-and-access/profile/profile-page]{meta='title="admin/profile.go"'}

::include[../../php/examples/shop/docs/app/Users/Profile/ProfilePage.php#users-and-access/profile/profile-page]{meta='title="app/Admin/Pages/ProfilePage.php"'}

::include[../../php/examples/shop/docs/app/Users/Profile/ProfileData.php#users-and-access/profile/profile-page]{meta='title="app/Admin/Pages/ProfileData.php"'}

Pass it to the panel's :rust[`profile`]:go[`Profile`]:php[`profile`] method:

::include[../../rust/examples/shop/docs/users-and-access/src/profile.rs#users-and-access/profile/profile]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/profile/page/panel.go#users-and-access/profile/profile]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/profile/profile]{meta='title="app/Providers/AdminPanelProvider.php"'}

The page becomes the first link of the user menu, and stays out of the sidebar.

Your form is one card, with its button at the foot. Below it, Halogen adds the sections that you don't have to write. Every profile has one to change the password. :rust[[Second factors](multi-factor-authentication.md) and [account deletion](#delete-the-account) add theirs when you turn them on.]:go[[Second factors](multi-factor-authentication.md) and [account deletion](#delete-the-account) add theirs when you turn them on.]:php[[Second factors](multi-factor-authentication.md) and [account deletion](#delete-the-account) add theirs when you turn them on.] Links at the top of the page lead to each section, yours included.

:::rust
If your users connect scripts or AI clients, you may also add `AiAccess` to the form. It lists their [access tokens](../ai-and-api/access-tokens.md).
:::

:::go
If your users connect scripts or AI clients, you may also add `form.NewAIAccess` to the form. It lists their [access tokens](../ai-and-api/access-tokens.md).
:::

## Changing the password

The "Update password" section asks for the current password once and for the new one twice. It has its own button, which sends a `PUT` request to `/admin/password`, so it doesn't save the rest of the profile. Saving it logs the user out of their other devices.:php[ Pages outside the panel do the same if they use Laravel's `AuthenticateSession` middleware.]

Their access tokens and connected apps keep working. Only a [password reset](password-reset.md#access-tokens-and-connected-apps) ends those.

A user may try five times a minute. This stops someone at an unlocked computer from guessing the password.

## Asking for the current password

Some fields of your form may deserve the same care, such as the email address. Add a password field and call :rust[`current_password`]:go[`CurrentPassword`]:php[`currentPassword`] on it. Halogen then compares what the user types with their password:

::include[../../rust/examples/shop/docs/users-and-access/src/profile.rs#users-and-access/profile/2]{meta='title="src/admin/pages/profile.rs" preview="A profile form with Name holding Olivia Martin, Email holding admin@example.com and an empty Current password field with the hint Needed to change your email address."'}

::include[../../go/examples/shop/docs/users-and-access/profile/email-change/admin/profile.go#users-and-access/profile/2]{meta='title="admin/profile.go"'}

::include[../../php/examples/shop/docs/app/Users/Profile/Email/ProfilePage.php#users-and-access/profile/2]{meta='title="app/Admin/Pages/ProfilePage.php"'}

::include[../../php/examples/shop/docs/app/Users/Profile/Email/ProfileData.php#users-and-access/profile/2]{meta='title="app/Admin/Pages/ProfileData.php"'}

An empty field isn't checked. The sample asks for the password :rust[itself]:go[itself]:php[with `requiredWhen`] when the address changes, so a user who only edits their name can leave it empty. These checks share the five tries a minute with the password section.

:::php
To check a password in code of your own, use Laravel's `current_password` validation rule.
:::

:::rust
To check a password in code of your own, call `check_current_password`. A wrong one comes back as an error for the `current_password` field, so the order below stays as it is:

::include[../../rust/examples/shop/docs/users-and-access/src/profile.rs#users-and-access/profile/own-code]{meta='title="src/orders.rs"'}
:::

## Email changes [#email-change]

The sample above doesn't save the address at once. It calls :rust[`request_email_change`]:go[`accounts.RequestEmailChange`]:php[`EmailChange::request`], and the user keeps their old address until they prove that the other one is theirs. Turn this on using :rust[`email_change_verification`]:go[`EmailChangeVerification`]:php[`emailChangeVerification`]:

::include[../../rust/examples/shop/docs/users-and-access/src/profile.rs#users-and-access/profile/3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/profile/email-change/admin/panel.go#users-and-access/profile/3]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/profile/3]{meta='title="app/Providers/AdminPanelProvider.php"'}

Halogen sends two emails from the queue, so [run a worker](../production/queues-and-files.md):

- The new address gets a link that confirms the change. It works for one hour, and only for the user who asked.
- The old address gets a link that cancels the change, or undoes it. It works for 24 hours, without logging in. If someone else took over the account, its owner can still stop them.

A user may ask for two changes a minute. The links together may be opened six times a minute for one user, and six times from one network. :rust[Check that nobody else has the address before you ask, as the sample does, and keep a unique index on the column.]:go[Check that nobody else has the address before you ask, as the sample does, and keep a unique index on the column.]:php[Keep a unique index on the column. If a colleague already has the address, the request gets the same answer and the link then says that it has expired, so nobody learns who has an account.]

:::php
`EmailChange::request` checks that the user has just typed their password in the form, as in the sample. If they haven't, it asks for a [recent confirmation](#password-confirmation). It writes nothing itself. Halogen saves the address together with the time it was verified once the link is opened, so your user model needs no method for it.

The mails are the `EmailChangeLink` and `EmailChangeNotice` notifications in `Halogen\Accounts`. To write your own, pass a closure to their `toMailUsing` method.
:::

:rust[Your user model saves the address. ]:go[Your user model saves the address. ]:rust[Implement `HasEmailChangeVerification`. Halogen calls `change_email` when either link changes the address. It calls `find_for_email_change` for the link to the old address, which works without a login:]:go[Implement `accounts.HasEmailChangeVerification` with a `ChangeEmail` method, which Halogen calls when either link changes the address:]

::include[../../rust/examples/shop/docs/users-and-access/src/profile.rs#users-and-access/profile/email-change-2]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/models/accounts.go#users-and-access/profile/email-change-2]{meta='title="models/accounts.go"'}

The model must :rust[also ]:go[also ][say who is verified](registration.md#preparing-the-user):rust[ and have a [mail address](password-reset.md#telling-halogen-where-to-send-the-link)]:go[ and have a [mail address](password-reset.md#telling-halogen-where-to-send-the-link)].

:::warning
Save the verification time together with the address. If you ever change an address without this flow, empty `email_verified_at` in the same write. Otherwise the user counts as verified for an address that nobody checked.
:::

If the panel uses [email verification](registration.md#email-verification) and you save an unverified address yourself, the user gets a verification link right away.

### Testing an email change

Your test may open both links. This one checks that the address changes only after the link is opened:

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/profile.rs#users-and-access/profile/email-change-4]{meta='title="tests/profile.rs"'}

::include[../../go/examples/shop/docs/users-and-access/profile/email-change/admin/profile_test.go#users-and-access/profile/email-change-4]{meta='title="admin/profile_test.go"'}

::include[../../php/examples/shop/tests/Samples/ConfirmedAddressTest.php#users-and-access/profile/email-change-4]{meta='title="tests/Feature/ConfirmedAddressTest.php"'}

Halogen dispatches `EmailChangeRequested`, `EmailChanged` and `EmailChangeReverted`. They are in :rust[`halogen::events`]:go[the `accounts` package]:php[`Halogen\Events`].

## Asking for the password before an action [#password-confirmation]

For something that can't be undone, :rust[`requires_confirmation`]:go[`RequiresConfirmation`]:php[`requiresConfirmation`] may not be enough. It asks whether to go on, but someone else could be sitting at the computer. To require a recent identity check before the action runs, call :rust[`requires_password_confirmation`]:go[`RequiresPasswordConfirmation`]:php[`requiresPasswordConfirmation`]:

::include[../../rust/examples/shop/docs/users-and-access/src/profile.rs#users-and-access/profile/password-confirmation-1]{meta='title="src/admin/actions/cancel_order.rs" preview="A Cancel order confirmation for order 10265, saying The order will be marked as cancelled, with Cancel and red Cancel order buttons."'}

::include[../../go/examples/shop/docs/users-and-access/profile/password-confirmation/admin/cancel_order.go#users-and-access/profile/password-confirmation-1]{meta='title="admin/cancel_order.go"'}

::include[../../php/examples/shop/docs/app/Users/Profile/CancelOrder.php#users-and-access/profile/password-confirmation-1]{meta='title="app/Admin/Actions/CancelOrder.php"'}

Halogen checks the action's policy first. The user presses the button, goes to `/admin/confirm-password`, enters their password and returns to the page they came from. If they ran the action from a row of the list, it opens again. They press the button once more, because Halogen doesn't repeat the request for them. A JSON request gets a `423`.

:::go
To protect code of your own, call `accounts.RequirePasswordConfirmation` and return its error. The user goes to the same page:

::include[../../go/examples/shop/docs/users-and-access/profile/owncode/cancel_order.go#users-and-access/profile/own-code]{meta='title="handlers/cancel_order.go"'}

Outside a panel, the answer is a `423`.
:::

### What counts as a confirmation

:::rust
Halogen asks each user for the strongest proof they have:

- A user with a [second factor](multi-factor-authentication.md) uses it.
- A user without one enters their password.
- A user with neither, such as one who came through [social login](social-login.md), needs a recent login.

"Remember me" doesn't count as a login here. Neither does [impersonating](impersonation.md) the user.
:::

:::go
Halogen asks each user for the strongest proof they have:

- A user with a [second factor](multi-factor-authentication.md) uses it.
- A user without one enters their password.
- A user with neither, such as one who came through [social login](social-login.md), needs a recent login.

"Remember me" doesn't count as a login here. Neither does [impersonating](impersonation.md) the user.
:::

:::php
Halogen asks each user for the strongest proof they have:

- A user with a [second factor](multi-factor-authentication.md) uses it.
- A user without one enters their password.
- A user with neither, such as one who came through [social login](social-login.md), needs a recent login.

"Remember me" doesn't count as a login here. Neither does [impersonating](impersonation.md) the user.
:::

A user may try five times a minute from one network, and 20 times in ten minutes from all networks together. A right answer clears both counts. Wrong answers also count for the network as a whole. This count is separate from its [failed logins](login.md#limit-failed-logins), but has the same limit.

### Changing how long it lasts

After a confirmation, Halogen doesn't ask that user again for three hours in the same session. You may change that using :rust[`password_confirmation`]:go[`PasswordConfirmation`]:php[`passwordConfirmation`] on the panel:php[, or for the whole application with `password_timeout` in `config/auth.php`]. Here it lasts 15 minutes:

::include[../../rust/examples/shop/docs/users-and-access/src/profile.rs#users-and-access/profile/password-confirmation-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/profile/password-confirmation/admin/panel.go#users-and-access/profile/password-confirmation-2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/profile/password-confirmation-2]{meta='title="app/Providers/AdminPanelProvider.php"'}

Your application doesn't start with less than one second. A confirmation would be over before the action could run.

### Testing a confirmation

Halogen dispatches `PasswordConfirmed` and `PasswordConfirmationFailed` from :rust[`halogen::events`]:go[the `accounts` package]:php[`Halogen\Events`]. This test confirms a password and looks for the event:

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/profile.rs#users-and-access/profile/password-confirmation-3]{meta='title="tests/accounts.rs"'}

::include[../../go/examples/shop/docs/users-and-access/profile/password-confirmation/admin/password_test.go#users-and-access/profile/password-confirmation-3]{meta='title="admin/password_test.go"'}

::include[../../php/examples/shop/tests/Samples/ConfirmPasswordTest.php#users-and-access/profile/password-confirmation-3]{meta='title="tests/Feature/ConfirmPasswordTest.php"'}

## Deleting the account [#delete-the-account]

You may let users delete their own account from their profile using :rust[`account_deletion`]:go[`AccountDeletion`]:php[`accountDeletion`]:

::include[../../rust/examples/shop/docs/users-and-access/src/profile.rs#users-and-access/profile/account-deletion]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/profile/deletion/panel.go#users-and-access/profile/account-deletion]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/profile/account-deletion]{meta='title="app/Providers/AdminPanelProvider.php"'}

The profile then has a "Delete account" section. Its button asks "Delete your account?" and for a [confirmation of who they are](#what-counts-as-a-confirmation). Afterwards the user is logged out and returns to the login page. This needs a profile, or your application doesn't start.

::::rust
Your user model does the deleting. Implement `HasAccountDeletion`:

::include[../../rust/examples/shop/src/models/user.rs#users-and-access/profile/delete-account]{meta='title="src/models/user.rs"'}
::::

:::warning
Deleting a user also deletes every record whose foreign key cascades. :rust[Among Halogen's own tables, that is their access tokens, the access they gave to AI clients, their conversations, saved screens, saved views and notifications. ]:go[Among Halogen's own tables, that is their access tokens, the access they gave to AI clients, their conversations, saved screens, saved views and notifications. ]Check your own tables before you turn this on.:php[ If a foreign key refuses the deletion, the account stays and the user reads that it is still in use.]
:::

### Choosing who may delete their account

Use :rust[`account_deletion_for`]:go[`AccountDeletionFor`]:php[`accountDeletionFor`] instead to let a policy decide.:php[ Name an ability of the user model's policy, or a gate.] In this store the staff may leave, but an admin has to ask another admin:

::include[../../rust/examples/shop/docs/users-and-access/src/profile.rs#users-and-access/profile/delete-account-panel]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/profile/admin/panel.go#users-and-access/profile/delete-account-panel]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/profile/delete-account-panel]{meta='title="app/Providers/AdminPanelProvider.php"'}

::include[../../php/examples/shop/docs/app/Users/Profile/UserPolicy.php#users-and-access/profile/delete-account-panel]{meta='title="app/Policies/UserPolicy.php"'}

A user who may not delete their account sees your reason in place of the button. If they send the request anyway, they get a `403`.:rust[ So does anyone who is impersonating another user.]:go[ So does anyone who is impersonating another user.]:php[ So does anyone who is impersonating another user.]

### Cleaning up first

You may want to keep what the user worked on. :rust[Do it in `delete_account`, before you delete the user.]:go[Pass a function to `OnAccountDeletion`, which runs before Halogen deletes the user. The panel still needs `AccountDeletion` or `AccountDeletionFor`.]:php[Pass a closure to `onAccountDeletion`, which runs before Halogen deletes the user. The panel still needs `accountDeletion` or `accountDeletionFor`.] This one hands the user's orders to another admin:

::include[../../rust/examples/shop/docs/users-and-access/src/profile.rs#users-and-access/profile/hand-over-orders]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/docs/users-and-access/profile/handover/panel.go#users-and-access/profile/hand-over-orders]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/profile/hand-over-orders]{meta='title="app/Providers/AdminPanelProvider.php"'}

Everything runs in one database transaction. If your code :rust[returns an error]:go[returns an error]:php[throws an exception], the account stays and so do the orders. That is also what happens here when there is no other admin.

:rust[Halogen dispatches `halogen::events::AccountDeleted` in the same transaction.]:go[Halogen dispatches `accounts.AccountDeleted` in the same transaction.]:php[Halogen dispatches `Halogen\Events\AccountDeleted` once the account is gone.]

## Available methods

These are the methods of the panel:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Profile page | `profile` | `Profile` | `profile` | Choose the page where users edit their account. |
| Email change | `email_change_verification` | `EmailChangeVerification` | `emailChangeVerification` | Keep the old address until the other one is confirmed. |
| Confirmation time | `password_confirmation` | `PasswordConfirmation` | `passwordConfirmation` | Set how long a confirmation lasts. |
| Account deletion | `account_deletion`, `account_deletion_for` | `AccountDeletion`, `AccountDeletionFor` | `accountDeletion`, `accountDeletionFor` | Let users delete their account, or let a policy decide. |
| Cleanup | `HasAccountDeletion::delete_account` | `OnAccountDeletion` | `onAccountDeletion` | Run your code before the user is deleted. |

You use these on the form, on an action, on your user model or in your own code:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Password field | `current_password` | `CurrentPassword` | `currentPassword` | Compare a field with the user's password. |
| Password check | `halogen::accounts::check_current_password` | None | | Check a password in your own code. |
| Address request | `halogen::accounts::request_email_change` | `accounts.RequestEmailChange` | `EmailChange::request` | Send the two links. |
| Address change | `change_email`, `find_for_email_change` | `ChangeEmail` | | Save the confirmed address. |
| Action | `requires_password_confirmation` | `RequiresPasswordConfirmation` | `requiresPasswordConfirmation` | Ask for the password before an action. |
| Own code | None | `accounts.RequirePasswordConfirmation` | | Ask for the password in a page or a handler. |
| Access tokens | `AiAccess` | `form.NewAIAccess` | | List the user's tokens and AI clients. |
