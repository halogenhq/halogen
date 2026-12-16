---
title: "Provide a profile and account page"
description: Provide a typed profile form with account details, password updates, second-factor management and access for AI clients.
type: how-to
related:
  - users-and-access/email-change
  - users-and-access/mfa
  - pages/schema-pages
  - panels/user-menu
  - testing/accounts
prerequisites:
  - pages/schema-pages
filament: profile
---

Give each user one account page for their details, their password, their second factors and the clients that act as them. The profile is a [schema page](../pages/schema-pages.md) with typed input, whose `mount` reads the user and whose `submit` saves them.

## Generate the account page

```sh
cargo run -- make:halogen-page Profile --profile
```

Shop's `Profile` input holds the name, the email and an optional current password. `ProfilePage` takes `AdminPolicy::view_panel` as its policy, and requires the name and the email, each at most 255 characters:

::include[../../../rust/examples/shop/docs/users-and-access/src/profile.rs#users-and-access/profile/2]{meta='title="src/admin/pages/profile.rs"'}

Register it with `Panel::profile`, here beside verified email changes:

::include[../../../rust/examples/shop/docs/users-and-access/src/profile.rs#users-and-access/profile/3]{meta='title="src/admin/mod.rs"'}

The page goes first in the [user menu](../panels/user-menu.md) rather than in the sidebar, under its navigation label, **Profile** here, with its navigation icon or `CircleUser`. Its URL is `/admin/profile`, or under the selected tenant.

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

## See also

- **Explanation** [Users and access](index.md)
- **How-to** [Verify email changes](email-change.md)
- **How-to** [Configure multi-factor authentication](mfa.md)
- **Testing** [Test account flows](../testing/accounts.md)
