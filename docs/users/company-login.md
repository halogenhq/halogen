---
title: Company Login
description: Set up single sign-on (SSO) with the accounts of your company, and give each person the role of their group.
---

## Introduction

Your company may keep its accounts in Microsoft Entra ID, Okta, Keycloak or Google Workspace. On this page your team logs in to the panel with those accounts. Each person gets the role of their group, and nobody has a password for the panel.

All four speak OpenID Connect, so this builds on [social login](social-login.md). The samples use Okta, and the [table](#using-another-provider) at the end says what differs for the others.

If your provider only speaks SAML, log the user in on a page of your application and [leave out the panel's own](login.md#using-your-applications-login-page).

## Registering the provider

In Okta, create an application of the type "OIDC, Web Application". It needs three things:

- **The address that users return to.** For a panel at `/admin`, that is `https://shop.example.com/admin/auth/okta/callback`.
- **The people who may use it.** Assign the groups of your team. Okta then refuses everyone else before they reach your panel.
- **A groups claim.** Add one named `groups` that sends the groups whose name starts with `shop-`.

Okta gives you a client ID and a secret. Put them in your `.env` file:

```dotenv
OKTA_CLIENT_ID=
OKTA_CLIENT_SECRET=
```

:::rust
Then tell Laravel how to reach Okta. Write a driver with the address of your own organization:

::include[../../rust/examples/shop/docs/users-and-access/src/company_login.rs#users-and-access/company-login/provider]{meta='title="src/social.rs"'}

Register it under the name `okta`, which is also the start of the two variables:

::include[../../rust/examples/shop/docs/users-and-access/src/company_login.rs#users-and-access/company-login/register]{meta='title="src/app.rs"'}
:::

:::go
Then tell Laravel how to reach Okta, with the two variables and the address of your own organization:

::include[../../go/examples/shop/docs/users-and-access/company-login/bootstrap/app.go#users-and-access/company-login/provider]{meta='title="bootstrap/app.go"'}
:::

:::php
Then install the [Okta driver for Socialite](https://socialiteproviders.com/Okta/) and register it as its page explains. Give it your keys and the address of your own organization:

::include[../../php/examples/shop/docs/app/Users/Company/config/services.php#users-and-access/company-login/provider]{meta='title="config/services.php"'}
:::

## Showing one button

Add the provider to your panel, and turn off the password form using :rust[`without_password_login`]:go[`WithoutPasswordLogin`]:php[`withoutPasswordLogin`]:

::include[../../rust/examples/shop/docs/users-and-access/src/company_login.rs#users-and-access/company-login/panel]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/company-login/admin/panel.go#users-and-access/company-login/panel]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/company-login/panel]{meta='title="app/Providers/AdminPanelProvider.php"'}

The login page then only has the button "Continue with Acme". [Logging in without a password](login.md#logging-in-without-a-password) explains what else changes.

## Giving each group a role

Halogen asks your user model who an account belongs to. This is also the place to read the groups, which are in :rust[`profile.raw`]:go[`profile.Raw`]:php[`$account->raw`] with everything else that the provider sent.

Your users table needs an `okta_id` column, which is unique and may be empty. The password may be empty too. Then find the user, or add them the first time they come:

::include[../../rust/examples/shop/docs/users-and-access/src/company_login.rs#users-and-access/company-login/groups]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/docs/users-and-access/company-login/models/user.go#users-and-access/company-login/groups]{meta='title="models/user.go"'}

::include[../../php/examples/shop/docs/app/Users/Company/User.php#users-and-access/company-login/groups]{meta='title="app/Models/User.php"'}

This does the following:

1. Someone in neither group doesn't get in, and no user is added. The same is true if the provider sent no groups at all.
2. Someone who has been here before is found by their ID at Okta. It stays the same when their name or address changes.
3. Someone who already had a user in your panel is found once by their email address, and keeps that user. If the address of that user was never verified, their old password is removed.
4. The role is saved at every login, so moving a person to another group is enough to change it.

:::warning
Only read groups from a provider that your company runs. If the panel also has a public one, such as GitHub, check :rust[`profile.provider`]:go[`profile.Provider`]:php[`$account->provider`] first.
:::

Your [access rule](index.md#panel-access) and your [policies](policies.md) then use the role as they always do.

If an address passes from one colleague to the next, the login of the second one fails, because the address still belongs to the first. Change the address of the old user, and the login works.

## Logging out of a shared computer

Logging out of the panel, or being [logged out as idle](login.md#idle-timeout), ends the login of the panel and not the one at your provider. On a computer that several people use, ask them to log out at the provider too. Otherwise "Continue with Acme" may log the next person in with the account of the last one.

You may also [send `prompt=login`](social-login.md#choosing-an-account), so that Okta asks for a login each time.

## Removing someone

When you disable an account at the provider, or take it out of its groups, the person can't log in again. If they are logged in at that moment, their session stays until it ends. By default, that is after 120 minutes without use, which you change with [`SESSION_LIFETIME`](../reference/configuration.md). A panel may also [log out idle users](login.md#idle-timeout) sooner.

To end it at once, change the role or a column such as `is_active` on the user, and check it in your [access rule](index.md#panel-access). Halogen asks the rule on every request.

[Access tokens](../ai-and-api/access-tokens.md) don't pass through the provider, so revoke them as well.

## Getting in when the provider is down [#emergency-login]

If the provider doesn't answer, nobody can log in. You may keep a way in that is closed most of the time, by turning off the password form unless a variable is `true`:

::include[../../rust/examples/shop/docs/users-and-access/src/company_login.rs#users-and-access/company-login/emergency]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/company-login/emergency/panel.go#users-and-access/company-login/emergency]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Company/AdminPanelProvider.php#users-and-access/company-login/emergency]{meta='title="app/Providers/AdminPanelProvider.php"'}

:::php
Add `'admin_password_login' => (bool) env('ADMIN_PASSWORD_LOGIN', false)` to `config/app.php`, since Laravel doesn't read `.env` once its configuration is cached.
:::

In an emergency:

1. Set `ADMIN_PASSWORD_LOGIN=true` on the server, and :rust[restart the application]:go[restart the application]:php[run `php artisan optimize` again].
2. Create a user with a password on the server, using the [`make:halogen-user` command](../getting-started/installation.md#creating-a-user). A user who already has a password may use theirs.
3. Log in with it. The button of the provider stays beside the form.

When the provider is back, remove the variable and delete the user.

## Using another provider

The groups come from another place at each provider:

| Provider | What to set up | Where the groups are |
|---|---|---|
| Microsoft Entra ID | Create an app role for each role, such as `shop-admins`. Then assign your groups to them under "Enterprise applications". | `roles` |
| Okta | Add a `groups` claim, and ask for the `groups` scope. | `groups` |
| Keycloak | Add a "Group Membership" mapper to the client. Turn on "Add to userinfo", and turn off "Full group path". | `groups` |
| Google Workspace | Set the "User type" of the consent screen to "Internal". | None |

:::rust
Microsoft and Google come with Laravel, so they need no driver: use `Provider::microsoft()` or `Provider::google()`. Keycloak needs one like Okta's, with the addresses of your realm.

For Microsoft, set `MICROSOFT_TENANT` to the ID of your organization. Without it, anyone with a Microsoft account reaches your user model. Add the optional claim `xms_edov` to the ID token too, or `verified_email()` returns `None` and nobody can be added.
:::

:::go
Microsoft and Google come with Laravel, so you don't register them: use `social.Microsoft` or `social.Google`. Register Keycloak like Okta, with the addresses of your realm.

For Microsoft, set `MICROSOFT_TENANT` to the ID of your organization. Without it, anyone with a Microsoft account reaches your user model. Add the optional claim `xms_edov` to the ID token too, or `VerifiedEmail()` returns nothing and nobody can be added.
:::

:::php
Google comes with Socialite. Microsoft and Keycloak have [drivers of their own](https://socialiteproviders.com).

For Microsoft, set `tenant` in `config/services.php` to the ID of your organization. Without it, anyone with a Microsoft account reaches your user model. Microsoft doesn't say whether it verified an address, so `verifiedEmail` is `null`. Find users by their ID, and read the address from `$account->raw['mail']` for someone you add. Never use it to find a user who is already there.
:::

Google doesn't send any groups. Check that the `hd` value is the domain of your company, add the user with the lowest role, and change the role in your panel.
