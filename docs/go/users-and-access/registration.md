---
title: "Let users sign up"
description: Create staff accounts through a typed registration form, then apply verification and panel admission.
type: how-to
related:
  - users-and-access/login
  - users-and-access/panel-access
  - users-and-access/customize-auth-pages
  - tenancy/tenant-pages
  - testing/accounts
prerequisites:
  - users-and-access/login
filament: registration
---

Let colleagues create accounts through a sign-up form linked from the login page. Choose a [panel access rule](panel-access.md) that suits the accounts your registration function creates.

## Generate the registration page

```sh
laravel make:halogen-page Register --registration
```

The page is an `accounts.Registration` from `halogenhq.dev/halogen/accounts`, which `accounts.NewRegistration` builds from the form's layout and the function that creates the account:

::include[../../../go/examples/shop/docs/users-and-access/registration/admin/register.go#users-and-access/registration/2]{meta='title="admin/register.go"'}

The form holds the login field, the panel's `LoginField`, and the application's other fields. The panel adds the password and its confirmation, and checks them with the password rules. The boot refuses a form without the login field, and one with a password field of its own:

```text
halogen: registration: add the login field email to the registration form
```

A guest's form has no record of its own, so `UniqueIn` names the column that the address must be new in, `models.User`'s `email`, as on [any schema page](../pages/schema-pages.md#choose-related-records-and-check-unique-values). Its error shows under the field with the others. `DehydrateStateFunc` turns the address into the one that the field validates and writes, so the check and the account see the same lowercase address.

The function receives the validated fields and the password, which it hashes with `hash.Make` before it creates the user. Keep a unique index on the column as well as the rule, so that two requests at once can't claim one address. Return a `*web.InputError` for a field error that only the function can tell. A failed submission keeps every input but the passwords.

## Register the page and verification gate

::include[../../../go/examples/shop/docs/users-and-access/registration/admin/panel.go#users-and-access/registration/3]{meta='title="admin/panel.go"'}

`Registration` serves `{panel}/register` and adds **Sign up** to the login page. `EmailVerification` keeps the new account on the verification prompt until its owner opens the link, so the access rule must let unverified accounts reach that prompt.

On **Create account**, the panel validates the fields and the passwords together before it calls the function, so an empty submission names every field at once. It logs the returned user in, then sends them to the verification prompt, or else to the panel's home. Creating an account grants no access to the panel: the access rule runs on the page that follows.

Each sign-up dispatches Laravel for Go's `auth.Registered` with the user, and `accounts.Registered` with the panel and the IP address. The panel dispatches both, so your function only creates the account.

Registration takes two attempts a minute from one network, an IPv4 address or an IPv6 `/64`, and two for one login, whose capitals and accents don't count. A further attempt keeps the form, with a message that says how long to wait.

## Collect additional requirements

The data type holds the application's own fields beside the name and the login:

::include[../../../go/examples/shop/docs/users-and-access/registration/rules/register.go#users-and-access/registration/4]{meta='title="admin/register.go"'}

The function reads those values from its `SignUp`. The checkbox's `Accepted` rule and the login's `EndsWith` validate with the other fields, so an empty or wrong submission names every field to fix at once. Set the role in server code, and never take a privileged role from a guest's input.

## Connect account and tenant flows

`RegistrationRouteSlug("join")` changes the path. The page links returning users to the panel's login page. With `WithoutLogin`, add the sign-up link to your application's login page yourself.

A sign-up creates no tenant membership. Users can wait for an invitation or reach a [tenant registration page](../tenancy/tenant-pages.md). Verify that the user owns the address before relying on it for recovery or for emailed codes.

## Test registration

Submit the guest form, and check both the redirect and the stored, unverified account:

::include[../../../go/examples/shop/docs/users-and-access/registration/tests/registration_test.go#users-and-access/registration/5]{meta='title="tests/registration_test.go"'}

Check the errors of an empty submission, a second sign-up with the same address in other capitals, and the panel's refusal after the account is created as well. Laravel for Go's mail and event fakes hold the verification mail and `accounts.Registered`. [Test account flows](../testing/accounts.md#test-the-sign-up) covers the rest.

## See also

- Explanation: [Users and access](index.md)
- How-to: [Require verified email addresses](email-verification.md)
- How-to: [Validate input](../forms/validation.md)
- Testing: [Test account flows](../testing/accounts.md)
