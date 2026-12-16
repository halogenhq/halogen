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

Give each user one account page for details, password changes, enrolled factors and the clients that act as them. The profile is a schema page, with a mount function that reads the user and a submit function that saves them.

## Generate the account page

```sh
laravel make:halogen-page Profile --profile
```

This profile collects the account details and asks for verification when the email changes:

::include[../../../go/examples/shop/docs/users-and-access/email-change/admin/profile.go#users-and-access/profile/2]{meta='title="admin/profile.go"'}

Register the profile and the email-change flow:

::include[../../../go/examples/shop/docs/users-and-access/email-change/admin/panel.go#users-and-access/profile/3]{meta='title="admin/panel.go"'}

`Profile(ProfilePage())` places the page in the user menu rather than the sidebar. Its URL is `/admin/profile`, or under the selected tenant. The default menu icon is `circle-user`, and the page's title and icon may override it.

## Save details through typed input

`MountFunc` reads the authenticated user, and `SubmitFunc` receives that user and the validated input. Add any extra attribute to the data type, the form, the mount and the update together. Keep stored secrets out of the data type, since its values reach the browser. `form.NewAIAccess` places the user's [access tokens and AI clients](../integrations/access.md#let-users-create-tokens) among the form's components, and they save on their own.

`CurrentPassword` checks a supplied password against the user's hash, five tries a minute under the budget that the password update shares, and never writes it. Require a value explicitly when the email changes, as `saveProfile` does with an `InputError` on `current_password`. `accounts.RequestEmailChange`, from Halogen's `halogenhq.dev/halogen/accounts`, leaves the original address stored until verification completes.

A directly saved replacement address must clear verification: save `email_verified_at` as nil with the new address, as the generated profile does. With the verified-address gate on, the panel sends the user back to its prompt. Choose [verified email changes](email-change.md) when the original address needs a way to reverse the change.

## Update the password

The profile includes a separate **Update password** section. It posts to `PUT {panel}/password`, checks the current password and validates the replacement and confirmation. A successful change ends the user's other sessions while keeping the active device logged in. This section's state and errors are separate from the profile form.

## Manage second factors

The second factors' section lists the panel's providers and whether each is on. Authenticator setup requires a code from the app and displays recovery codes once. Email setup requires a mailed code. Passkeys are added one by one, each with a name, and removed the same way. A provider of a plugin's or of your own shows its actions there too. Every change asks for a [recent confirmation](mfa.md#confirm-before-a-factor-changes) first.

A panel offering [multi-factor authentication](mfa.md) requires a profile at boot:

```text
halogen: the admin panel needs a Profile where users manage multi-factor authentication
```

## See also

- Explanation: [Users and access](index.md)
- How-to: [Verify email changes](email-change.md)
- How-to: [Ask for the password again](password-confirmation.md)
- How-to: [Configure multi-factor authentication](mfa.md)
- Testing: [Test account flows](../testing/accounts.md)
