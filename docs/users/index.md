---
title: Introduction
description: Decide who may open your panel, and choose the login, account and store features your team needs.
type: explanation
related:
  - users/login
  - users/authorization
  - users/policies
  - users/tenancy
  - panels/index
---

## Introduction

This section covers the people who use your panel: how they log in, what each of them may do, and how to keep the records of several stores apart.

Halogen uses the users your application already has. :rust[The panel takes the same user type that your session guard loads, as in `Panel<User>`.]:go[The panel takes the same user type that your session loads, as in `halogen.Panel[models.User]`.]:php[The panel logs them in through the default guard of `config/auth.php`. To use another one, name it with the panel's `guard` method.] You tell it who may open the panel, then add the account pages your team needs. In this example, your team may also reset a forgotten password and edit their profile:

::include[../../rust/examples/shop/docs/users-and-access/src/index.rs#users-and-access/index/1]{meta='title="src/admin/mod.rs" preview="The login form of the panel, with an Email address field, a Password field with a button that reveals it, and a Remember me checkbox."'}

::include[../../go/examples/shop/docs/users-and-access/index/admin/panel.go#users-and-access/index/1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/index/1]{meta='title="app/Providers/AdminPanelProvider.php"'}

You don't write the login form. By default, every panel comes with one, and a guest sees it before any protected page.:rust[ You may [open some pages to guests](authorization.md#guest-access) or use [your application's login page](login.md#using-your-applications-login-page) instead.]:go[ You may [open some pages to guests](authorization.md#guest-access) or use [your application's login page](login.md#using-your-applications-login-page) instead.]:php[ You may use [your application's login page](login.md#using-your-applications-login-page) instead.]

## Panel access

Being logged in to your application isn't enough to open the panel. :rust[You decide who may open it, usually with a policy method.]:go[You decide who may open it, usually with a policy method.]:php[You decide who may open it, with an ability that you define on Laravel's gate.] This one lets in the admins and the staff:

::include[../../rust/examples/shop/docs/users-and-access/src/index.rs#users-and-access/index/panel-access-1]{meta='title="src/policies/admin.rs"'}

::include[../../go/examples/shop/docs/users-and-access/index/panel-access/policies/admin.go#users-and-access/index/panel-access-1]{meta='title="policies/admin.go"'}

::include[../../php/examples/shop/docs/app/Users/Team/AppServiceProvider.php#users-and-access/index/panel-access-1]{meta='title="app/Providers/AppServiceProvider.php"'}

:rust[Pass the rule to `Panel::new` when you create the panel:]:go[Pass the rule to `halogen.NewPanel` when you create the panel:]:php[Pass the name of the ability to `accessFor` when you create the panel:]

::include[../../rust/examples/shop/docs/users-and-access/src/index.rs#users-and-access/index/panel-access-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/index/panel-access/admin/panel.go#users-and-access/index/panel-access-2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/AdminPanelProvider.php#users-and-access/index/panel-access-2]{meta='title="app/Providers/AdminPanelProvider.php"'}

Halogen checks the rule at login and again on every protected request. If you take a colleague off the team, they lose the panel on their next click, even with the page open.

Someone your rule refuses gets the same message at login as someone with a wrong password. The form never tells a stranger which accounts exist. :rust[Your log has [the real reason](../reference/events.md#reading-why-a-login-failed).]:go[Your log has [the real reason](../reference/events.md#reading-why-a-login-failed).]:php[Halogen dispatches an `AuthorizationDenied` event, so your application may log the real reason.]

### Explaining a refusal

A user may already be logged in through another part of your application. If your rule refuses them, the panel answers with a `403` page. You may tell them why using :rust[`Access::deny`]:go[`auth.Deny`]:php[`Response::deny`]:

::include[../../rust/examples/shop/docs/users-and-access/src/index.rs#users-and-access/index/panel-access-3]{meta='title="src/policies/admin.rs"'}

::include[../../go/examples/shop/docs/users-and-access/index/panel-access/reason/admin.go#users-and-access/index/panel-access-3]{meta='title="policies/admin.go"'}

::include[../../php/examples/shop/docs/app/Users/Refusal/AppServiceProvider.php#users-and-access/index/panel-access-3]{meta='title="app/Providers/AppServiceProvider.php"'}

:::go
To answer with another status, return `auth.DenyWithStatus`, as in `return auth.DenyWithStatus(410)`. If you would rather hide that the panel exists, `return auth.DenyAsNotFound()` answers with a `404`.
:::

:::php
To answer with another status, return `Response::denyWithStatus`, as in `Response::denyWithStatus(410)`. If you would rather hide that the panel exists, `Response::denyAsNotFound()` answers with a `404`.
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
`any_user` lets in everyone in every environment. The `halogen:doctor` command reports it everywhere except in local and testing, so replace it with a rule before you deploy.
:::
::::

### Testing the rule

It's worth having a test for this rule. Request a page as a member of the staff, then as a guest:

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/index.rs#users-and-access/index/panel-access-7]{meta='title="tests/access.rs"'}

::include[../../go/examples/shop/docs/users-and-access/index/panel-access/tests/access_test.go#users-and-access/index/panel-access-7]{meta='title="tests/access_test.go"'}

::include[../../php/examples/shop/tests/PanelAccessTest.php#users-and-access/index/panel-access-7]{meta='title="tests/Feature/PanelAccessTest.php"'}

## Deciding what each user may do

The rule above only opens the door. What a user finds inside depends on your policies. In our store the staff may ship an order, but only an admin may change a product.

- [Authorization](authorization.md) :rust[explains how the panel asks your policies, and how to hide records, fields and actions.]:go[explains how the panel asks your policies, and how to hide records, fields and actions.]:php[explains how the panel asks your policies, and how to hide records and fields.]
- [Policies](policies.md) lists the method behind each operation, such as creating or deleting a record.

## Accounts

:::rust
Each account page is one method on the panel. Add the ones your team needs:

- [Login](login.md) changes the form, its limits and its address, or hands over to your application's own login page.
- [Registration](registration.md) lets colleagues create their own account and verify their email address.
- [Password Reset](password-reset.md) emails a link to someone who forgot their password.
- [Profile](profile.md) lets users edit their details, change their password and delete their account.
- [Social Login](social-login.md) adds buttons for GitHub, Google, Microsoft and other providers.
- [Multi-Factor Authentication](multi-factor-authentication.md) asks for a code or a passkey as a second step.
- [Impersonation](impersonation.md) shows a support member the panel as a colleague sees it.
:::

:::go
Each account page is one method on the panel. Add the ones your team needs:

- [Login](login.md) changes the form, its limits and its address, or hands over to your application's own login page.
- [Registration](registration.md) lets colleagues create their own account and verify their email address.
- [Password Reset](password-reset.md) emails a link to someone who forgot their password.
- [Profile](profile.md) lets users edit their details, change their password and delete their account.
- [Social Login](social-login.md) adds buttons for GitHub, Google, Microsoft and other providers.
- [Multi-Factor Authentication](multi-factor-authentication.md) asks for a code or a passkey as a second step.
- [Impersonation](impersonation.md) shows a support member the panel as a colleague sees it.
:::

:::php
Each account page is one method on the panel. Add the ones your team needs:

- [Login](login.md) changes the form and its limits, or hands over to your application's own login page.
- [Registration](registration.md) lets colleagues create their own account and verify their email address.
- [Password Reset](password-reset.md) emails a link to someone who forgot their password.
- [Profile](profile.md) lets users edit their details, change their password and delete their account.
- [Social Login](social-login.md) adds buttons for GitHub, Google and other providers.
- [Impersonation](impersonation.md) shows a support member the panel as a colleague sees it.

Without a registration page, you create each account with the [`make:halogen-user` command](../getting-started/installation.md#creating-a-user) or in your own code.
:::

## Several stores in one panel

If your users work for more than one store, [tenancy](tenancy.md) keeps the records of each store apart.:rust[ You may then let users open a store themselves, give each store its own domain and [charge for it](tenant-domains-and-billing.md).]:go[ You may then let users open a store themselves, give each store its own domain and [charge for it](tenant-domains-and-billing.md).]

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Access rule | `Panel::new` | `halogen.NewPanel` | `accessFor` | Decide who may open the panel. |
| Refusal | `Access::deny` | `auth.Deny`, `auth.DenyWithStatus`, `auth.DenyAsNotFound` | `Response::deny`, `Response::denyWithStatus`, `Response::denyAsNotFound` | Refuse a user with a reason. |
| Everyone | `any_user` | None | None | Let in every user who logs in. |
