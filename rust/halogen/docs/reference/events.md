# Events

Look up each event a panel dispatches, what it holds and when your listener runs.

## Introduction

Halogen dispatches an event when someone saves a record, runs an action, logs in, changes how they log in or downloads an export, when a background action ends and when an AI app calls a tool. You may listen to these events with an ordinary [Laravel listener](https://laravel.com/rust/docs/0.x/events).

These events only cover work done through a panel, its API or an AI app. If your own code saves a model, Laravel dispatches the model's events instead.

## Listening for a write

Suppose you want to take a product off your home page when it sells out. This listener runs when someone changes a record in the panel. It acts only when the change sets a product's stock to zero:

```rs title="src/listeners/products.rs"
use halogen::events::RecordUpdated;
use laravel::event::{Event, listener};

use crate::models::Product;

/// Takes a product off the home page once a save in the panel sells its stock out.
#[listener(at_dispatch)]
pub async fn unfeature_sold_out(event: Event<RecordUpdated>) -> laravel::Result<()> {
    let sold_out = event.change("stock").is_some_and(|stock| stock.new == 0);
    let Some(key) = event
        .key
        .as_i64()
        .filter(|_| event.resource == "products" && sold_out)
    else {
        return Ok(());
    };
    let mut product = Product::find_or_fail(key).await?;
    if product.featured {
        product.update().featured(false).await?;
    }
    Ok(())
}
```

Laravel finds the listener by its attribute. The write events are in `halogen::events`.

### Choosing when a listener runs

By default, a listener waits until the save is complete. This suits an email, which you can't take back. If the listener fails, Halogen reports the error and the record stays saved.

With `#[listener(at_dispatch)]`, the listener runs inside the transaction of the save, if there is one. If it fails, the save is undone too. See [using a transaction](../getting-started/how-it-works.md#using-a-transaction) for when Halogen opens one.

## Write events

Halogen dispatches these events after a change to your data:

| Event | Sent when |
|---|---|
| `RecordCreated` | Someone creates a record. Its changes hold every field, with `null` as the old value. |
| `RecordUpdated` | A save on the edit page or a record page changes the record. Restoring and reordering a record send it too. |
| `RecordDeleted` | Someone deletes a record, for good or into the trash. |
| `ActionRan` | Someone runs an action on a record. |
| `BulkActionRan` | A bulk action runs on a record. Each selected record sends its own event, except the skipped ones. |
| `ResourceActionRan` | Someone runs a resource's action that has no record. |
| `PageActionRan` | Someone runs an action of a page or a dashboard. |
| `PageSaved` | Someone saves a page with a form of its own, such as your store settings, and at least one field changed. |

Two more events are rare. `PanelActionRan` is for an action of the panel itself, such as one in the user menu. `FilesNotDeleted` tells you that a record is gone, but some of its files couldn't be deleted. Its changes hold their paths.

An action in a form sends the action event of its page. The form itself isn't saved.

### What a write event holds

Every write event says where the change was made and who made it. The other fields depend on the event:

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

### Reading a change

Each change of a form holds the field's name and the values before and after. Its label is empty, because the form already knows it. To find one field, use `change`, as in the first example. It returns `None` if the field didn't change. You may call it on every event that has `changes`.

A password or another secret reads `[redacted]` unless it is `null`.

An action may change something outside the form's fields. Create the change with a name, a label and both values, and report it with `halogen::action::changed`. Call `secret` on it to hide the values, as for this key of a carrier:

```rs title="src/admin/actions/rotate_key.rs"
action::changed(
    ActionChange::new("api_key", "Carrier API key", old, key).secret(),
)?;
```

This works in an action that runs on a record, alone or in a selection. See [recording what an action changed](../resources/activity-log.md#record-an-actions-own-changes).

### Reading the origin

The origin tells you whether the user clicked in the panel, or who or what worked in their name:

| Origin | The change came from |
|---|---|
| `Origin::Panel` | The panel's own pages. |
| `Origin::Mcp` | An AI app, with its name and the ID of its token. |
| `Origin::Api` | The HTTP API, with the client's name and the ID of its token. |
| `Origin::Assistant` | The panel's assistant, with the ID of the conversation. |
| `Origin::Impersonation` | The panel's own pages, while another user [acts as them](../users/impersonation.md). It has the ID of that other user. |

You may read the origin anywhere in your code with `Origin::current()`. A queued job keeps the origin of the request that started it. When you match on it, add a `_` arm, since more kinds may follow.

## Security events

Halogen dispatches these events around logins, permissions and files, and writes each one to your log. Each holds the panel's path and the fields listed here:

| Event | Sent when | Holds |
|---|---|---|
| `LoginFailed` | A login is refused, for the [reason it holds](#reading-why-a-login-failed). | `login`, `reason`, `ip` |
| `SecondFactorFailed` | Someone gives a wrong code, recovery code or passkey after their password. | `actor`, `factor`, `ip`, `repeated` |
| `SecondFactorChanged` | A user turns a [second factor](../users/multi-factor-authentication.md) on or off, or adds or removes a passkey. | `actor`, `factor`, `enabled`, `ip` |
| `RecoveryCodesRegenerated` | A user replaces their recovery codes. | `actor`, `ip` |
| `Lockout` | Too many attempts stopped a login. | `login`, `ip` |
| `LoggedIn` | A user logs in, or the browser remembered them. | `actor`, `ip`, `remembered` |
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

For an example of a listener, see [watching for security events](../production/health-checks.md#watching-for-security-events).

### Reading why a login failed

The login page gives everyone the same answer, so that a stranger can't find out who has an account. Your log and the event tell you the real reason:

| Reason | In the log | What happened |
|---|---|---|
| `LoginFailure::Credentials` | `credentials` | The password is wrong, or nobody has that login, social account or passkey. |
| `LoginFailure::PanelAccess` | `panel_access` | The user is who they say, but your [access rule](../users/index.md#panel-access) refuses them. |
| `LoginFailure::LoginPage` | `login_page` | A check of your own [login page](../users/login.md) refused them. |

If a colleague says that their password doesn't work, look for their address in the log. With `panel_access`, their password is fine, so give them the role your rule asks for.

Someone who logs in with a passkey types no address. For them, the login is `passkey`.

### Reading a second factor

`SecondFactorChanged` and `SecondFactorFailed` name the factor: `app`, `email` or `passkey`. After a wrong recovery code, it is `recovery_code`. A [factor of your own](../users/multi-factor-authentication.md) has the ID you gave it when it fails. Its own actions turn it on, so dispatch `SecondFactorChanged` there yourself.

`repeated` is true if the same login had a wrong answer before. To email the user about a failed second step, skip those, so that they get one email for each login.

### Account events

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

### Token and AI app events

These events cover [access tokens](../ai-and-api/access-tokens.md), [connected apps](../ai-and-api/oauth.md) and what an app or the [assistant](../ai-and-api/assistant.md) does in the panel. None of them holds the token itself:

| Event | Sent when | Holds |
|---|---|---|
| `AccessTokenCreated` | A user creates a token. | `actor`, `token`, `name`, `grant`, `expires_at`, `ip` |
| `AccessTokenRevoked` | Someone revokes a token, or a password reset ends it. | `actor`, `user`, `token`, `name`, `ip` |
| `AiClientAuthorized` | A user connects an app. | `actor`, `client`, `name`, `grant`, `issuer`, `ip` |
| `AiClientRevoked` | Someone disconnects an app, or a password reset does. | `actor`, `user`, `client`, `name`, `ip` |
| `AiScopeElevated` | A user gives an app more access than it had. | `actor`, `client`, `name`, `added`, `ip` |
| `AiGrantRefused` | Halogen refuses a login from your [identity provider](../ai-and-api/oauth.md#enterprise). | `issuer`, `client`, `reason`, `ip` |
| `AiToolCalled` | An AI app or the assistant calls one of the panel's [tools](../ai-and-api/mcp-server.md#ai-tools). | `actor`, `origin`, `tenant`, `tool`, `resource`, `records`, `outcome` |

The token and the app are given by their IDs, and `name` is what people call them. An app chooses its own name, so check the ID if you need to be sure. The `ip` is empty if your own code creates or revokes a token outside a request. When one user revokes the access of another, the actor is the one who did it. A refused login is logged as a warning, and the others as information.

### Reading what came of a tool's call

The `outcome` of a tool's call is one of these:

| Outcome | What happened |
|---|---|
| `AiToolOutcome::Answered` | The tool read or wrote, or its action runs in the queue. |
| `AiToolOutcome::Proposed` | The tool asks the user first, and wrote nothing. Once they say yes, the call sends a second event. |
| `AiToolOutcome::Refused` | The user may not do it, the record doesn't exist, or a value isn't valid. |
| `AiToolOutcome::Failed` | Your server had an error, which is reported. |

The `records` are how many the tool read or wrote, or asks to write. The event never holds what the app sent or what it read. A call that is stopped by the [rate limit](../ai-and-api/mcp-server.md#limiting-how-often-apps-may-call) sends none.

### Laravel's own events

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

## Queued action events

A [queued action](../actions/queued-actions.md) goes on after the page is back, so these events tell you when its work begins and how it went. Use them to send an alert when a long run fails, or to keep a list of past runs:

| Event | Sent when |
|---|---|
| `QueuedActionStarted` | The first job of the action begins, and its user may still use the panel. |
| `QueuedActionEnded` | Every job has run, or the user cancelled the action. |

An action that is cancelled before its first job, or whose user lost access while it waited, sends `QueuedActionEnded` alone. One that is refused because it [runs already](../actions/queued-actions.md#without-overlapping) sends neither.

If the user is deleted before the action has ended, no `QueuedActionEnded` follows. If you keep a list of past runs, treat one that started long ago and has no end as stopped.

Both events hold the same fields, and the second adds how the action ended:

| Field | Holds |
|---|---|
| `run` | The ID of the run, the same in both events. It is a ULID, so it also tells you when the user started the action. |
| `panel` | The panel's path. |
| `tenant` | The tenant, such as `Store:3`, or `None`. |
| `resource` | The resource's slug, or `None` for an action of a page. |
| `page` | The page's slug, for an action of a page. |
| `action`, `label` | The action's name, and the label that the user saw. |
| `actor` | The key of the user who ran it. |
| `records` | How many records it runs on, or `0` for an action that takes none. |
| `succeeded` | In `QueuedActionEnded`, how many of them it ran on. The others were skipped or failed. |
| `end` | In `QueuedActionEnded`, `QueuedActionEnd::Finished`, `Failed` or `Cancelled`. |

The [origin](#reading-the-origin) tells you where the user ran it. Both events hold it as `origin`.

An action has failed when the notification to its user is a red one. If it skipped some records and ran on the rest, it has finished. Neither event holds what the user typed in the action's dialog. If a listener fails, Halogen reports it and the action goes on.

## Realtime events

If your panel [updates itself](../panels/realtime.md), Halogen also broadcasts these events to the browsers of your team:

| Event | Sent when | Holds |
|---|---|---|
| `halogen::broadcast::RecordsChanged` | Records of a resource change. | `panel`, `tenant`, `resource`, `keys`, `actor`, `deleted` |
| `halogen::discussions::DiscussionChanged` | Someone posts, edits or removes a message. | `message` |

One `RecordsChanged` names up to 100 records. The [broadcasts page](../shared/broadcasts.md) lists the channels.

## Testing an event

You may check that a request sent an event with these helpers. See [testing events](../testing/actions-and-accounts.md#events-and-notifications) for full examples.

| To check | Helper |
|---|---|
| A write event or an action event | `assert_write_event` |
| A security, account or token event | `assert_security_event` |
| A changed record, on the broadcast | `assert_record_broadcast` |
| A changed discussion, on the broadcast | `assert_discussion_broadcast` |
