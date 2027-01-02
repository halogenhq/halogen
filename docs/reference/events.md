---
title: Events
description: Look up each event a panel dispatches, what it holds and when your listener runs.
---

## Introduction

Halogen dispatches an event when someone saves a record, runs an action, logs in, changes how they log in or downloads an export, when a background action ends and when an AI app calls a tool. You may listen to these events with an ordinary :rust[[Laravel listener](https://laravel.com/rust/docs/0.x/events)]:go[[Laravel listener](https://laravel.com/go/docs/0.x/events)]:php[[Laravel listener](https://laravel.com/docs/13.x/events)].

These events only cover work done through a panel, its API or an AI app. If your own code saves a model, Laravel dispatches the model's events instead.

## Listening for a write

Suppose you want to take a product off your home page when it sells out. This listener runs when someone changes a record in the panel. It acts only when the change sets a product's stock to zero:

::include[../../rust/examples/shop/docs/reference/tests/samples/events.rs#reference/events/1]{meta='title="src/listeners/products.rs"'}

::include[../../go/examples/shop/docs/reference/events/listeners/products.go#reference/events/1]{meta='title="listeners/products.go"'}

::include[../../php/examples/shop/docs/app/Events/UnfeatureSoldOutProduct.php#reference/events/1]{meta='title="app/Listeners/UnfeatureSoldOutProduct.php"'}

:::rust
Laravel finds the listener by its attribute. The write events are in `halogen::events`.
:::

:::go
Pass `listeners.All` to `Listeners` in your `laravel.Options`. The write events are in the `halogen` package.
:::

:::php
Laravel finds the listener in `app/Listeners` by the type of its `handle` method. The events are in the `Halogen\Events` namespace.
:::

### Choosing when a listener runs

By default, a listener waits until the save is complete. This suits an email, which you can't take back. If the listener fails, Halogen reports the error and the record stays saved.

:::rust
With `#[listener(at_dispatch)]`, the listener runs inside the transaction of the save, if there is one. If it fails, the save is undone too. See [using a transaction](../getting-started/how-it-works.md#using-a-transaction) for when Halogen opens one.
:::

:::go
With `laravel.ListenAtDispatch`, the listener runs inside the transaction of the save, if there is one. If it fails, the save is undone too. See [using a transaction](../getting-started/how-it-works.md#using-a-transaction) for when Halogen opens one.
:::

:::php
The user waits for the listener too. For slow work, such as a call to another service, implement `ShouldQueue`, and your queue worker runs it.

If your code must succeed or fail together with the save, use a [hook](../resources/lifecycle-hooks.md). It runs inside the [transaction](../getting-started/how-it-works.md#using-a-transaction) of the save.
:::

## Write events [#write-events]

Halogen dispatches these events after a change to your data:

| Event | Sent when |
|---|---|
| `RecordCreated` | Someone creates a record. :rust[Its changes hold every field, with `null` as the old value.]:go[Its changes hold every field, with `null` as the old value.]:php[Its changes hold every attribute.] |
| `RecordUpdated` | A save on the edit page or a record page changes the record. Restoring and reordering a record send it too. |
| `RecordDeleted` | Someone deletes a record, for good or into the trash. |
| `ActionRan` | Someone runs an action on a record. |
| `BulkActionRan` | A bulk action runs on a record. Each selected record sends its own event, except the skipped ones. |
| `ResourceActionRan` | Someone runs a resource's action that has no record. |
| `PageActionRan` | Someone runs an action of a page or a dashboard:php[, or one in the user menu]. |
| `PageSaved` | Someone saves a page with a form of its own, such as your store settings:rust[, and at least one field changed]:go[, and at least one field changed]. |

:::rust
Two more events are rare. `PanelActionRan` is for an action of the panel itself, such as one in the user menu. `FilesNotDeleted` tells you that a record is gone, but some of its files couldn't be deleted. Its changes hold their paths.
:::

:::go
Two more events are rare. `PanelActionRan` is for an action of the panel itself, such as one in the user menu. `FilesNotDeleted` tells you that a record is gone, but some of its files couldn't be deleted. Its changes hold their paths.
:::

An action in a form sends the action event of its page. The form itself isn't saved.

:::php
One more event is rare. `FilesNotDeleted` tells you that a record is gone, but some of its files couldn't be deleted. Its `files` hold their paths, by field.

The built-in bulk actions send the record events in place of `BulkActionRan`. Deleting ten records sends `RecordDeleted` ten times.
:::

### What a write event holds

Every write event says where the change was made and who made it. The other fields depend on the event:

:::rust
| Field | Type | Holds |
|---|---|---|
| `panel` | `String` | The panel's path, such as `/admin`. |
| `actor` | `Value` | The ID of the user. |
| `origin` | `Origin` | [What the user worked through](#reading-the-origin). |
| `resource` | `String` | The resource's slug, such as `orders`. |
| `key` | `Value` | The record's primary key, even if its URLs use another column. |
| `title` | `Option<String>` | The record's title, as the panel shows it. It is `None` if the title is a secret column. |
| `page` | `String` | The page's path under the panel. It is empty for the home dashboard. |
| `action` | `String` | The action's name, such as `mark-as-shipped`. |
| `changes` | `Vec<FieldChange>` | Each field of the form that changed. |
| `action_changes` | `Vec<ActionChange>` | What a record or bulk action reported itself. |

`PageSaved` and `PageActionRan` have a page in place of a resource, a key and a title. `ResourceActionRan` has no key and no title, and `PanelActionRan` has only the panel, the user, the origin and the action.

`BulkActionRan` also has a `batch`. It is the same for every record of one run.
:::

:::go
| Field | Type | Holds |
|---|---|---|
| `Panel` | `string` | The panel's path, such as `/admin`. |
| `Actor` | `string` | The ID of the user. |
| `Origin` | `Origin` | [What the user worked through](#reading-the-origin). |
| `Resource` | `string` | The resource's slug, such as `orders`. |
| `Key` | `any` | The record's primary key, even if its URLs use another column. |
| `Title` | `string` | The record's title, as the panel shows it. It is empty if the title is a secret column. |
| `Page` | `string` | The page's path under the panel. It is empty for the home dashboard. |
| `Action` | `string` | The action's name, such as `mark-as-shipped`. |
| `Changes` | `[]FieldChange` | Each field of the form that changed. |
| `ActionChanges` | `[]ActionChange` | What a record or bulk action reported itself. |

`PageSaved` and `PageActionRan` have a page in place of a resource, a key and a title. `ResourceActionRan` has no key and no title, and `PanelActionRan` has only the panel, the user, the origin and the action.

`BulkActionRan` also has a `Batch`. It is the same for every record of one run.
:::

:::php
| Field | Type | Holds |
|---|---|---|
| `panel` | `string` | The panel's ID, such as `admin`. |
| `actor` | `int`, `string` or `null` | The ID of the user. |
| `resource` | `string` | The resource's class, such as `OrderResource::class`. |
| `record` | `Model` | The record itself, after the change. |
| `page` | `string` or `null` | The page's class. It is `null` for an action in the user menu. |
| `action` | `string` | The action's name, such as `mark-as-shipped`. |
| `changes` | `array` | The new values of the attributes that changed, by name. |
| `changed` | `array` | On `PageSaved`, the names of the fields that changed. |
| `actionChanges` | `array` | What a record or bulk action reported itself, on `ActionRan` and `BulkActionRan`. |
| `batch` | `string` | On `BulkActionRan`, an ID that every record of one run shares. |

`PageSaved` and `PageActionRan` have a page in place of a resource and a record. `ResourceActionRan` has no record, and `RecordDeleted` has no changes.
:::

### Reading a change

:::rust
Each change of a form holds the field's name and the values before and after. Its label is empty, because the form already knows it. To find one field, use `change`, as in the first example. It returns `None` if the field didn't change. You may call it on every event that has `changes`.

A password or another secret reads `[redacted]` unless it is `null`.

An action may change something outside the form's fields. Create the change with a name, a label and both values, and report it with `halogen::action::changed`. Call `secret` on it to hide the values, as for this key of a carrier:
:::

:::go
Each change of a form holds the field's name and the values before and after. Its label is empty, because the form already knows it. To find one field, use `Change`, as in the first example. It returns the change and whether there was one. You may call it on `RecordCreated`, `RecordUpdated` and `PageSaved`. For the other events, look through `Changes`.

A password or another secret reads `[redacted]` unless it is `null`.

An action may change something outside the form's fields. Create the change with a name, a label and both values, and report it with `action.Changed`. Call `Secret` on it to hide the values, as for this key of a carrier:
:::

::include[../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/secret]{meta='title="src/admin/actions/rotate_key.rs"'}

::include[../../go/examples/shop/docs/resources/activity-log/reorder/rotate_key.go#resources/activity-log/secret]{meta='title="admin/rotate_key.go"'}

:::rust
This works in an action that runs on a record, alone or in a selection. See [recording what an action changed](../resources/activity-log.md#record-an-actions-own-changes).
:::

:::go
This works in an action that runs on a record, alone or in a selection. See [recording what an action changed](../resources/activity-log.md#record-an-actions-own-changes).
:::

:::php
Look for the attribute's name in `changes`. A name that isn't there didn't change. The value is the one that the database stores, so an enum is its backing value and a date is text. To read it as your model casts it, use `record`.

The changes leave out what your model lists in `$hidden`, such as a password. They also leave out the password fields in the items of a related repeater. `PageSaved` holds names alone, and an action event never holds what the user typed in its modal. The other attributes of `record` are still within reach, so take care what you write to a log.
:::

### Reading the origin

The origin tells you whether the user clicked in the panel, or who or what worked in their name:

| Origin | The change came from |
|---|---|
| :rust[`Origin::Panel`]:go[An empty `Kind`]:php[`null`] | The panel's own pages. |
| :rust[`Origin::Mcp`]:go[`schema.ActivityOriginKindMCP`]:php[`ActivityOriginKind::Mcp`] | An AI app, with its name and the ID of its token. |
| :rust[`Origin::Api`]:go[`schema.ActivityOriginKindAPI`]:php[`ActivityOriginKind::Api`] | The HTTP API, with the client's name and the ID of its token. |
| :rust[`Origin::Assistant`]:go[`schema.ActivityOriginKindAssistant`]:php[`ActivityOriginKind::Assistant`] | The panel's assistant, with the ID of the conversation. |
| :rust[`Origin::Impersonation`]:go[`schema.ActivityOriginKindImpersonation`]:php[`ActivityOriginKind::Impersonation`] | The panel's own pages, while another user [acts as them](../users/impersonation.md). It has the ID of that other user. |

You may read the origin anywhere in your code with :rust[`Origin::current()`]:go[`halogen.OriginOf(ctx)`]:php[`Origin::current()`]. A queued job keeps the origin of the request that started it.:php[ The `kind` is the one in the table, `client` and `token` hold the name and the ID, and `impersonator` holds the ID of the other user.] :rust[When you match on it, add a `_` arm, since more kinds may follow.]

## Security events [#security-events]

::::rust
Halogen dispatches these events around logins, permissions and files, and writes each one to your log. Each holds the panel's path and the fields listed here:

| Event | Sent when | Holds |
|---|---|---|
| `LoginFailed` | A login is refused, for the [reason it holds](#reading-why-a-login-failed). | `login`, `reason`, `ip` |
| `SecondFactorFailed` | Someone gives a wrong code, recovery code or passkey after their password. | `actor`, `factor`, `ip`, `repeated` |
| `SecondFactorChanged` | A user turns a [second factor](../users/multi-factor-authentication.md) on or off, or adds or removes a passkey. | `actor`, `factor`, `enabled`, `ip` |
| `RecoveryCodesRegenerated` | A user replaces their recovery codes. | `actor`, `ip` |
| `Lockout` | Too many attempts stopped a login. | `login`, `ip` |
| `LoggedIn` | A user logs in, or the browser remembered them. After a login [on a page of your application](../users/login.md#using-your-applications-login-page), it comes when they first open a panel. | `actor`, `ip`, `remembered` |
| `LoggedOut` | A user logs out. | `actor` |
| `PasswordResetRequested` | Someone asks for a reset link, even if no account has the address. | `email`, `ip` |
| `PasswordReset` | A user saves a new password from the link. | `actor`, `ip` |
| `PasswordChanged` | A user changes their password on their [profile](../users/profile.md). | `actor`, `ip` |
| `LoggedOutForInactivity` | The panel [logged out an idle user](../users/login.md#idle-timeout), once their browser opens a page again. | `actor`, `ip` |
| `LoginExpired` | The panel ended [a login that lasted too long](../users/login.md#login-lifetime), once the browser opens a page again. | `actor`, `ip` |
| `OtherDevicesLoggedOut` | A user [logs out their other devices](../users/profile.md#devices). | `actor`, `ip` |
| `AuthorizationDenied` | A user who is logged in tries something they may not do. | `actor`, `origin`, `method`, `path` |
| `ExportDownloaded` | A user downloads an export. | `resource`, `actor`, `file` |
| `ImportStarted` | An import joins the queue. | `resource`, `actor`, `rows` |
| `ImportEnded` | An import finishes, fails or is cancelled. | `resource`, `actor`, `end`, `written`, `refused` |

`LoginFailed`, `SecondFactorFailed`, `Lockout` and `AuthorizationDenied` are logged as warnings, and so is an import that failed. The others are logged as information. If one of your listeners fails, the user's request still succeeds. None of these events holds a password, a code or a token.

The [activity log](../resources/activity-log.md#changes-to-an-account) keeps most of them for you, so you only need a listener to do something more, such as sending an email.

The path of a denied request leaves out its query. An export that is sent straight to the browser has no `file`, because it was never stored.
::::

::::go
Halogen dispatches these events around logins, permissions and files, and writes each one to your log. Each holds the panel's path and the fields listed here:

| Event | Sent when | Holds |
|---|---|---|
| `LoginFailed` | A login is refused, for the [reason it holds](#reading-why-a-login-failed). | `Login`, `Reason`, `IP` |
| `SecondFactorFailed` | Someone gives a wrong code, recovery code or passkey after their password. | `Actor`, `Factor`, `IP`, `Repeated` |
| `SecondFactorChanged` | A user turns a [second factor](../users/multi-factor-authentication.md) on or off, or adds or removes a passkey. | `Actor`, `Factor`, `Enabled`, `IP` |
| `RecoveryCodesRegenerated` | A user replaces their recovery codes. | `Actor`, `IP` |
| `Lockout` | Too many attempts stopped a login. | `Login`, `IP` |
| `LoggedIn` | A user logs in, or the browser remembered them. After a login [on a page of your application](../users/login.md#using-your-applications-login-page), it comes when they first open a panel. | `Actor`, `IP`, `Remembered` |
| `LoggedOut` | A user logs out. | `Actor` |
| `PasswordResetRequested` | Someone asks for a reset link, even if no account has the address. | `Email`, `IP` |
| `PasswordReset` | A user saves a new password from the link. | `Actor`, `IP` |
| `PasswordChanged` | A user changes their password on their [profile](../users/profile.md). | `Actor`, `IP` |
| `LoggedOutForInactivity` | The panel [logged out an idle user](../users/login.md#idle-timeout), once their browser opens a page again. | `Actor`, `IP` |
| `LoginExpired` | The panel ended [a login that lasted too long](../users/login.md#login-lifetime), once the browser opens a page again. | `Actor`, `IP` |
| `OtherDevicesLoggedOut` | A user [logs out their other devices](../users/profile.md#devices). | `Actor`, `IP` |
| `AuthorizationDenied` | A user who is logged in tries something they may not do. | `Actor`, `Origin`, `Method`, `Path` |
| `ExportDownloaded` | A user downloads an export. | `Resource`, `Actor`, `File` |
| `ImportStarted` | An import joins the queue. | `Resource`, `Actor`, `Rows` |
| `ImportEnded` | An import finishes, fails or is cancelled. | `Resource`, `Actor`, `End`, `Written`, `Refused` |

`LoginFailed`, `SecondFactorFailed`, `Lockout` and `AuthorizationDenied` are logged as warnings, and so is an import that failed. The others are logged as information. If one of your listeners fails, the user's request still succeeds. None of these events holds a password, a code or a token.

The [activity log](../resources/activity-log.md#changes-to-an-account) keeps most of them for you, so you only need a listener to do something more, such as sending an email.

The path of a denied request leaves out its query. An export that is sent straight to the browser has no `File`, because it was never stored.
::::

::::php
Halogen writes a line to your log around logins, permissions and files. For a login, Laravel already has an event, so listen to that one. It comes from every login of your application, while Halogen logs those of a panel alone. It logs one on a page of your application when the user first opens a panel:

| Event in `Illuminate\Auth\Events` | Sent when | In the log |
|---|---|---|
| `Failed` | A login is refused. | `Panel login failed` |
| `Lockout` | Too many attempts stopped a login. | `Panel login locked out` |
| `Login` | A user logs in, or the browser remembered them. | `Panel login` |
| `Logout` | A user logs out. | `Panel logout` |
| `PasswordResetLinkSent` | A user is sent a reset link. | `Panel password reset requested` |
| `PasswordReset` | A user saves a new password from the link. | `Panel password reset` |

The others are Halogen's, in `Halogen\Events`. Each holds the panel's ID and the fields listed here:

| Event | Sent when | Holds |
|---|---|---|
| `SecondFactorFailed` | Someone gives a wrong code, recovery code or passkey after their password. | `actor`, `factor`, `ip`, `isRepeated` |
| `SecondFactorChanged` | A user turns a [second factor](../users/multi-factor-authentication.md) on or off, or adds or removes a passkey. | `actor`, `factor`, `isEnabled`, `ip` |
| `RecoveryCodesRegenerated` | A user replaces their recovery codes. | `actor`, `ip` |
| `LoggedOutForInactivity` | The panel [logged out an idle user](../users/login.md#idle-timeout), once their browser opens a page again. | `actor`, `ip` |
| `LoginExpired` | The panel ended [a login that lasted too long](../users/login.md#login-lifetime), once the browser opens a page again. | `actor`, `ip` |
| `OtherDevicesLoggedOut` | A user [logs out their other devices](../users/profile.md#devices). | `actor`, `ip` |
| `AuthorizationDenied` | A user tries something they may not do, or your access rule refuses them. | `actor`, `method`, `path` |
| `ExportDownloaded` | A user downloads an export. | `resource`, `actor`, `file` |
| `ImportStarted` | An import joins the queue. | `resource`, `actor`, `rows` |
| `ImportEnded` | An import finishes, fails or is cancelled. | `resource`, `actor`, `written`, `failed`, `end`, `tenant` |

A refused login, a lockout, a wrong second factor, a second factor that was turned off, a denied request and an import that didn't finish are logged as warnings. The others are logged as information. If a listener of one of Halogen's events fails, Halogen reports it and the user's request still succeeds.

The path of a denied request leaves out its query. The `end` of an import is `ImportEnd::Finished`, `ImportEnd::Failed` or `ImportEnd::Cancelled`.
::::

:::rust
For an example of a listener, see [watching for security events](../production/health-checks.md#watching-for-security-events).
:::

:::go
For an example of a listener, see [watching for security events](../production/health-checks.md#watching-for-security-events).
:::

### Reading why a login failed

::::rust
The login page gives everyone the same answer, so that a stranger can't find out who has an account. Your log and the event tell you the real reason:

| Reason | In the log | What happened |
|---|---|---|
| `LoginFailure::Credentials` | `credentials` | The password is wrong, or nobody has that login, social account or passkey. |
| `LoginFailure::PanelAccess` | `panel_access` | The user is who they say, but your [access rule](../users/index.md#panel-access) refuses them. |
| `LoginFailure::LoginPage` | `login_page` | A check of your own [login page](../users/login.md) refused them. |

If a colleague says that their password doesn't work, look for their address in the log. With `panel_access`, their password is fine, so give them the role your rule asks for.

Someone who logs in with a passkey types no address. For them, the login is `passkey`.
::::

::::go
The login page gives everyone the same answer, so that a stranger can't find out who has an account. Your log and the event tell you the real reason:

| Reason | In the log | What happened |
|---|---|---|
| `halogen.LoginFailureCredentials` | `credentials` | The password is wrong, or nobody has that login, social account or passkey. |
| `halogen.LoginFailurePanelAccess` | `panel_access` | The user is who they say, but your [access rule](../users/index.md#panel-access) refuses them. |
| `halogen.LoginFailureLoginPage` | `login_page` | A check of your own [login page](../users/login.md) refused them. |

If a colleague says that their password doesn't work, look for their address in the log. With `panel_access`, their password is fine, so give them the role your rule asks for.

Someone who logs in with a passkey types no address. For them, the login is `passkey`.
::::

::::php
The login page gives everyone the same answer, so that a stranger can't find out who has an account. Your log tells you the real reason:

| In the log | What happened |
|---|---|
| `Panel login failed` alone | The password is wrong, or nobody has that login, social account or passkey. |
| `Panel authorization denied`, then `Panel login failed` | The user is who they say, but your [access rule](../users/index.md#panel-access) refuses them. |

If a colleague says that their password doesn't work, look for their address in the log. If your access rule refused them, their password is fine, so give them the role your rule asks for.

Someone who logs in with a passkey or another service types no address, so the `login` of that line is `null`.
::::

### Reading a second factor

`SecondFactorChanged` and `SecondFactorFailed` name the factor: `app`, `email` or `passkey`. After a wrong recovery code, it is `recovery_code`. A [factor of your own](../users/multi-factor-authentication.md) has the ID you gave it when it fails. Its own actions turn it on, so dispatch `SecondFactorChanged` there yourself.

:rust[`repeated`]:go[`Repeated`]:php[`isRepeated`] is true if the same login had a wrong answer before. To email the user about a failed second step, skip those, so that they get one email for each login.

### Account events

::::rust
These events cover changes to a user's own account. They are in `halogen::events` too. Each holds the panel and the user as `actor`:

| Event | Sent when | Also holds |
|---|---|---|
| `Registered` | Someone signs up. | `ip` |
| `EmailChangeRequested` | A user asks to change their email address. | `ip` |
| `EmailChanged` | The user confirms the address. | `ip` |
| `EmailChangeReverted` | The user cancels the change or takes it back. | `ip` |
| `PasswordConfirmed` | A user confirms their password before a protected step. | `ip` |
| `PasswordConfirmationFailed` | The password they gave was wrong. | `ip` |
| `ImpersonationStarted` | An admin starts to act as a colleague. | `impersonated`, `ip` |
| `ImpersonationStopped` | The admin goes back to their own account. | `impersonated`, `ip` |
| `AccountDeleted` | A user deletes their own account. | `ip` |

`EmailChangeReverted`, `PasswordConfirmationFailed`, `ImpersonationStarted` and `AccountDeleted` are logged as warnings.
::::

::::go
These events cover changes to a user's own account. You find them in the `accounts` package. Each holds the panel and the user as `Actor`:

| Event | Sent when | Also holds |
|---|---|---|
| `Registered` | Someone signs up. | `IP` |
| `EmailChangeRequested` | A user asks to change their email address. | `IP` |
| `EmailChanged` | The user confirms the address. | `IP` |
| `EmailChangeReverted` | The user cancels the change or takes it back. | `IP` |
| `PasswordConfirmed` | A user confirms their password before a protected step. | `IP` |
| `PasswordConfirmationFailed` | The password they gave was wrong. | `IP` |
| `ImpersonationStarted` | An admin starts to act as a colleague. | `Impersonated`, `IP` |
| `ImpersonationStopped` | The admin goes back to their own account. | `Impersonated`, `IP` |
| `AccountDeleted` | A user deletes their own account. | `IP` |

Each is logged with a message of its own, such as `Panel email changed`. `EmailChangeReverted`, `PasswordConfirmationFailed`, `ImpersonationStarted` and `AccountDeleted` are logged as warnings.
::::

::::php
These events cover changes to a user's own account. Each holds the panel, the user as `actor`, and their network address as `ip`:

| Event | Sent when |
|---|---|
| `PasswordChanged` | A user changes their password on their profile. |
| `PasswordConfirmed` | A user confirms their password before a protected step. |
| `PasswordConfirmationFailed` | The password they gave was wrong. |
| `EmailChangeRequested` | A user asks to change their email address. |
| `EmailChanged` | The user confirms the address. |
| `EmailChangeReverted` | The user cancels the change or takes it back. |
| `ImpersonationStarted` | An admin starts to act as a colleague, whose ID is in `impersonated`. |
| `ImpersonationStopped` | The admin goes back to their own account. |
| `AccountDeleted` | A user deletes their own account. |

`PasswordConfirmationFailed`, `EmailChangeReverted` and `ImpersonationStarted` are logged as warnings.

Saving the profile sends `PageSaved`, since the profile is a page with a form.
::::

### Token and AI app events

These events cover [access tokens](../ai-and-api/access-tokens.md), [connected apps](../ai-and-api/oauth.md) and what an app or the [assistant](../ai-and-api/assistant.md) does in the panel. :go[All but the last one are in the `ai` package.] None of them holds the token itself:

| Event | Sent when | Holds |
|---|---|---|
| `AccessTokenCreated` | A user creates a token. | :rust[`actor`, `token`, `name`, `grant`, `expires_at`, `ip`]:go[`Actor`, `Token`, `Name`, `Grant`, `ExpiresAt`, `IP`]:php[`actor`, `token`, `name`, `abilities`, `tenants`, `expiresAt`, `ip`] |
| `AccessTokenRevoked` | Someone revokes a token, or a password reset ends it. | :rust[`actor`, `user`, `token`, `name`, `ip`]:go[`Actor`, `User`, `Token`, `Name`, `IP`]:php[`actor`, `user`, `token`, `name`, `ip`] |
| :rust[`AiClientAuthorized`]:go[`ClientAuthorized`]:php[`AiClientAuthorized`] | A user connects an app. | :rust[`actor`, `client`, `name`, `grant`, `issuer`, `ip`]:go[`Actor`, `Client`, `Name`, `Grant`, `Issuer`, `IP`]:php[`actor`, `client`, `name`, `abilities`, `tenants`, `issuer`, `ip`] |
| :rust[`AiClientRevoked`]:go[`ClientRevoked`]:php[`AiClientRevoked`] | Someone disconnects an app, or a password reset does. | :rust[`actor`, `user`, `client`, `name`, `ip`]:go[`Actor`, `User`, `Client`, `Name`, `IP`]:php[`actor`, `user`, `client`, `name`, `ip`] |
| :rust[`AiScopeElevated`]:go[`ScopeElevated`]:php[`AiScopeElevated`] | A user gives an app more access than it had. | :rust[`actor`, `client`, `name`, `added`, `ip`]:go[`Actor`, `Client`, `Name`, `Added`, `IP`]:php[`actor`, `client`, `name`, `added`, `tenants`, `ip`] |
| :rust[`AiGrantRefused`]:go[`GrantRefused`]:php[`AiGrantRefused`] | Halogen refuses a login from your [identity provider](../ai-and-api/oauth.md#enterprise). | :rust[`issuer`, `client`, `reason`, `ip`]:go[`Issuer`, `Client`, `Reason`, `IP`]:php[`issuer`, `client`, `reason`, `ip`] |
| :rust[`AiToolCalled`]:go[`halogen.AIToolCalled`]:php[`AiToolCalled`] | An AI app or the assistant calls one of the panel's [tools](../ai-and-api/mcp-server.md#ai-tools). | :rust[`actor`, `origin`, `tenant`, `tool`, `resource`, `records`, `outcome`]:go[`Actor`, `Origin`, `Tenant`, `Tool`, `Resource`, `Records`, `Outcome`]:php[`actor`, `origin`, `tenant`, `tool`, `resource`, `records`, `outcome`] |

The token and the app are given by their IDs, and :rust[`name`]:go[`Name`]:php[`name`] is what people call them. An app chooses its own name, so check the ID if you need to be sure. The :rust[`ip`]:go[`IP`]:php[`ip`] is empty if your own code creates or revokes a token outside a request. When one user revokes the access of another, the actor is the one who did it. A refused login is logged as a warning, and the others as information.

### Reading what came of a tool's call [#tool-outcomes]

The :rust[`outcome`]:go[`Outcome`]:php[`outcome`] of a tool's call is one of these:

| Outcome | What happened |
|---|---|
| :rust[`AiToolOutcome::Answered`]:go[`halogen.AIToolOutcomeAnswered`]:php[`AiToolOutcome::Answered`] | The tool read or wrote, or its action runs in the queue. |
| :rust[`AiToolOutcome::Proposed`]:go[`halogen.AIToolOutcomeProposed`]:php[`AiToolOutcome::Proposed`] | The tool asks the user first, and wrote nothing. Once they say yes, the call sends a second event. |
| :rust[`AiToolOutcome::Refused`]:go[`halogen.AIToolOutcomeRefused`]:php[`AiToolOutcome::Refused`] | The user may not do it, the record doesn't exist, or a value isn't valid. |
| :rust[`AiToolOutcome::Failed`]:go[`halogen.AIToolOutcomeFailed`]:php[`AiToolOutcome::Failed`] | Your server had an error, which is reported. |

The :rust[`records`]:go[`Records`]:php[`records`] are how many the tool read or wrote, or asks to write. The event never holds what the app sent or what it read. A call that is stopped by the [rate limit](../ai-and-api/mcp-server.md#limiting-how-often-apps-may-call) sends none.

### Laravel's own events

::::rust
Laravel dispatches its authentication events too, from `laravel::auth::events`. They don't say which panel was used:

| When a user | Laravel sends |
|---|---|
| Logs in | `AttemptingLogin`, then `LoggedIn` or `LoginFailed` |
| Is stopped after too many attempts | `LoginThrottled` alone |
| Logs in with another service | The same events, with a login such as `github:1234` |
| Comes back with "Remember me" | `LoggedIn`, with `remember` set |
| Signs up | `Registered`, then `LoggedIn` |
| Resets a password | `PasswordResetLinkSent` when the link is sent, then `PasswordReset` |
| Acts as a colleague, or goes back | `LoggedIn` both times |
::::

::::go
Laravel dispatches its authentication events too, from the `auth` package. They don't say which panel was used:

| When a user | Laravel sends |
|---|---|
| Logs in | `AttemptingLogin`, then `LoggedIn` or `LoginFailed` |
| Is stopped after too many attempts | `LoginThrottled` alone |
| Logs in with another service | The same events, with a login such as `github:1234` |
| Comes back with "Remember me" | `LoggedIn`, with `Remember` set |
| Signs up | `Registered`, then `LoggedIn` |
| Resets a password | `PasswordResetLinkSent` when the link is sent, then `PasswordReset` |
| Acts as a colleague, or goes back | Nothing |
::::

::::php
The panel logs a user in through your application's guard, so your listeners hear the same events as on your own login page. They don't say which panel was used:

| When a user | Laravel sends |
|---|---|
| Logs in | `Attempting`, then `Validated`, `Login` and `Authenticated`, or `Failed` |
| Is stopped after too many attempts | `Lockout` alone |
| Logs in with another service | The same events, without credentials |
| Comes back with "Remember me" | `Login`, with `remember` set |
| Signs up | `Registered`, then `Login` |
| Confirms their email address | `Verified` |
| Acts as a colleague, or goes back | Nothing |
| Resets a password | `PasswordResetLinkSent` when the link is sent, then `PasswordReset` |
::::

## Queued action events [#queued-action-events]

A [queued action](../actions/queued-actions.md) goes on after the page is back, so these events tell you when its work begins and how it went. Use them to send an alert when a long run fails, or to keep a list of past runs:

| Event | Sent when |
|---|---|
| `QueuedActionStarted` | The first job of the action begins, and its user may still use the panel. |
| `QueuedActionEnded` | Every job has run, or the user cancelled the action. |

An action that is cancelled before its first job, or whose user lost access while it waited, sends `QueuedActionEnded` alone. One that is refused because it [runs already](../actions/queued-actions.md#without-overlapping) sends neither.

If the user is deleted before the action has ended, no `QueuedActionEnded` follows. If you keep a list of past runs, treat one that started long ago and has no end as stopped.

Both events hold the same fields, and the second adds how the action ended:

| :rust[Field]:go[Field]:php[Property] | Holds |
|---|---|
| :rust[`run`]:go[`Run`]:php[`run`] | The ID of the run, the same in both events. It is a ULID, so it also tells you when the user started the action. |
| :rust[`panel`]:go[`Panel`]:php[`panel`] | The panel's :rust[path]:go[path]:php[ID]. |
| :rust[`tenant`]:go[`Tenant`]:php[`tenant`] | :rust[The tenant, such as `Store:3`, or `None`.]:go[The tenant, such as `Store:3`, or an empty string.]:php[The tenant's key, or `null`.] |
| :rust[`resource`]:go[`Resource`]:php[`resource`] | :rust[The resource's slug, or `None` for an action of a page.]:go[The resource's slug, or an empty string for an action of a page.]:php[The resource's class, or `null` for an action of a page.] |
| :rust[`page`]:go[`Page`]:php[`page`] | The page's :rust[slug]:go[slug]:php[class], for an action of a page. |
| :rust[`action`, `label`]:go[`Action`, `Label`]:php[`action`, `label`] | The action's name, and the label that the user saw. |
| :rust[`actor`]:go[`Actor`]:php[`actor`] | The key of the user who ran it. |
| :rust[`records`]:go[`Records`]:php[`records`] | How many records it runs on, or `0` for an action that takes none. |
| :rust[`succeeded`]:go[`Succeeded`]:php[`succeeded`] | In `QueuedActionEnded`, how many of them it ran on. The others were skipped or failed. |
| :rust[`end`]:go[`End`]:php[`end`] | In `QueuedActionEnded`, :rust[`QueuedActionEnd::Finished`, `Failed` or `Cancelled`]:go[`QueuedActionEndFinished`, `QueuedActionEndFailed` or `QueuedActionEndCancelled`]:php[`QueuedActionEnd::Finished`, `Failed` or `Cancelled`]. |

The [origin](#reading-the-origin) tells you where the user ran it. :rust[Both events hold it as `origin`.]:go[Both events hold it as `Origin`.]:php[Read it in your listener with `Origin::current()`.]

An action has failed when the notification to its user is a red one. If it skipped some records and ran on the rest, it has finished. Neither event holds what the user typed in the action's dialog. If a listener fails, Halogen reports it and the action goes on.

## Realtime events

If your panel [updates itself](../panels/realtime.md), Halogen also broadcasts these events to the browsers of your team:

| Event | Sent when | Holds |
|---|---|---|
| :rust[`halogen::broadcast::RecordsChanged`]:go[`halogen.RecordsChanged`]:php[`Halogen\Events\RecordsChanged`] | Records of a resource change. | :rust[`panel`, `tenant`, `resource`, `keys`, `actor`, `deleted`]:go[`Panel`, `Tenant`, `Resource`, `Keys`, `Actor`, `Deleted`]:php[`panel`, `tenant`, `resource`, `keys`, `actor`, `deleted`] |
| :rust[`halogen::discussions::DiscussionChanged`]:go[`halogen.DiscussionChanged`]:php[`Halogen\Events\DiscussionChanged`] | Someone posts, edits or removes a message. | :rust[`message`]:go[`Message`]:php[`message`] |

One `RecordsChanged` names up to 100 records. The [broadcasts page](../shared/broadcasts.md) lists the channels.

## Testing an event

You may check that a request sent an event with these helpers. See [testing events](../testing/actions-and-accounts.md#events-and-notifications) for full examples.

:::rust
| To check | Helper |
|---|---|
| A write event or an action event | `assert_write_event` |
| A security, account or token event | `assert_security_event` |
| A changed record, on the broadcast | `assert_record_broadcast` |
| A changed discussion, on the broadcast | `assert_discussion_broadcast` |
:::

:::go
| To check | Helper |
|---|---|
| A write event | `AssertWriteEvent` |
| An action event | `AssertActionEvent` |
| A security, account or token event | `AssertSecurityEvent` |
| A changed record, on the broadcast | `AssertRecordBroadcast` |
| A changed discussion, on the broadcast | `AssertDiscussionBroadcast` |
:::

:::php
| To check | Helper |
|---|---|
| Any event | Laravel's `Event::fake` and `Event::assertDispatched` |
| A changed record, on the broadcast | `assertRecordBroadcast` |
:::
