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

Give each user one account page for their details, their password, their second factors and the clients that act as them. The profile is a [schema page](../pages/schema-pages.md), with a mount function that reads the user and a submit function that saves them.

## Generate the account page

```sh
laravel make:halogen-page Profile --profile
```

This profile collects the account details and asks for verification when the email changes:

::include[../../../go/examples/shop/docs/users-and-access/email-change/admin/profile.go#users-and-access/profile/2]{meta='title="admin/profile.go"'}

Register the profile and the email change's verification:

::include[../../../go/examples/shop/docs/users-and-access/email-change/admin/panel.go#users-and-access/profile/3]{meta='title="admin/panel.go"'}

`Profile(ProfilePage())` places the page first in the [user menu](../panels/user-menu.md) rather than in the sidebar, under its title, with its navigation icon or `circle-user`. Its URL is `/admin/profile`, or under the selected tenant.

## Save details through typed input

`MountFunc` reads the signed-in user, and `SubmitFunc` receives that user and the validated input. To add an attribute, change the data type, the form, the mount and the update together. Keep stored secrets out of the data type, since its values reach the browser.

`CurrentPassword` checks a supplied password against the user's hash, five checks a minute under the budget that the password update shares, and never writes it. Require a value when the email changes, as `saveProfile` does with an `InputError` on `current_password`. `accounts.RequestEmailChange` starts the [verification of the new address](email-change.md), and the stored address stays until the user opens its link.

A profile that saves a new address directly must clear `email_verified_at` with it. With the verified-address gate on, the panel then sends the user to its prompt.

`form.NewAIAccess` places the user's [access tokens and AI clients](../integrations/access.md#let-users-create-tokens) among the form's components, and they save on their own.

## Update the password

**Update password** is a section of its own, with its own state and errors. It sends `PUT {panel}/password`, checks the current password and validates the new one with its confirmation. A change ends the user's other sessions and keeps this device signed in.

## Manage second factors

The second factors' section lists the panel's providers and whether each is on. An authenticator app turns on with a code from the app and shows its recovery codes once. Emailed codes turn on with a mailed code. Passkeys are added one at a time, each with a name, and removed the same way. A provider of a plugin's or of your own shows its actions there too. Every change asks for a [recent confirmation](mfa.md#confirm-before-a-factor-changes) first.

A panel with [multi-factor authentication](mfa.md) and no profile fails the boot:

```text
halogen: the admin panel needs a Profile where users manage multi-factor authentication
```

## See also

- Explanation: [Users and access](index.md)
- How-to: [Verify email changes](email-change.md)
- How-to: [Configure multi-factor authentication](mfa.md)
- Testing: [Test account flows](../testing/accounts.md)
