# Events

Look up each event a panel dispatches, what it holds and when your listener runs.

## Introduction

Halogen dispatches an event when someone saves a record, runs an action, logs in, changes how they log in or downloads an export. You may listen to these events with an ordinary [Laravel listener](https://laravel.com/go/docs/0.x/events).

These events only cover work done through a panel, its API or an AI app. If your own code saves a model, Laravel dispatches the model's events instead.

## Listening for a write

Suppose you want to take a product off your home page when it sells out. This listener runs when someone changes a record in the panel. It acts only when the change sets a product's stock to zero:

```go title="listeners/products.go"
import (
	"context"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"

	"shop/models"
)

// All keeps the home page in step with changes to stock.
var All = []laravel.Listener{laravel.ListenAtDispatch(UnfeatureSoldOut)}

// UnfeatureSoldOut removes a sold-out product from the home page.
func UnfeatureSoldOut(ctx context.Context, e halogen.RecordUpdated) error {
	stock, changed := e.Change("stock")
	if e.Resource != "products" || !changed || string(stock.New) != "0" {
		return nil
	}
	_, err := model.Query[models.Product]().WhereEq("id", e.Key).WhereEq("featured", true).
		Update(ctx, db.Values{"featured": false})
	return err
}

```

Pass `listeners.All` to `Listeners` in your `laravel.Options`. The write events are in the `halogen` package.

### Choosing when a listener runs

By default, a listener waits until the save is complete. This suits an email, which you can't take back. If the listener fails, Halogen reports the error and the record stays saved.

With `laravel.ListenAtDispatch`, the listener runs inside the transaction of the save, if there is one. If it fails, the save is undone too. See [using a transaction](../getting-started/how-it-works.md#using-a-transaction) for when Halogen opens one.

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

### Reading a change

Each change of a form holds the field's name and the values before and after. Its label is empty, because the form already knows it. To find one field, use `Change`, as in the first example. It returns the change and whether there was one. You may call it on `RecordCreated`, `RecordUpdated` and `PageSaved`. For the other events, look through `Changes`.

A password or another secret reads `[redacted]` unless it is `null`.

An action may change something outside the form's fields. Create the change with a name, a label and both values, and report it with `action.Changed`. Call `Secret` on it to hide the values, as for this key of a carrier:

```go title="admin/rotate_key.go"
return action.Changed(ctx, action.NewChange("api_key", "Carrier API key", old, key).Secret())
```

This works in an action that runs on a record, alone or in a selection. See [recording what an action changed](../resources/activity-log.md#record-an-actions-own-changes).

### Reading the origin

The origin tells you whether the user clicked in the panel or let something else work for them:

| Origin | The change came from |
|---|---|
| An empty `Kind` | The panel's own pages. |
| `schema.ActivityOriginKindMCP` | An AI app, with its name and the ID of its token. |
| `schema.ActivityOriginKindAPI` | The HTTP API, with the client's name and the ID of its token. |
| `schema.ActivityOriginKindAssistant` | The panel's assistant, with the ID of the conversation. |

You may read the origin anywhere in your code with `halogen.OriginOf(ctx)`. A queued job keeps the origin of the request that started it.

## Security events

Halogen dispatches these events around logins, permissions and files, and writes each one to your log. Each holds the panel's path and the fields listed here:

| Event | Sent when | Holds |
|---|---|---|
| `LoginFailed` | A login is refused, for the [reason it holds](#reading-why-a-login-failed). | `Login`, `Reason`, `IP` |
| `SecondFactorFailed` | Someone gives a wrong code, recovery code or passkey after their password. | `Actor`, `Factor`, `IP` |
| `SecondFactorChanged` | A user turns a [second factor](../users/multi-factor-authentication.md) on or off, or adds or removes a passkey. | `Actor`, `Factor`, `Enabled`, `IP` |
| `RecoveryCodesRegenerated` | A user replaces their recovery codes. | `Actor`, `IP` |
| `Lockout` | Too many attempts stopped a login. | `Login`, `IP` |
| `LoggedIn` | A user logs in, or the browser remembered them. | `Actor`, `IP`, `Remembered` |
| `LoggedOut` | A user logs out. | `Actor` |
| `PasswordResetRequested` | Someone asks for a reset link, even if no account has the address. | `Email`, `IP` |
| `PasswordReset` | A user saves a new password from the link. | `Actor`, `IP` |
| `PasswordChanged` | A user changes their password on their [profile](../users/profile.md). | `Actor`, `IP` |
| `LoggedOutForInactivity` | The panel [logged out an idle user](../users/login.md#idle-timeout), once their browser opens a page again. | `Actor`, `IP` |
| `OtherDevicesLoggedOut` | A user [logs out their other devices](../users/profile.md#devices). | `Actor`, `IP` |
| `AuthorizationDenied` | A user who is logged in tries something they may not do. | `Actor`, `Origin`, `Method`, `Path` |
| `ExportDownloaded` | A user downloads an export. | `Resource`, `Actor`, `File` |
| `ImportStarted` | An import joins the queue. | `Resource`, `Actor`, `Rows` |
| `ImportEnded` | An import finishes, fails or is cancelled. | `Resource`, `Actor`, `End`, `Written`, `Refused` |

`LoginFailed`, `SecondFactorFailed`, `Lockout` and `AuthorizationDenied` are logged as warnings, and so is an import that failed. The others are logged as information. If one of your listeners fails, the user's request still succeeds. None of these events holds a password, a code or a token.

The [activity log](../resources/activity-log.md#changes-to-an-account) keeps most of them for you, so you only need a listener to do something more, such as sending an email.

The path of a denied request leaves out its query. An export that is sent straight to the browser has no `File`, because it was never stored.

For an example of a listener, see [watching for security events](../production/health-checks.md#watching-for-security-events).

### Reading why a login failed

The login page gives everyone the same answer, so that a stranger can't find out who has an account. Your log and the event tell you the real reason:

| Reason | In the log | What happened |
|---|---|---|
| `halogen.LoginFailureCredentials` | `credentials` | The password is wrong, or nobody has that login, social account or passkey. |
| `halogen.LoginFailurePanelAccess` | `panel_access` | The user is who they say, but your [access rule](../users/index.md#panel-access) refuses them. |
| `halogen.LoginFailureLoginPage` | `login_page` | A check of your own [login page](../users/login.md) refused them. |

If a colleague says that their password doesn't work, look for their address in the log. With `panel_access`, their password is fine, so give them the role your rule asks for.

Someone who logs in with a passkey types no address. For them, the login is `passkey`.

### Reading a second factor

`SecondFactorChanged` and `SecondFactorFailed` name the factor: `app`, `email` or `passkey`. After a wrong recovery code, it is `recovery_code`. A [factor of your own](../users/multi-factor-authentication.md) has the ID you gave it when it fails. Its own actions turn it on, so dispatch `SecondFactorChanged` there yourself.

### Account events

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

### Token and AI app events

These events cover [access tokens](../ai-and-api/access-tokens.md) and [connected apps](../ai-and-api/oauth.md). You find them in the `ai` package. None of them holds the token itself:

| Event | Sent when | Holds |
|---|---|---|
| `AccessTokenCreated` | A user creates a token. | `Actor`, `Token`, `Name`, `Grant`, `ExpiresAt`, `IP` |
| `AccessTokenRevoked` | Someone revokes a token, or a password reset ends it. | `Actor`, `User`, `Token`, `Name`, `IP` |
| `ClientAuthorized` | A user connects an app. | `Actor`, `Client`, `Name`, `Grant`, `Issuer`, `IP` |
| `ClientRevoked` | Someone disconnects an app, or a password reset does. | `Actor`, `User`, `Client`, `Name`, `IP` |
| `ScopeElevated` | A user gives an app more access than it had. | `Actor`, `Client`, `Name`, `Added`, `IP` |
| `GrantRefused` | Halogen refuses a login from your [identity provider](../ai-and-api/oauth.md#enterprise). | `Issuer`, `Client`, `Reason`, `IP` |

The token and the app are given by their IDs, and `Name` is what people call them. An app chooses its own name, so check the ID if you need to be sure. The `IP` is empty if your own code creates or revokes a token outside a request. When one user revokes the access of another, the actor is the one who did it. The last event is logged as a warning.

### Laravel's own events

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

## Realtime events

If your panel [updates itself](../panels/realtime.md), Halogen also broadcasts these events to the browsers of your team:

| Event | Sent when | Holds |
|---|---|---|
| `halogen.RecordsChanged` | Records of a resource change. | `Panel`, `Tenant`, `Resource`, `Keys`, `Actor`, `Deleted` |
| `halogen.DiscussionChanged` | Someone posts, edits or removes a message. | `Message` |

One `RecordsChanged` names up to 100 records. The [broadcasts page](../shared/broadcasts.md) lists the channels.

## Testing an event

You may check that a request sent an event with these helpers. See [testing events](../testing/actions-and-accounts.md#events-and-notifications) for full examples.

| To check | Helper |
|---|---|
| A write event | `AssertWriteEvent` |
| An action event | `AssertActionEvent` |
| A security, account or token event | `AssertSecurityEvent` |
| A changed record, on the broadcast | `AssertRecordBroadcast` |
| A changed discussion, on the broadcast | `AssertDiscussionBroadcast` |
