# Events

Look up each event a panel dispatches, what it holds and when your listener runs.

## Introduction

Halogen dispatches an event when someone saves a record, runs an action, logs in, changes how they log in or downloads an export, when a background action ends and when an AI app calls a tool. You may listen to these events with an ordinary [Laravel listener](https://laravel.com/docs/13.x/events).

These events only cover work done through a panel, its API or an AI app. If your own code saves a model, Laravel dispatches the model's events instead.

## Listening for a write

Suppose you want to take a product off your home page when it sells out. This listener runs when someone changes a record in the panel. It acts only when the change sets a product's stock to zero:

```php title="app/Listeners/UnfeatureSoldOutProduct.php"
use App\Models\Product;
use Halogen\Events\RecordUpdated;

final class UnfeatureSoldOutProduct
{
    public function handle(RecordUpdated $event): void
    {
        $product = $event->record;
        if ($product instanceof Product && isset($event->changes['stock']) && $product->stock === 0 && $product->featured) {
            $product->forceFill(['featured' => false])->save();
        }
    }
}
```

Laravel finds the listener in `app/Listeners` by the type of its `handle` method. The events are in the `Halogen\Events` namespace.

### Choosing when a listener runs

By default, a listener waits until the save is complete. This suits an email, which you can't take back. If the listener fails, Halogen reports the error and the record stays saved.

The user waits for the listener too. For slow work, such as a call to another service, implement `ShouldQueue`, and your queue worker runs it.

If your code must succeed or fail together with the save, use a [hook](../resources/lifecycle-hooks.md). It runs inside the [transaction](../getting-started/how-it-works.md#using-a-transaction) of the save.

## Write events

Halogen dispatches these events after a change to your data:

| Event | Sent when |
|---|---|
| `RecordCreated` | Someone creates a record. Its changes hold every attribute. |
| `RecordUpdated` | A save on the edit page or a record page changes the record. Restoring and reordering a record send it too. |
| `RecordDeleted` | Someone deletes a record, for good or into the trash. |
| `ActionRan` | Someone runs an action on a record. |
| `BulkActionRan` | A bulk action runs on a record. Each selected record sends its own event, except the skipped ones. |
| `ResourceActionRan` | Someone runs a resource's action that has no record. |
| `PageActionRan` | Someone runs an action of a page or a dashboard, or one in the user menu. |
| `PageSaved` | Someone saves a page with a form of its own, such as your store settings. |

An action in a form sends the action event of its page. The form itself isn't saved.

One more event is rare. `FilesNotDeleted` tells you that a record is gone, but some of its files couldn't be deleted. Its `files` hold their paths, by field.

The built-in bulk actions send the record events in place of `BulkActionRan`. Deleting ten records sends `RecordDeleted` ten times.

### What a write event holds

Every write event says where the change was made and who made it. The other fields depend on the event:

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

### Reading a change

Look for the attribute's name in `changes`. A name that isn't there didn't change. The value is the one that the database stores, so an enum is its backing value and a date is text. To read it as your model casts it, use `record`.

The changes leave out what your model lists in `$hidden`, such as a password. They also leave out the password fields in the items of a related repeater. `PageSaved` holds names alone, and an action event never holds what the user typed in its modal. The other attributes of `record` are still within reach, so take care what you write to a log.

### Reading the origin

The origin tells you whether the user clicked in the panel, or who or what worked in their name:

| Origin | The change came from |
|---|---|
| `null` | The panel's own pages. |
| `ActivityOriginKind::Mcp` | An AI app, with its name and the ID of its token. |
| `ActivityOriginKind::Api` | The HTTP API, with the client's name and the ID of its token. |
| `ActivityOriginKind::Assistant` | The panel's assistant, with the ID of the conversation. |
| `ActivityOriginKind::Impersonation` | The panel's own pages, while another user [acts as them](../users/impersonation.md). It has the ID of that other user. |

You may read the origin anywhere in your code with `Origin::current()`. A queued job keeps the origin of the request that started it. The `kind` is the one in the table, `client` and `token` hold the name and the ID, and `impersonator` holds the ID of the other user.

## Security events

Halogen writes a line to your log around logins, permissions and files. For a login, Laravel already has an event, so listen to that one. It comes from every login of your application, while Halogen logs those of a panel alone:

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

### Reading why a login failed

The login page gives everyone the same answer, so that a stranger can't find out who has an account. Your log tells you the real reason:

| In the log | What happened |
|---|---|
| `Panel login failed` alone | The password is wrong, or nobody has that login, social account or passkey. |
| `Panel authorization denied`, then `Panel login failed` | The user is who they say, but your [access rule](../users/index.md#panel-access) refuses them. |

If a colleague says that their password doesn't work, look for their address in the log. If your access rule refused them, their password is fine, so give them the role your rule asks for.

Someone who logs in with a passkey or another service types no address, so the `login` of that line is `null`.

### Reading a second factor

`SecondFactorChanged` and `SecondFactorFailed` name the factor: `app`, `email` or `passkey`. After a wrong recovery code, it is `recovery_code`. A [factor of your own](../users/multi-factor-authentication.md) has the ID you gave it when it fails. Its own actions turn it on, so dispatch `SecondFactorChanged` there yourself.

`isRepeated` is true if the same login had a wrong answer before. To email the user about a failed second step, skip those, so that they get one email for each login.

### Account events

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

### Token and AI app events

These events cover [access tokens](../ai-and-api/access-tokens.md), [connected apps](../ai-and-api/oauth.md) and what an app or the [assistant](../ai-and-api/assistant.md) does in the panel. None of them holds the token itself:

| Event | Sent when | Holds |
|---|---|---|
| `AccessTokenCreated` | A user creates a token. | `actor`, `token`, `name`, `abilities`, `tenants`, `expiresAt`, `ip` |
| `AccessTokenRevoked` | Someone revokes a token, or a password reset ends it. | `actor`, `user`, `token`, `name`, `ip` |
| `AiClientAuthorized` | A user connects an app. | `actor`, `client`, `name`, `abilities`, `tenants`, `issuer`, `ip` |
| `AiClientRevoked` | Someone disconnects an app, or a password reset does. | `actor`, `user`, `client`, `name`, `ip` |
| `AiScopeElevated` | A user gives an app more access than it had. | `actor`, `client`, `name`, `added`, `tenants`, `ip` |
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

## Queued action events

A [queued action](../actions/queued-actions.md) goes on after the page is back, so these events tell you when its work begins and how it went. Use them to send an alert when a long run fails, or to keep a list of past runs:

| Event | Sent when |
|---|---|
| `QueuedActionStarted` | The first job of the action begins, and its user may still use the panel. |
| `QueuedActionEnded` | Every job has run, or the user cancelled the action. |

An action that is cancelled before its first job, or whose user lost access while it waited, sends `QueuedActionEnded` alone. One that is refused because it [runs already](../actions/queued-actions.md#without-overlapping) sends neither.

If the user is deleted before the action has ended, no `QueuedActionEnded` follows. If you keep a list of past runs, treat one that started long ago and has no end as stopped.

Both events hold the same fields, and the second adds how the action ended:

| Property | Holds |
|---|---|
| `run` | The ID of the run, the same in both events. It is a ULID, so it also tells you when the user started the action. |
| `panel` | The panel's ID. |
| `tenant` | The tenant's key, or `null`. |
| `resource` | The resource's class, or `null` for an action of a page. |
| `page` | The page's class, for an action of a page. |
| `action`, `label` | The action's name, and the label that the user saw. |
| `actor` | The key of the user who ran it. |
| `records` | How many records it runs on, or `0` for an action that takes none. |
| `succeeded` | In `QueuedActionEnded`, how many of them it ran on. The others were skipped or failed. |
| `end` | In `QueuedActionEnded`, `QueuedActionEnd::Finished`, `Failed` or `Cancelled`. |

The [origin](#reading-the-origin) tells you where the user ran it. Read it in your listener with `Origin::current()`.

An action has failed when the notification to its user is a red one. If it skipped some records and ran on the rest, it has finished. Neither event holds what the user typed in the action's dialog. If a listener fails, Halogen reports it and the action goes on.

## Realtime events

If your panel [updates itself](../panels/realtime.md), Halogen also broadcasts these events to the browsers of your team:

| Event | Sent when | Holds |
|---|---|---|
| `Halogen\Events\RecordsChanged` | Records of a resource change. | `panel`, `tenant`, `resource`, `keys`, `actor`, `deleted` |
| `Halogen\Events\DiscussionChanged` | Someone posts, edits or removes a message. | `message` |

One `RecordsChanged` names up to 100 records. The [broadcasts page](../shared/broadcasts.md) lists the channels.

## Testing an event

You may check that a request sent an event with these helpers. See [testing events](../testing/actions-and-accounts.md#events-and-notifications) for full examples.

| To check | Helper |
|---|---|
| Any event | Laravel's `Event::fake` and `Event::assertDispatched` |
| A changed record, on the broadcast | `assertRecordBroadcast` |
