---
title: Users
description: Decide who may open your panel, and choose the login, account and store features your team needs.
---

## Introduction

This section is about the people who use your panel: how they log in, what each of them may do, and which records they see.

Your panel uses the users that your application already has. :rust[It takes the same user type that your session guard loads, as in `Panel<User>`.]:go[It takes the same user type that your session loads, as in `halogen.Panel[models.User]`.]:php[It logs them in through the default guard of `config/auth.php`. To use another one, name it with the panel's `guard` method.] If your application logs its users in some other way, you may [use another guard](#using-another-guard). You say who may open the panel, then add the account pages that your team needs. Here, your team may also reset a forgotten password and edit their profile:

::include[../../rust/examples/shop/docs/users-and-access/src/index.rs#users-and-access/index/1]{meta='title="src/admin/mod.rs" preview="The login form of the panel, with an Email address field, a Password field with a button that reveals it, and a Remember me checkbox."'}

::include[../../go/examples/shop/docs/users-and-access/index/admin/panel.go#users-and-access/index/1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/index/1]{meta='title="app/Providers/AdminPanelProvider.php"'}

You don't have to write a login page. Every panel comes with one, and a guest sees it before any protected page. You may also [open some pages to guests](authorization.md#guest-access), or use [your application's login page](login.md#using-your-applications-login-page) instead.

### Users in a table of their own

What the panel keeps for a user, such as a saved view, has a foreign key to the table of your users.

:::rust
`halogen:install` reads the table and the type of the key from `User` in `src/models/user.rs`. If the model names a table of its own, as in `#[model(table = "members")]`, the migrations point there. A migration that you wrote before you moved your users still points at `users`, so change its foreign key.
:::

:::go
`halogen:install` takes the table from the model that you pass to `console.New`, and the type of the key from `models/user.go`. If the model has a `TableName` method, the migrations point at that table. A migration that you wrote before you moved your users still points at `users`, so change its foreign key.
:::

:::php
The migrations take the table and the type of the key from the model of the panel's guard. If your admins have a guard and a table of their own, call `guard('admin')` on the panel before you run `php artisan migrate`.

Your policies then receive an `Admin`. If the rest of your application uses the same policy, type the user of its methods as `User|Admin`.

If you change the guard later, the foreign key still points at the first table. The panel's test and `php artisan halogen:doctor` name each such key. [Drop it in a migration](../prologue/upgrade/0-9.md#checking-the-foreign-keys-to-your-users).

Drop the key too if two panels with users in different tables save their views. The rows then stay when you delete a user, so delete them in the same place.

Laravel's [notifications table](../panels/notifications.md#database) and the tables of the [access tokens](../ai-and-api/access-tokens.md) and of [OAuth](../ai-and-api/oauth.md) hold the model's name beside the key. If the keys are UUIDs, write `uuidMorphs` in place of `morphs` in their migrations.
:::

## Panel access

A user of your application can't open the panel until you let them in. :rust[You decide who may, usually with a policy method.]:go[You decide who may, usually with a policy method.]:php[You decide who may, with an ability that you define on Laravel's gate.] This one lets in the admins and the staff:

::include[../../rust/examples/shop/docs/users-and-access/src/index.rs#users-and-access/index/panel-access-1]{meta='title="src/policies/admin.rs"'}

::include[../../go/examples/shop/docs/users-and-access/index/panel-access/policies/admin.go#users-and-access/index/panel-access-1]{meta='title="policies/admin.go"'}

::include[../../php/examples/shop/docs/app/Users/Team/AppServiceProvider.php#users-and-access/index/panel-access-1]{meta='title="app/Providers/AppServiceProvider.php"'}

:rust[Pass the rule to `Panel::new` when you create the panel:]:go[Pass the rule to `halogen.NewPanel` when you create the panel:]:php[Pass the name of the ability to `accessFor` when you create the panel:]

::include[../../rust/examples/shop/docs/users-and-access/src/index.rs#users-and-access/index/panel-access-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/index/panel-access/admin/panel.go#users-and-access/index/panel-access-2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/AdminPanelProvider.php#users-and-access/index/panel-access-2]{meta='title="app/Providers/AdminPanelProvider.php"'}

Halogen checks the rule at login and on every request to a protected page. If you take a colleague off the team, they lose the panel on their next click, even with the page open.

If your rule refuses someone at login, they read the same message as for a wrong password. This way the form never tells a stranger which accounts exist. While `APP_DEBUG` is on, the message says that your rule refused them. In production, you may read [the real reason](../reference/events.md#reading-why-a-login-failed) in your log.

### Explaining a refusal

Someone may already be logged in through another part of your application. If your rule refuses them, the panel answers with a `403` page. You may tell them why using :rust[`Access::deny`]:go[`auth.Deny`]:php[`Response::deny`]:

::include[../../rust/examples/shop/docs/users-and-access/src/index.rs#users-and-access/index/panel-access-3]{meta='title="src/policies/admin.rs"'}

::include[../../go/examples/shop/docs/users-and-access/index/panel-access/reason/admin.go#users-and-access/index/panel-access-3]{meta='title="policies/admin.go"'}

::include[../../php/examples/shop/docs/app/Users/Refusal/AppServiceProvider.php#users-and-access/index/panel-access-3]{meta='title="app/Providers/AppServiceProvider.php"'}

:::go
To answer with another status, return `auth.DenyWithStatus`, as in `return auth.DenyWithStatus(410)`. To hide that the panel exists, `return auth.DenyAsNotFound()` answers with a `404`.
:::

:::php
To answer with another status, return `Response::denyWithStatus`, as in `Response::denyWithStatus(410)`. To hide that the panel exists, `Response::denyAsNotFound()` answers with a `404`.
:::

### Opening a panel during development

While you build a panel, you may want to let in anyone with an account, but only in the local and testing environments. Check the environment in the rule. This one also asks for a verified email address:

::include[../../rust/examples/shop/docs/users-and-access/src/index.rs#users-and-access/index/panel-access-4]{meta='title="src/policies/admin.rs"'}

::include[../../go/examples/shop/docs/users-and-access/index/panel-access/development/admin.go#users-and-access/index/panel-access-4]{meta='title="policies/admin.go"'}

::include[../../php/examples/shop/docs/app/Users/Development/AppServiceProvider.php#users-and-access/index/panel-access-4]{meta='title="app/Providers/AppServiceProvider.php"'}

::::rust
If you don't have a rule yet, you may pass `any_user`, which lets in every user who logs in:

::include[../../rust/examples/shop/docs/users-and-access/src/index.rs#users-and-access/index/panel-access-5]{meta='title="src/admin/mod.rs"'}

:::warning
`any_user` lets in everyone, in production too. The `halogen:doctor` command reports it outside local and testing. Replace it with a rule before you deploy.
:::
::::

### Testing the rule

Test this rule, as it guards the whole panel. Request a page as a member of the staff, then as a guest:

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/index.rs#users-and-access/index/panel-access-7]{meta='title="tests/access.rs"'}

::include[../../go/examples/shop/docs/users-and-access/index/panel-access/tests/access_test.go#users-and-access/index/panel-access-7]{meta='title="tests/access_test.go"'}

::include[../../php/examples/shop/tests/PanelAccessTest.php#users-and-access/index/panel-access-7]{meta='title="tests/Feature/PanelAccessTest.php"'}

## Deciding what each user may do

Once a user is in, your policies decide what they may do. In a store, for example, the staff may ship an order while only an admin may change a product.

- [Authorization](authorization.md) shows how to limit the records, the fields and the actions that a user reaches.
- [Policies](policies.md) lists the method behind each operation, such as creating or deleting a record.

## Accounts

You turn on each account page with a method of the panel. Add the ones that your team needs:

- [Login](login.md): change the form and its limits, or use your application's own login page.
- [Registration](registration.md): let colleagues create their own account and verify their email address.
- [Password Reset](password-reset.md): email a link to someone who forgot their password.
- [Inviting Colleagues](inviting-colleagues.md): create an account for someone and email them an invitation.
- [Profile](profile.md): let users edit their details, change their password and delete their account.
- [Social Login](social-login.md): add buttons for GitHub, Google and other providers.
- [Company Login](company-login.md): use the accounts and the groups of your company.
- [Multi-Factor Authentication](multi-factor-authentication.md): ask for a code or a passkey as a second step.
- [Impersonation](impersonation.md): let an admin see the panel as a colleague does.

:::php
Without a registration page or an invitation, you create each account with the [`make:halogen-user` command](../getting-started/installation.md#creating-a-user) or in your own code.
:::

## Using another guard

Your application may have a way of its own to log users in, such as your company's sign-on. It knows the user from a token or from something it keeps in the session. Here, the sign-on leaves the employee's ID in the session. :rust[Write Laravel's [request guard](https://laravel.com/rust/docs/0.x/authentication#stateless-authentication) for it:]:go[Write Laravel's [request guard](https://laravel.com/go/docs/0.x/authentication#stateless-authentication) for it:]:php[Write Laravel's [request guard](https://laravel.com/docs/authentication#closure-request-guards) for it:]

::include[../../rust/examples/shop/docs/users-and-access/src/index.rs#users-and-access/index/guard-1]{meta='title="src/http/guards.rs"'}

::include[../../go/examples/shop/docs/users-and-access/index/guard/guards/sign_on.go#users-and-access/index/guard-1]{meta='title="guards/sign_on.go"'}

::include[../../php/examples/shop/docs/app/Users/SignOn/AppServiceProvider.php#users-and-access/index/guard-1]{meta='title="app/Providers/AppServiceProvider.php"'}

:::php
Name the guard under `guards` in `config/auth.php`. Its `provider` finds the user again in a queued job:

::include[../../php/examples/shop/docs/app/Users/SignOn/config/auth.php#users-and-access/index/guard-1]{meta='title="config/auth.php"'}
:::

Then pass it to the panel using the :rust[`guard`]:go[`Guard`]:php[`guard`] method, with :rust[`without_login`]:go[`WithoutLogin`]:php[`withoutLogin`]:

::include[../../rust/examples/shop/docs/users-and-access/src/index.rs#users-and-access/index/guard-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/index/guard/panel.go#users-and-access/index/guard-2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/index/guard-2]{meta='title="app/Providers/AdminPanelProvider.php"'}

The panel asks the guard who the user is on each request, then checks your access rule. A guest goes to [your application's login page](login.md#using-your-applications-login-page). When the guard returns another user in the same session, the session gets another ID and CSRF token, as after a login. What your application keeps in it stays. The [activity log](../resources/activity-log.md#logins) has one login for each session of a user.

:rust[The guard may load another type of user than your session guard. The panel then takes that type, as in `Panel<Employee>`.]:go[The guard may load another type of user than your session does. The panel then takes that type, as in `halogen.Panel[models.Employee]`.]:php[The guard may load another model than your session guard. Name its provider in `config/auth.php`.]

### Logging out of another guard

**Log out** ends the session and leads to your login page. If your guard reads something outside the session, such as a token in a cookie of its own, the user is still logged in and comes straight back. Let your login page end that token, or listen for :rust[`LoggedOut`]:go[`LoggedOut`]:php[Laravel's `Logout`] event and revoke it there.

### What another guard leaves out

Some features belong to Laravel's session guard, so the :rust[application doesn't start]:go[application doesn't start]:php[panel's test and `php artisan halogen:doctor` refuse the panel] if you add them beside :rust[`guard`]:go[`Guard`]:php[a guard of another kind]. They are the panel's own login page, [logging in without a password](login.md#logging-in-without-a-password), [social login](social-login.md), [passkey login](multi-factor-authentication.md#sign-in-with-a-passkey), [password resets](password-reset.md), [registration](registration.md):rust[, [email verification](registration.md#email-verification)], [impersonation](impersonation.md), the [idle timeout](login.md#idle-timeout) and the [login lifetime](login.md#login-lifetime). The [profile](profile.md) doesn't show the form that changes the password, nor the devices.

The rest works as it does for any user, [second factors](multi-factor-authentication.md) and [account deletion](profile.md#delete-the-account) included. When the panel asks a user without a password to [confirm it's them](profile.md#what-counts-as-a-confirmation), it looks for a recent login. :rust[Call `record_login` where your application logs the user in.]:go[Call `accounts.RecordLogin` where your application logs the user in.]:php[Dispatch Laravel's `Login` event where your application logs the user in, as in `event(new Login('employees', $user, false))`.] Otherwise this user can't confirm.

## Several stores in one panel

If your users work for more than one store, [tenancy](tenancy.md) keeps the records of each store apart. You may then let users open a store themselves, give each store its own domain and [charge for it](tenant-domains-and-billing.md).

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Access rule | `Panel::new` | `halogen.NewPanel` | `accessFor` | Decide who may open the panel. |
| Refusal | `Access::deny` | `auth.Deny`, `auth.DenyWithStatus`, `auth.DenyAsNotFound` | `Response::deny`, `Response::denyWithStatus`, `Response::denyAsNotFound` | Refuse a user with a reason. |
| Everyone | `any_user` | | | Let in every user who logs in. |
| Guard | `guard` | `Guard` | `guard` | Log users in with a guard of your application's. |
