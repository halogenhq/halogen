---
title: "Provide a profile and account page"
description: Provide a typed profile form with account details, password updates and second-factor management.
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

Give users one place to edit their details, change their password and manage second factors. The details form is a [schema page](../pages/schema-pages.md) with typed input.

## Generate the account page

Generate the profile page.

```sh
cargo run -- make:halogen-page Profile --profile
```

Shop's `Profile` input holds the name, email and an optional current password. `ProfilePage` uses `AdminPolicy::view_panel` and requires both name and email, each limited to 255 characters.

::include[../../../rust/examples/shop/docs/users-and-access/src/profile.rs#users-and-access/profile/2]{meta='title="src/admin/pages/profile.rs"'}

Import `ProfilePage` from `crate::admin::pages`. Register it and enable verified email changes on the panel that selects your renderer.

::include[../../../rust/examples/shop/docs/users-and-access/src/profile.rs#users-and-access/profile/3]{meta='title="src/admin/mod.rs"'}

Users reach **Profile** from the [user menu](../panels/user-menu.md) at `/admin/profile` or under the selected tenant. The page can override the menu label and default `CircleUser` icon. You can also add [client and token management](../integrations/access.md#let-users-create-tokens).

## Save details through typed input

`mount` copies the signed-in user's name and email and leaves `current_password` empty. The field accepts input but skips serialization. Keep stored secrets out of the values sent to the browser.

The form's `current_password()` rule checks a supplied password against a shared limit of five checks per user per minute. When the address changes, `submit` requires that password and checks email uniqueness while ignoring the user's own row.

`request_email_change` starts [verification](email-change.md). The name can save while the stored email stays in place. To add another attribute, update the input, components, mount and save together.

If you save an address directly, clear `email_verified_at`. The verified-address gate then sends the user to its prompt.

## Update the password

**Update password** has its own input and errors. It sends `PUT {panel}/password`, checks the current password and validates the replacement and confirmation. Success ends the user's other sessions and keeps this device signed in.

## Manage second factors

The profile lists each configured provider and its enrollment state. Users prove an authenticator app with a code and see recovery codes once. Email setup requires a mailed code. Passkey controls let users add, name and remove authenticators. Every change asks for a [recent confirmation](mfa.md#confirm-before-a-factor-changes) first.

A panel offering [multi-factor authentication](mfa.md) needs a profile to pass the boot check.

## See also

- **Explanation** [Users and access](index.md)
- **How-to** [Verify email changes](email-change.md)
- **How-to** [Configure multi-factor authentication](mfa.md)
- **Testing** [Test account flows](../testing/accounts.md)
