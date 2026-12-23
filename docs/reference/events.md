---
title: Events
description: Look up each event a panel dispatches, what it holds and when your listener runs.
type: reference
related:
  - resources/activity-log
  - resources/lifecycle-hooks
  - production/health-checks
  - testing/actions-and-accounts
  - shared/broadcasts
api:
  rust: halogen::events
  go: halogenhq.dev/halogen.RecordUpdated
---

## Introduction

Halogen dispatches an event when someone saves a record, runs an action, logs in, changes how they log in or downloads an export. You may listen to these events with an ordinary :rust[[Laravel listener](https://laravel.com/rust/docs/0.x/events)]:go[[Laravel listener](https://laravel.com/go/docs/0.x/events)].

These events only cover work done through a panel, its API or an AI app. If your own code saves a model, Laravel dispatches the model's events instead.

## Listening for a write

Suppose you want to take a product off your home page when it sells out. This listener runs when someone changes a record in the panel. It acts only when the change sets a product's stock to zero:

::include[../../rust/examples/shop/docs/reference/tests/samples/events.rs#reference/events/1]{meta='title="src/listeners/products.rs"'}

::include[../../go/examples/shop/docs/reference/events/listeners/products.go#reference/events/1]{meta='title="listeners/products.go"'}

:::rust
Laravel finds the listener by its attribute. The write events are in `halogen::events`.
:::

:::go
Pass `listeners.All` to `Listeners` in your `laravel.Options`. The write events are in the `halogen` package.
:::

### Choosing when a listener runs

By default, a listener waits until the save is complete. This suits an email, which you can't take back. If the listener fails, Halogen reports the error and the record stays saved.

With :rust[`#[listener(at_dispatch)]`]:go[`laravel.ListenAtDispatch`], the listener runs inside the transaction of the save, if there is one. If it fails, the save is undone too. See [using a transaction](../getting-started/how-it-works.md#using-a-transaction) for when Halogen opens one.

## Write events [#write-events]

Halogen dispatches these events after a change to your data:

| Event | Sent when |
|---|---|
| `RecordCreated` | Someone creates a record. Its changes hold every field, with `null` as the old value. |
| `RecordUpdated` | A save on the edit page or a record page changes the record. Restoring and reordering a record send it too. |
| `RecordDeleted` | Someone deletes a record, for good or into the trash. |
| `FilesNotDeleted` | A record is gone, but some of its files couldn't be deleted. Its changes hold their paths. |
| `ActionRan` | Someone runs an action on a record. |
| `BulkActionRan` | A bulk action runs on a record. Each selected record sends its own event, except the skipped ones. |
| `ResourceActionRan` | Someone runs a resource's action that has no record. |
| `PageActionRan` | Someone runs an action of a page or a dashboard. |
| `PanelActionRan` | Someone runs an action of the panel itself, such as one in the user menu. |
| `PageSaved` | Someone saves a page with a form of its own, such as your store settings, and at least one field changed. |

An action in a form sends the action event of its page. The form itself isn't saved.

### What a write event holds

Every write event says where the change was made and who made it. The other fields depend on the event:

| Field | Type | Holds |
|---|---|---|
| :rust[`panel`]:go[`Panel`] | :rust[`String`]:go[`string`] | The panel's path, such as `/admin`. |
| :rust[`actor`]:go[`Actor`] | :rust[`Value`]:go[`string`] | The ID of the user. |
| :rust[`origin`]:go[`Origin`] | `Origin` | [What the user worked through](#reading-the-origin). |
| :rust[`resource`]:go[`Resource`] | :rust[`String`]:go[`string`] | The resource's slug, such as `orders`. |
| :rust[`key`]:go[`Key`] | :rust[`Value`]:go[`any`] | The record's primary key, even if its URLs use another column. |
| :rust[`page`]:go[`Page`] | :rust[`String`]:go[`string`] | The page's path under the panel. It is empty for the home dashboard. |
| :rust[`action`]:go[`Action`] | :rust[`String`]:go[`string`] | The action's name, such as `mark-as-shipped`. |
| :rust[`changes`]:go[`Changes`] | :rust[`Vec<FieldChange>`]:go[`[]FieldChange`] | Each field of the form that changed. |
| :rust[`action_changes`]:go[`ActionChanges`] | :rust[`Vec<ActionChange>`]:go[`[]ActionChange`] | What a record or bulk action reported itself. |

`PageSaved` and `PageActionRan` have a page in place of a resource and a key. `ResourceActionRan` has no key, and `PanelActionRan` has only the panel, the user, the origin and the action.

:::go
`BulkActionRan` also has a `Batch`. It is the same for every record of one run.
:::

### Reading a change

Each change of a form holds the field's name and the values before and after. Its label is empty, because the form already knows it. To find one field, use :rust[`change`]:go[`Change`], as in the first example:

:::rust
It returns `None` if the field didn't change. You may call it on every event that has `changes`.
:::

:::go
It returns the change and whether there was one. You may call it on `RecordCreated`, `RecordUpdated` and `PageSaved`. For the other events, look through `Changes`.
:::

A password or another secret reads `[redacted]` unless it is `null`.

An action may change something outside the form's fields. Create the change with a name, a label and both values, and report it with :rust[`halogen::action::changed`]:go[`action.Changed`]. Call :rust[`secret`]:go[`Secret`] on it to hide the values, as for this key of a carrier:

::include[../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/secret]{meta='title="src/admin/actions/rotate_key.rs"'}

::include[../../go/examples/shop/docs/resources/activity-log/reorder/rotate_key.go#resources/activity-log/secret]{meta='title="admin/rotate_key.go"'}

This works in an action that runs on a record, alone or in a selection. See [recording what an action changed](../resources/activity-log.md#record-an-actions-own-changes).

### Reading the origin

The origin tells you whether the user clicked in the panel or let something else work for them:

| Origin | The change came from |
|---|---|
| :rust[`Origin::Panel`]:go[An empty `Kind`] | The panel's own pages. |
| :rust[`Origin::Mcp`]:go[`schema.ActivityOriginKindMCP`] | An AI app, with its name and the ID of its token. |
| :rust[`Origin::Api`]:go[`schema.ActivityOriginKindAPI`] | The HTTP API, with the client's name and the ID of its token. |
| :rust[`Origin::Assistant`]:go[`schema.ActivityOriginKindAssistant`] | The panel's assistant, with the ID of the conversation. |

You may read the origin anywhere in your code with :rust[`Origin::current()`]:go[`halogen.OriginOf(ctx)`]. A queued job keeps the origin of the request that started it. :rust[When you match on it, add a `_` arm, since more kinds may follow.]

## Security events [#security-events]

Halogen dispatches these events around logins, permissions and files, and writes each one to your log. Each holds the panel's path and the fields listed here:

| Event | Sent when | Holds |
|---|---|---|
| `LoginFailed` | A login is refused, for the [reason it holds](#reading-why-a-login-failed). | :rust[`login`, `reason`, `ip`]:go[`Login`, `Reason`, `IP`] |
| `SecondFactorFailed` | Someone gives a wrong code, recovery code or passkey after their password. | :rust[`actor`, `factor`, `ip`]:go[`Actor`, `Factor`, `IP`] |
| `SecondFactorChanged` | A user turns a [second factor](../users/multi-factor-authentication.md) on or off, or adds or removes a passkey. | :rust[`actor`, `factor`, `enabled`, `ip`]:go[`Actor`, `Factor`, `Enabled`, `IP`] |
| `RecoveryCodesRegenerated` | A user replaces their recovery codes. | :rust[`actor`, `ip`]:go[`Actor`, `IP`] |
| `Lockout` | Too many attempts stopped a login. | :rust[`login`, `ip`]:go[`Login`, `IP`] |
| `LoggedIn` | A user logs in, or the browser remembered them. | :rust[`actor`, `ip`, `remembered`]:go[`Actor`, `IP`, `Remembered`] |
| `LoggedOut` | A user logs out. | :rust[`actor`]:go[`Actor`] |
| `PasswordResetRequested` | Someone asks for a reset link, even if no account has the address. | :rust[`email`, `ip`]:go[`Email`, `IP`] |
| `PasswordReset` | A user saves a new password from the link. | :rust[`actor`, `ip`]:go[`Actor`, `IP`] |
| `PasswordChanged` | A user changes their password on their [profile](../users/profile.md). | :rust[`actor`, `ip`]:go[`Actor`, `IP`] |
| `AuthorizationDenied` | A user who is logged in tries something they may not do. | :rust[`actor`, `origin`, `method`, `path`]:go[`Actor`, `Origin`, `Method`, `Path`] |
| `ExportDownloaded` | A user downloads an export. | :rust[`resource`, `actor`, `file`]:go[`Resource`, `Actor`, `File`] |
| `ImportStarted` | An import joins the queue. | :rust[`resource`, `actor`, `rows`]:go[`Resource`, `Actor`, `Rows`] |
| `ImportEnded` | An import finishes, fails or is cancelled. | :rust[`resource`, `actor`, `end`, `written`, `refused`]:go[`Resource`, `Actor`, `End`, `Written`, `Refused`] |

`LoginFailed`, `SecondFactorFailed`, `Lockout` and `AuthorizationDenied` are logged as warnings, and so is an import that failed. The others are logged as information. If one of your listeners fails, the user's request still succeeds. None of these events holds a password, a code or a token.

The [activity log](../resources/activity-log.md#changes-to-an-account) keeps most of them for you, so you only need a listener to do something more, such as sending an email.

The path of a denied request leaves out its query. An export that is sent straight to the browser has no :rust[`file`]:go[`File`], because it was never stored.

For an example of a listener, see [watching for security events](../production/health-checks.md#watching-for-security-events).

### Reading why a login failed

The login page gives everyone the same answer, so that a stranger can't find out who has an account. Your log and the event tell you the real reason:

| Reason | In the log | What happened |
|---|---|---|
| :rust[`LoginFailure::Credentials`]:go[`halogen.LoginFailureCredentials`] | `credentials` | The password is wrong, or nobody has that login, social account or passkey. |
| :rust[`LoginFailure::PanelAccess`]:go[`halogen.LoginFailurePanelAccess`] | `panel_access` | The user is who they say, but your [access rule](../users/index.md#panel-access) refuses them. |
| :rust[`LoginFailure::LoginPage`]:go[`halogen.LoginFailureLoginPage`] | `login_page` | A check of your own [login page](../users/login.md) refused them. |

If a colleague says that their password doesn't work, look for their address in the log. With `panel_access`, their password is fine, so give them the role your rule asks for.

Someone who logs in with a passkey types no address. For them, the login is `passkey`.

### Reading a second factor

`SecondFactorChanged` and `SecondFactorFailed` name the factor: `app`, `email` or `passkey`. After a wrong recovery code, it is `recovery_code`. A [factor of your own](../users/multi-factor-authentication.md) has the ID you gave it when it fails. Its own actions turn it on, so dispatch `SecondFactorChanged` there yourself.

### Account events

These events cover changes to a user's own account. :rust[They are in `halogen::events` too.]:go[You find them in the `accounts` package.] Each holds the panel and the user as :rust[`actor`]:go[`Actor`]:

| Event | Sent when | Also holds |
|---|---|---|
| `Registered` | Someone signs up. | :rust[`ip`]:go[`IP`] |
| `EmailChangeRequested` | A user asks to change their email address. | :rust[`ip`]:go[`IP`] |
| `EmailChanged` | The user confirms the address. | :rust[`ip`]:go[`IP`] |
| `EmailChangeReverted` | The user cancels the change or takes it back. | :rust[`ip`]:go[`IP`] |
| `PasswordConfirmed` | A user confirms their password before a protected step. | :rust[`ip`]:go[`IP`] |
| `PasswordConfirmationFailed` | The password they gave was wrong. | :rust[`ip`]:go[`IP`] |
| `ImpersonationStarted` | An admin starts to act as a colleague. | :rust[`impersonated`, `ip`]:go[`Impersonated`, `IP`] |
| `ImpersonationStopped` | The admin goes back to their own account. | :rust[`impersonated`, `ip`]:go[`Impersonated`, `IP`] |
| `AccountDeleted` | A user deletes their own account. | :rust[`ip`]:go[`IP`] |

:::rust
`EmailChangeReverted`, `PasswordConfirmationFailed`, `ImpersonationStarted` and `AccountDeleted` are logged as warnings.
:::

:::go
Halogen logs them as `Panel account event`. Only `AccountDeleted` is a warning, with a message of its own.
:::

### Token and AI app events

These events cover [access tokens](../ai-and-api/access-tokens.md) and [connected apps](../ai-and-api/oauth.md). :go[You find them in the `ai` package.] None of them holds the token itself:

| Event | Sent when | Holds |
|---|---|---|
| `AccessTokenCreated` | A user creates a token. | :rust[`actor`, `token`, `name`, `grant`, `expires_at`, `ip`]:go[`Actor`, `Token`, `Name`, `Grant`, `ExpiresAt`, `IP`] |
| `AccessTokenRevoked` | Someone revokes a token. | :rust[`actor`, `user`, `token`, `name`, `ip`]:go[`Actor`, `User`, `Token`, `Name`, `IP`] |
| :rust[`AiClientAuthorized`]:go[`ClientAuthorized`] | A user connects an app. | :rust[`actor`, `client`, `name`, `grant`, `issuer`, `ip`]:go[`Actor`, `Client`, `Name`, `Grant`, `Issuer`, `IP`] |
| :rust[`AiClientRevoked`]:go[`ClientRevoked`] | Someone disconnects an app. | :rust[`actor`, `user`, `client`, `name`, `ip`]:go[`Actor`, `User`, `Client`, `Name`, `IP`] |
| :rust[`AiScopeElevated`]:go[`ScopeElevated`] | A user gives an app more access than it had. | :rust[`actor`, `client`, `name`, `added`, `ip`]:go[`Actor`, `Client`, `Name`, `Added`, `IP`] |
| :rust[`AiGrantRefused`]:go[`GrantRefused`] | Halogen refuses a login from your [identity provider](../ai-and-api/oauth.md#enterprise). | :rust[`issuer`, `client`, `reason`, `ip`]:go[`Issuer`, `Client`, `Reason`, `IP`] |

The token and the app are given by their IDs, and :rust[`name`]:go[`Name`] is what people call them. An app chooses its own name, so check the ID if you need to be sure. The :rust[`ip`]:go[`IP`] is empty if your own code creates or revokes a token outside a request. When one user revokes the access of another, the actor is the one who did it. The last event is logged as a warning.

### Laravel's own events

Laravel dispatches its authentication events too, from :rust[`laravel::auth::events`]:go[the `auth` package]. They don't say which panel was used:

| When a user | Laravel sends |
|---|---|
| Logs in | `AttemptingLogin`, then `LoggedIn` or `LoginFailed` |
| Is stopped after too many attempts | `LoginThrottled` alone |
| Logs in with another service | The same events, with a login such as `github:1234` |
| Comes back with "Remember me" | `LoggedIn`, with :rust[`remember`]:go[`Remember`] set |
| Signs up | `Registered`, then `LoggedIn` |
| Resets a password | `PasswordResetLinkSent` when the link is sent, then `PasswordReset` |
| Acts as a colleague, or goes back | :rust[`LoggedIn` both times]:go[Nothing] |

## Realtime events

If your panel [updates itself](../panels/realtime.md), Halogen also broadcasts these events to the browsers of your team:

| Event | Sent when | Holds |
|---|---|---|
| :rust[`halogen::broadcast::RecordsChanged`]:go[`halogen.RecordsChanged`] | Records of a resource change. | :rust[`panel`, `tenant`, `resource`, `keys`, `actor`, `deleted`]:go[`Panel`, `Tenant`, `Resource`, `Keys`, `Actor`, `Deleted`] |
| :rust[`halogen::discussions::DiscussionChanged`]:go[`halogen.DiscussionChanged`] | Someone posts, edits or removes a message. | :rust[`message`]:go[`Message`] |

One `RecordsChanged` names up to 100 records. The [broadcasts page](../shared/broadcasts.md) lists the channels.

## Testing an event

You may check that a request sent an event with these helpers. See [testing events](../testing/actions-and-accounts.md#events-and-notifications) for full examples.

| To check | Rust | Go |
|---|---|---|
| A write event | `assert_write_event` | `AssertWriteEvent` |
| An action event | `assert_write_event` | `AssertActionEvent` |
| A security, account or token event | `assert_security_event` | `AssertSecurityEvent` |
| A changed record, on the broadcast | `assert_record_broadcast` | `AssertRecordBroadcast` |
| A changed discussion, on the broadcast | `assert_discussion_broadcast` | `AssertDiscussionBroadcast` |
