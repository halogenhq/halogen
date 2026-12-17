---
title: Server events
description: Match a panel write, action run, account operation or broadcast to its event type and payload.
type: reference
related:
  - concepts/writes
  - testing/events-and-notifications
  - realtime/set-up
  - users-and-access/policies
prerequisites:
  - concepts/schema-and-renderers
---

Halogen's events tell your listeners about the work done through a panel. A direct call to the model package follows Laravel for Go's model events instead. [The life of a write](../concepts/writes.md) explains when the panel validates and saves the record.

## Write events

These types live in `halogenhq.dev/halogen`.

| Event | When it fires |
|---|---|
| `RecordCreated` | A create. The old values are JSON null. |
| `RecordUpdated` | A save that changes the form's values. A save that changes nothing fires none. |
| `RecordDeleted` | A delete. The changes hold the values before it. |
| `ActionRan` | A record action runs. `Action` names it. |
| `BulkActionRan` | A bulk action runs on one record. `Action` and `Batch` name the run. |
| `PageSaved` | A save of a [schema page](../pages/schema-pages.md) that changes its form's values from what `MountFunc` gave. |
| `ResourceActionRan` | A resource's action runs on no record, from one of the resource's headers or its toolbar. |
| `PageActionRan` | A header action runs on a schema page, a [custom page](../pages/custom-pages.md) or a [dashboard](../widgets/dashboards.md). |
| `PanelActionRan` | One of the panel's own actions runs: the user menu's, the tenant menu's, a multi-factor provider's, or an `action.Panel` that the panel's `Actions` adds. |

The record and record action events carry these fields:

| Field | Type | Meaning |
|---|---|---|
| `Panel` | `string` | The panel's path, such as `/admin` |
| `Resource` | `string` | The resource's slug, such as `products` |
| `Key` | `any` | The primary key, even when the URL uses a slug |
| `Actor` | `string` | The ID of the user who acted |
| `Origin` | `Origin` | What the user acted through |
| `Action` | `string` | The action's name, such as `mark-as-shipped`, on the five action events |
| `Changes` | `[]FieldChange` | The fields that changed |

`PageSaved` has `Page`, the page's path such as `website/settings`, in place of `Resource` and `Key`.

`ResourceActionRan`, `PageActionRan` and `PanelActionRan` carry no `Key` and no `Changes`. `ResourceActionRan` has `Resource`. `PageActionRan` has `Page` in place of `Resource`, as `PageSaved` does, and it's empty for the home dashboard. `PanelActionRan` has neither.

Each of the three follows the action's `Handle` once it succeeds, inside the run's transaction when it has one. A refused run, a failed one and a Precognition request fire none. A [form action](../forms/form-actions.md) fires `ActionRan` on the edit page's record, `ResourceActionRan` from a create page and `PageActionRan` from a schema page's form, with no changes: the value it sets reaches the record with the save. An action that [`ResourcesFunc`](../resources/list-page.md#add-actions-and-columns-to-every-resource) adds fires the same events as the resource's own.

A change gives the field's name in `Field` and its JSON in `Old` and `New`, both `jsontext.Value`. A hidden attribute of the model reads `[redacted]`, as does a page's `Password` field. On the create, update and page events, `Change("stock")` returns the change and whether the field is among them.

The zero `Origin` is the panel's own pages. A call to the [MCP server](../integrations/mcp-server.md#limit-the-rate) or to the [HTTP API](../integrations/http-api.md#limits-and-origin) sets its `Kind` to `schema.ActivityOriginKindMCP` or `schema.ActivityOriginKindAPI`. `Client` is the name of the access token or of the OAuth client, and `Token` the token's ID, never its secret. A write that the user approved in the assistant sets `Kind` to `schema.ActivityOriginKindAssistant`, with the ID of the conversation in `Conversation` and no client. `halogen.OriginOf(ctx)` reads the origin of a request, and of the jobs and workflows that the request dispatched.

Pass this `listeners.All` to `laravel.Options.Listeners`. When a save takes the stock to zero, the listener takes the product off the home page in the same transaction.

::include[../../../go/examples/shop/docs/reference/events/listeners/products.go#reference/events/1]{meta='title="listeners/products.go"'}

`laravel.ListenAtDispatch` runs the function as the event dispatches. Use `laravel.Listen` for work that waits for the [transaction to commit](https://laravel.com/go/docs/0.x/events#database-transactions). Once the record is saved, a listener's error is reported and the write still answers as saved. In a tenant's request, read the store's key from the context with [`tenancy.Key`](../tenancy/set-up.md#read-the-selected-store).

## Security events

These types live in the root package too, and each carries `Panel`. Halogen logs failures, a failed import's included, lockouts and refused access at warning level, and the other operations below at info level. Keep the logs that hold logins, email addresses and IP addresses private.

| Event | When it fires | Other fields |
|---|---|---|
| `LoginFailed` | The credentials or the panel's admission refuse a login | `Login`, `IP` |
| `Lockout` | A login reaches the throttle | `Login`, `IP` |
| `LoggedIn` | A sign-in, or a return with a remember cookie | `Actor`, `IP`, `Remembered` |
| `LoggedOut` | A sign-out | `Actor` |
| `PasswordResetRequested` | A reset link is asked for, an unknown address included | `Email`, `IP` |
| `PasswordReset` | A reset link replaces the password | `Actor`, `IP` |
| `AuthorizationDenied` | A member's operation is refused, on a page, over MCP or through the HTTP API | `Actor`, `Origin`, `Method`, `Path` without the query string |
| `ExportDownloaded` | An export is downloaded | `Resource`, `Actor`, `File`, empty for a streamed export |
| `ImportStarted` | An import is queued | `Resource`, `Actor`, `Rows` as an integer |
| `ImportEnded` | An import finishes, fails or is cancelled, and once more after each try again | `Resource`, `Actor`, `End`, such as `halogen.ImportEndFailed`, and the rows `Written` and `Refused` by then |

The log line of a refusal names the origin's kind and client, and leaves out the token's ID. `Remembered` is false for the login that asked for the cookie. The events of access tokens and AI clients live in package `ai`, as [Follow token and client events](../integrations/access.md#follow-token-and-client-events) shows.

Laravel for Go's own events of package `auth` fire beside these, each once. They name the user and the login, and no panel.

| In the panel | Laravel for Go's events |
|---|---|
| A login attempt | `auth.AttemptingLogin`, then `auth.LoggedIn[U]` or `auth.LoginFailed[U]` |
| A login over a limit | `auth.LoginThrottled` alone |
| A login through a provider | The same, whose `Login` is the provider and account ID, such as `github:1234` |
| A return with a remember cookie | `auth.LoggedIn[U]`, whose `Remember` is true |
| A sign-up | `auth.Registered[U]`, then `auth.LoggedIn[U]` |
| A reset | `auth.PasswordResetLinkSent[U]` once a link goes out, and `auth.PasswordReset[U]` |
| A start and a stop of impersonation | None, since nobody logged in |

`auth.LoginFailed`'s `User` is a user whom the panel denied, and nil after a wrong password.

## Account events

These types live in `halogenhq.dev/halogen/accounts`, beside the account features that dispatch them. Each carries `Panel` and `Actor` as strings. The panel logs the event and reports a listener's error. Passwords and verification codes stay out of the payload.

| Event | When it fires | Other fields |
|---|---|---|
| `Registered` | Registration creates an account | `IP` |
| `EmailChangeRequested` | A member asks for an [address change](../users-and-access/email-change.md) | None |
| `EmailChanged` | The requested address is verified | `IP` |
| `EmailChangeReverted` | The previous address's link cancels or reverses a change | `IP` |
| `ImpersonationStarted` | A member starts [acting as another user](../users-and-access/impersonation.md) | `Impersonated`, `IP` |
| `ImpersonationStopped` | A member returns to their own account | `Impersonated` |
| `PasswordConfirmed` | A [password confirmation](../users-and-access/password-confirmation.md) succeeds | `IP` |
| `PasswordConfirmationFailed` | A password confirmation is refused | `IP` |

## Realtime events

A broadcast tells a browser what changed, and the browser reloads under its own access rules.

| Type | Private channels | Payload |
|---|---|---|
| `halogen.RecordsChanged` | The resource's and, when its key fits, each record's | `Panel`, `Tenant` when the panel has tenants, `Resource`, `Keys` of up to 100 records, `Actor`, `Deleted` |
| `halogen.DiscussionChanged` | The record's or the page's discussion | `Message`, the message's ID |

A resource's channel, such as `halogen.shops.audio.coupons`, holds the tenant's segment before the resource. A slash inside the path becomes a semicolon. A record's channel adds the primary key after a dot, and a key with a dot or another character that a channel can't hold leaves the resource's channel alone. [Notification broadcasts](../../shared/broadcasts.md) go to the recipient.

## Testing events

Install `eventtest.New(client)` before sending the request, then use `halogentest.AssertWriteEvent`, `AssertActionEvent` or `AssertSecurityEvent` with a predicate over the expected type. `AssertWriteEvent` takes `PageSaved` too, and `AssertActionEvent` the three runs on no record. The fake stops the dispatch, so test the listener on its own. For channel delivery, use the broadcast fake with `AssertRecordBroadcast` or `AssertDiscussionBroadcast`.

## See also

- How-to: [Set up broadcasting](../realtime/set-up.md)
- How-to: [Keep an activity log](../resources/activity-log.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
