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

Let colleagues create staff accounts from the login page. Choose an [admission rule](panel-access.md) for the roles you assign and require proof that each colleague owns their work address.

## Generate the registration page

Generate the registration page in your application.

```sh
cargo run -- make:halogen-page Register --registration
```

Implement `Registration` for `RegisterPage`. This version uses the supplied fields and sets `Data = ()`. Its async `register` method accepts a `NewAccount<()>` and a request, checks the work domain and creates a staff member.

::include[../../../rust/examples/shop/docs/users-and-access/src/registration.rs#users-and-access/registration/2]{meta='title="src/admin/pages/register.rs"'}

The form lowercases the login with `dehydrate_state_with`. The [uniqueness check](../pages/schema-pages.md#choose-related-records-and-check-unique-values) and the insert both use that value. A guest form has no backing table, so use `unique_in(User::email)`. The page rejects `unique()`. Keep a unique database index to cover concurrent submissions.

The panel validates the fields, password rules and confirmation before calling `register`. Use `InvalidInput` there for a field error such as the work address refusal. A failed submission keeps the inputs except for the passwords.

## Register the page and verification gate

The helper `with_registration<P>()` accepts a registration page for `User`. Call it with `RegisterPage` and select the renderer on the returned panel. `TeamPolicy` admits both roles while they wait for verification.

::include[../../../rust/examples/shop/docs/users-and-access/src/registration.rs#users-and-access/registration/3]{meta='title="src/admin/mod.rs"'}

The panel serves `{panel}/register` and adds **Sign up** to login. On **Create account**, it signs in the returned user. With verification enabled, the user goes to the prompt. Otherwise they go home. The protected destination still checks admission.

Each sign-up dispatches Laravel's `laravel::auth::events::Registered` with the user, and then `halogen::events::Registered` with the panel and IP address. The panel dispatches both, so `register` only creates the account.

Registration allows two attempts per minute per network, an IPv4 address or an IPv6 `/64`, and two per login, whose capitals and accents don't count. Further attempts leave the form open and show the wait.

## Collect additional requirements

To require acceptance of the team's rules, use this alternative `RegisterPage`. Derive `Input` on `TeamRules` and use it for `Data`, `Form`, `RegistrationFields` and `NewAccount`.

::include[../../../rust/examples/shop/docs/users-and-access/src/registration.rs#users-and-access/registration/4]{meta='title="src/admin/pages/register.rs"'}

The login's `ends_with` and `unique_in` rules run with the checkbox's `accepted()` rule. This version checks the submitted address as written. Retain the earlier lowercase conversion if addresses should compare without regard to case.

Read extra values through `account.data`. Both implementations assign `Role::Staff` in server code so a guest can't choose a privileged role.

## Connect account and tenant flows

Use `registration_route_slug("join")` to move the form. Returning users can follow its login link. With `without_login()`, the link points to the panel root. Add a sign-up link to the application's login page yourself.

Registration creates no tenant membership. Users can wait for an invitation or open a configured [tenant registration page](../tenancy/tenant-pages.md).

## Test registration

Run this test against a panel with the rules form and email verification enabled. It posts Ana's details with `accepts_rules`, checks the redirect to the prompt and reads the stored account.

::include[../../../rust/examples/shop/docs/users-and-access/tests/samples/registration.rs#users-and-access/registration/5]{meta='title="tests/registration.rs"'}

The assertion requires a matching user with no verification timestamp. Also test missing fields, a duplicate login and denial on the protected destination. Use mail and event fakes for the verification message and `Registered`.

## See also

- **Explanation** [Users and access](index.md)
- **How-to** [Require verified addresses](email-verification.md)
- **How-to** [Validate input](../../forms/validation.md#keep-a-value-unique)
- **Testing** [Test account flows](../testing/accounts.md)
