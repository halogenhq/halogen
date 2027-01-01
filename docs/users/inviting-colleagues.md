---
title: Inviting Colleagues
description: Create an account for a colleague and email them an invitation, so that they choose their own password.
---

## Introduction

You may let an admin add colleagues from the panel. The admin enters a name, an email address and a role. The colleague then gets an email, chooses a password and logs in. Nobody else ever knows the password.

The invitation uses the panel's [password reset](password-reset.md), so turn that on first:

::include[../../rust/examples/shop/docs/users-and-access/src/password_reset.rs#users-and-access/password-reset/password-reset]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/password-reset/admin/panel.go#users-and-access/password-reset/password-reset]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/password-reset/password-reset]{meta='title="app/Providers/AdminPanelProvider.php"'}

The rest is a resource for your users and an email of your own. You find both in The Forge, our example application. Each step below links to its code.

If colleagues should create their own account instead, add a [registration page](registration.md).

## Adding a page for your team

[Create a resource](../resources/index.md) for your user model, if you don't have one yet. The form of its create page needs three fields:

- The name.
- The email address. Make it [unique](../forms/validation.md#keep-a-value-unique), so that nobody gets two accounts.
- The role, or whatever your [access rule](index.md#panel-access) checks. If the rule refuses a colleague, they can't log in and no reset link is sent to them.

Don't ask for a password. If your form has a password field for the edit page, [hide it on the create page](../forms/fields.md#showing-a-field-on-particular-pages).

In the [policy](policies.md#listing-creating-editing-and-deleting) of the resource, let only admins create and update a user. The role decides what a colleague may do, and the email address decides where their reset links go.

## Creating the account

The database needs a password, so give the account a random one that you show to nobody. [Replace the insert](../resources/lifecycle-hooks.md#creating-a-record) with the :rust[`create_record`]:go[`CreateRecordFunc`]:php[`createRecord`] method of the resource, and do this in it:

1. :rust[Create the user with `laravel::str::random(40)` as the password. Laravel hashes it when it saves the model.]:go[Create the user with `rand.Text()` of `crypto/rand` as the password, after you hash it with `hash.Make`.]:php[Set `Str::random(40)` as the password and save the user. Laravel hashes it, if your model has the `hashed` cast of Laravel's own `User`.]
2. If your panel has [several stores](tenancy.md), add the user to the one that the admin works in.
3. Send the invitation.
4. Return the user.

Save the email address in lowercase, so that `Ana@Example.com` and `ana@example.com` are one account. Then [ignore capitals on the login page](login.md#lowercase-login) as well, so that a colleague can type either one.

:rust[If the email can't be queued, the account shouldn't stay either. Use a [transaction](../resources/lifecycle-hooks.md#rolling-back-a-failed-write) for both.]:go[If the email can't be queued, the account shouldn't stay either. Use a [transaction](../resources/lifecycle-hooks.md#rolling-back-a-failed-write) for both.]:php[Halogen runs this method in a transaction, so the account isn't saved if your code fails.]

The Forge does all this in :rust[[`invitations.rs`](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/src/invitations.rs)]:go[the `invite` function of [`accounts.go`](https://github.com/halogenhq/halogen/blob/main/go/examples/demo/admin/accounts.go)]:php[the `send` method of [`Invitation.php`](https://github.com/halogenhq/halogen/blob/main/php/examples/demo/app/Notifications/Invitation.php)].

## Writing the invitation

Write a :rust[[Laravel mail](https://laravel.com/rust/docs/0.x/mail)]:go[[Laravel mail](https://laravel.com/go/docs/0.x/mail)]:php[[Laravel notification](https://laravel.com/docs/notifications)] that says who invites them and what to do:

```text
Hi Ana,

You join Shop's team as staff. Choose your password at
https://shop.example.com/admin/forgot-password
with this email address, then log in.
```

Link to the page that asks for a reset link, not to a reset link itself. A reset link only works for 60 minutes, and your colleague may read the email tomorrow.

:rust[Build the address with `url::to("/admin/forgot-password")`, and send the mail with `queue`.]:go[Build the address with `urls.To(ctx, "/admin/forgot-password")`, and send the mail with `Queue`.]:php[Build the address with `route('halogen.admin.forgot-password')`, where `admin` is the ID of your panel. Queue the notification, and call `afterCommit` on it, so that it waits until the account is saved.] It goes out from the queue, so [run a worker](../production/queues-and-files.md#running-a-queue-worker).

The colleague has no language in the panel yet, so the email is best in the language of the admin. You may also show [your logo](../panels/appearance.md#setting-the-logo-of-emails) in it.

## What the colleague sees

1. They open the link and enter their email address.
2. They get a second email, with a link that works once for 60 minutes. If it's too late, they ask for another one on the same page.
3. They choose a password and return to the login page.
4. They log in.

If your panel asks for a [verified email address](registration.md#email-verification), it asks for it after their first login. A password reset doesn't count as a verification.

If someone lost the invitation, they need no new one. "Forgot password?" on the login page opens the same page.

## Adding someone who has an account

With several stores, a colleague may already have an account in another one. They need no invitation and no second account, only a place in the store.

If the users of a panel with [tenants](tenancy.md) belong to their stores, an admin only finds those of the current store. Do this in a panel without tenants instead, where you manage all stores. Give its resource for stores a list of each store's members, and [attach](../resources/managing-relationships.md#attaching-existing-records) the person there.

This only adds the link. They keep their name, their role and their password, and the store is in their menu the next time they load a page.

## Inviting several people at once

You may add an action with a [repeater](../forms/repeater.md), where the admin enters one row for each colleague. The action [runs without a record](../actions/index.md#running-an-action-without-a-record), and calls the code that your create page uses.

Check every row before you create the first account. Refuse an address that has an account, or that is in the list twice, with a message on its row. Since each row opens an account, you may also [ask the admin for their password](../actions/modals.md#asking-for-a-password).

The Forge has this action in :rust[[`settings.rs`](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/src/admin/pages/settings.rs)]:go[[`accounts.go`](https://github.com/halogenhq/halogen/blob/main/go/examples/demo/admin/accounts.go)]:php[[`InviteStaff.php`](https://github.com/halogenhq/halogen/blob/main/php/examples/demo/app/Admin/Actions/InviteStaff.php)], called `InviteStaff`.

## Testing the invitation

Test that an admin can invite someone, that nobody else can, and that the colleague gets in with the password they chose. The Forge's tests are in :rust[[`invitations.rs`](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/tests/staff/invitations.rs)]:go[[`form_test.go`](https://github.com/halogenhq/halogen/blob/main/go/examples/demo/tests/staff/form_test.go)]:php[[`AccountsTest.php`](https://github.com/halogenhq/halogen/blob/main/php/examples/demo/tests/AccountsTest.php)].

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Password reset | `password_reset` | `PasswordReset` | `passwordReset` | Add the pages where the colleague chooses a password. |
| Your own create | `create_record` | `CreateRecordFunc` | `createRecord` | Create the account and send the invitation. |
| One account each | `unique` | `Unique` | `unique` | Refuse an email address that has an account. |
