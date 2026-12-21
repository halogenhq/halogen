---
title: "Provide a profile and account page"
description: Provide a typed profile form with account details, password updates, second factors, access for AI clients and account deletion.
type: how-to
related:
  - users-and-access/email-change
  - users-and-access/mfa
  - panels/pages
  - panels/navigation
  - testing/accounts
prerequisites:
  - panels/pages
filament: profile
---

Give each user one account page for their details, their password, their second factors, the clients that act as them and the deletion of their account. The profile is a [schema page](../../panels/pages.md#schema-pages) with typed input, whose `mount` reads the user and whose `submit` saves them.

## Generate the account page

```sh
cargo run -- make:halogen-page Profile --profile
```

Shop's `Profile` input holds the name, the email and an optional current password. `ProfilePage` takes `AdminPolicy::view_panel` as its policy, and requires the name and the email, each at most 255 characters:

::include[../../../rust/examples/shop/docs/users-and-access/src/profile.rs#users-and-access/profile/2]{meta='title="src/admin/pages/profile.rs"'}

Register it with `Panel::profile`, here beside verified email changes:

::include[../../../rust/examples/shop/docs/users-and-access/src/profile.rs#users-and-access/profile/3]{meta='title="src/admin/mod.rs"'}

The page goes first in the [user menu](../../panels/navigation.md#user-menu) rather than in the sidebar, under its navigation label, **Profile** here, with its navigation icon or `CircleUser`. Its URL is `/admin/profile`, or under the selected tenant.

## Save details through typed input

`mount` copies the user's name and email, and leaves `current_password` empty. That field takes input, and `skip_serializing` keeps it from ever reaching the browser. Keep stored secrets out of the input type, whose other values do reach it.

`TextInput::current_password` checks a supplied password against the user's hash, five checks a minute per user, under the budget that the password update shares. When the address changes, `submit` requires that password and checks that the address is unique, apart from the user's own row.

`halogen::auth::request_email_change` starts the [verification of the new address](email-change.md), and the stored address stays until the user opens its link. The name saves at once. To add an attribute, change the input, the components, `mount` and `submit` together.

A profile that saves a new address directly must clear `email_verified_at` with it. The verified-address gate then sends the user to its prompt.

`AiAccess` places the user's [access tokens and AI clients](../integrations/access.md#let-users-create-tokens) among the form's components, and they save on their own.

## Update the password

**Update password** is a section of its own, with its own state and errors. It sends `PUT {panel}/password`, checks the current password and validates the new one with its confirmation. A change ends the user's other sessions and keeps this device signed in.

## Manage second factors

The second factors' section lists the panel's providers and whether each is on. An authenticator app turns on with a code from the app and shows its recovery codes once. Emailed codes turn on with a mailed code. Passkeys are added one at a time, each with a name, and removed the same way. A provider of your own shows its actions there too. Every change asks for a [recent confirmation](mfa.md#confirm-before-a-factor-changes) first.

A panel with [multi-factor authentication](mfa.md) and no profile fails the boot:

```text
it has multi-factor authentication but no profile, where users turn it on and off: add one with `.profile::<EditProfile>()`
```

## Delete the account

`Panel::account_deletion` adds a **Delete account** section to the profile. The user implements `HasAccountDeletion`, whose `delete_account` hands the user's records over or anonymizes them, then deletes the user. In Shop the orders that a member took by phone stay without a taker:

::include[../../../rust/examples/shop/src/models/user.rs#users-and-access/profile/delete-account]{meta='title="src/models/user.rs"'}

`Panel::account_deletion_for` lets a policy decide who may. On a denial the section shows the reason in place of the button, and the delete answers `403` with it. A user who [acts as another](impersonation.md) may not delete the account either:

::include[../../../rust/examples/shop/docs/users-and-access/src/profile.rs#users-and-access/profile/delete-account-panel]{meta='title="src/admin/mod.rs"'}

The button asks in a dialog, then sends `DELETE` to the profile's URL, which needs a [recent confirmation](password-confirmation.md) of the password or a second factor. Without one the confirm page comes first and returns to the profile with the dialog open again.

In one database transaction the panel dispatches `AccountDeleted` and runs `delete_account`, so a failure keeps the account and its records whole. The rows whose foreign keys cascade go with the user's row, as Halogen's tables of access tokens, AI clients, conversations, saved screens, saved views and notifications do. Passkeys are on the row itself. A discussion's messages and the activity log's entries keep their rows with no author, and a discussion shows **Former user**.

The panel then logs the user out of this device and leads to the login page, with **Your account was deleted.** The user's other sessions and remember cookies find no user from then on. `AccountDeleted` is an [account event](../reference/events.md#account-events), logged at `warn`, and the panel's [activity log](../../resources/activity-log.md) records `account_deleted` with the account's key and the IP address.

A panel with account deletion and no profile fails the boot:

```text
it has account deletion but no profile, where its section shows: add one with `.profile::<EditProfile>()`
```

## See also

- **Explanation** [Users and access](index.md)
- **How-to** [Verify email changes](email-change.md)
- **How-to** [Configure multi-factor authentication](mfa.md)
- **Testing** [Test account flows](../testing/accounts.md)
