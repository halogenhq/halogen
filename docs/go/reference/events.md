---
title: Server events
description: Match a panel write, action run, account operation or broadcast to its event type and payload.
type: reference
related:
  - getting-started/how-it-works
  - testing/events-and-notifications
  - panels/realtime
  - users-and-access/policies
prerequisites:
  - getting-started/how-it-works
---

Halogen's events tell your listeners about the work done through a panel: its [writes](../../getting-started/how-it-works.md#writes), its action runs and its access decisions. A write straight through the model package dispatches Laravel Go's model events instead. The events of tokens and AI clients live in package `ai`, as [Follow token and client events](../../integrations/access.md#follow-token-and-client-events) shows.

## Write events

These types live in `halogenhq.dev/halogen`.

| Event | When it fires |
|---|---|
| `RecordCreated` | A create. Its changes hold each field of the form, each from JSON `null`. |
| `RecordUpdated` | A save that changes the form's values, with the fields that it changed. A [record page](../../resources/record-pages.md)'s save, with the page's own fields beside the form's. A restore from the trash, with no changes, and each record that a reorder moves, with its position. A save that changes nothing fires none. |
| `RecordDeleted` | A delete, a move to the trash or a delete for good. Its changes hold the values before it. |
| `FilesNotDeleted` | [Files of a deleted record](../../forms/file-upload.md#keep-or-remove-stored-files) that stay on their disk, since the disk refused to delete them or the database couldn't tell whether another record holds them. Its changes hold the paths. It follows the delete's commit. |
| `ActionRan` | A record action's run, with the form's columns that it changed and what the action reported beyond them. |
| `BulkActionRan` | A bulk action's run on one record, with its changes and what the action reported of that record. `Batch` names the run. A record that the run skipped or rolled back fires none. |
| `PageSaved` | A save of a [schema page](../../panels/pages.md#schema-pages) that changes its form's values from what `MountFunc` gave. A save that changes nothing fires none. |
| `ResourceActionRan` | A resource's action runs on no record, from one of the resource's headers or its toolbar. |
| `PageActionRan` | A header action runs on a schema page, a [custom page](../../panels/pages.md#custom-pages) or a [dashboard](../../widgets/dashboards.md). |
| `PanelActionRan` | One of the panel's own actions runs: the user menu's, the tenant menu's, a second factor's, or an `action.Panel` that the panel's `Actions` adds. |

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
| `ActionChanges` | `[]ActionChange` | What the action reported that it changed beyond the form's fields, on `ActionRan` and `BulkActionRan` |

`PageSaved` has `Page`, the page's path such as `website/settings`, in place of `Resource` and `Key`. A `Password` field, and a list whose items hold one, read `[redacted]`, and the user's current password isn't among the changes.

`ResourceActionRan`, `PageActionRan` and `PanelActionRan` carry no `Key` and no `Changes`. `ResourceActionRan` has `Resource`. `PageActionRan` has `Page` in place of `Resource`, as `PageSaved` does, empty for the home dashboard. `PanelActionRan` has neither.

An event is a write's last step. It follows the resource's after hook, such as `AfterSave`, inside the write's transaction when it has one, so a write that rolled back or that its hook refused fires none. A run on no record fires its event once the action's `Handle` succeeds. A refused run, a failed one and a Precognition request fire none.

A [form action](../../forms/field-basics.md#form-actions) fires `ActionRan` on the edit page's record, `ResourceActionRan` from a create page and `PageActionRan` from a schema page's form, with no changes, since the value that it sets reaches the record with the save. An action that [`ResourcesFunc`](../../resources/pages.md#extend-several-lists) adds fires the same events as the resource's own.

A change gives the field's name in `Field` and its JSON in `Old` and `New`, both `jsontext.Value`. A hidden attribute of the model reads `[redacted]`. On the create, update and page events, `Change("stock")` returns the change and whether the field is among them.

An action reports what it changes outside the form, such as the roles that it gives a user in another package's table, with [`action.Changed`](../../resources/activity-log.md#record-an-actions-own-changes). Each `ActionChange` gives its `Name`, its `Label` in the run's locale, and its JSON in `Old` and `New`. A secret's values read `[redacted]`, unless they are `null`. An undo puts back the fields of `Changes` alone. The activity log stores each `ActionChange` as a `FieldChange` whose `Label` it sets, after the form's changes, and a form field's `Label` stays empty.

The zero `Origin` is the panel's own pages. A call to the [MCP server](../../integrations/mcp-server.md) or to the [HTTP API](../../integrations/http-api.md) sets its `Kind` to `schema.ActivityOriginKindMCP` or `schema.ActivityOriginKindAPI`. `Client` is the name of the access token or of the OAuth client, and `Token` the token's ID, never its secret. A write that the user approved in the [assistant](../../integrations/assistant.md) sets `Kind` to `schema.ActivityOriginKindAssistant`, with the ID of the conversation in `Conversation` and no client. `halogen.OriginOf(ctx)` reads the origin of a request, and of the jobs and workflows that the request dispatched.

Pass this `listeners.All` to `laravel.Options.Listeners`. When a save takes the stock to zero, the listener takes the product off the home page in the same transaction.

::include[../../../go/examples/shop/docs/reference/events/listeners/products.go#reference/events/1]{meta='title="listeners/products.go"'}

`laravel.ListenAtDispatch` runs the function as the event dispatches, inside the write's transaction, where its error rolls the write back. `laravel.Listen` waits for the [transaction to commit](https://laravel.com/go/docs/0.x/events#database-transactions). A listener's error once the record is saved is reported, and the write answers as saved. In a tenant's request, [`tenancy.Key`](../../users-and-access/tenancy.md#read-the-selected-store) and `tenancy.ID` read the tenant from the context.

## Security events

These types live in the root package too, and each carries `Panel`. Halogen logs failures, a failed import's included, lockouts and refused access at warning level, and the other operations below at info level. It reports a listener's error without failing the request. Keep the logs that hold logins, email addresses and IP addresses private.

| Event | When it fires | Other fields |
|---|---|---|
| `LoginFailed` | The credentials or the panel's admission refuse a login | `Login`, `IP` |
| `Lockout` | A login reaches the throttle | `Login`, `IP` |
| `LoggedIn` | A sign-in, or a return with a remember cookie | `Actor`, `IP`, `Remembered` |
| `LoggedOut` | A sign-out | `Actor` |
| `PasswordResetRequested` | A reset link is asked for, an unknown address included | `Email`, `IP` |
| `PasswordReset` | A reset link replaces the password | `Actor`, `IP` |
| `AuthorizationDenied` | A member's operation is refused, on a page, over MCP, through the HTTP API or in a tool call of the assistant, or a policy refuses a save with a toast | `Actor`, `Origin`, `Method`, `Path` |
| `ExportDownloaded` | An export is downloaded | `Resource`, `Actor`, `File` |
| `ImportStarted` | An import is queued | `Resource`, `Actor`, `Rows` |
| `ImportEnded` | An import finishes, fails or is cancelled, and once more after each **Try again** | `Resource`, `Actor`, `End`, such as `halogen.ImportEndFailed`, and the rows `Written` and `Refused` by then |

`Path` leaves out the query string. A tool call's is its endpoint's, with `POST`: the panel's `/mcp`, or the conversation's `/assistant/conversations/{id}`. The log line of a refusal names the origin's kind and client, and leaves out the token's ID. `File` is empty for a streamed export. An import's counts are `int`. `Remembered` is false for the login that asked for the cookie.

Laravel Go's own events of package `auth` fire beside these, each once. They name the user and the login, and no panel.

| In the panel | Laravel Go's events |
|---|---|
| A login attempt | `auth.AttemptingLogin`, then `auth.LoggedIn[U]` or `auth.LoginFailed[U]` |
| A login over a limit | `auth.LoginThrottled` alone |
| A login through a provider | The same, whose `Login` is the provider and the account's ID, such as `github:1234` |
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
| `EmailChangeRequested` | A member asks for an [address change](../../users-and-access/profile.md#email-change) | None |
| `EmailChanged` | The requested address is verified | `IP` |
| `EmailChangeReverted` | The previous address's link cancels or reverses a change | `IP` |
| `ImpersonationStarted` | A member starts [acting as another user](../../users-and-access/impersonation.md) | `Impersonated`, `IP` |
| `ImpersonationStopped` | A member returns to their own account | `Impersonated` |
| `PasswordConfirmed` | A [password confirmation](../../users-and-access/profile.md#password-confirmation) succeeds | `IP` |
| `PasswordConfirmationFailed` | A password confirmation is refused | `IP` |
| `AccountDeleted` | A member [deletes their own account](../../users-and-access/profile.md#delete-the-account), inside the deletion's transaction | `IP` |

## Realtime events

A broadcast names what changed, and each browser reloads under its own user's policy and scope.

| Type | Private channels | Payload |
|---|---|---|
| `halogen.RecordsChanged` | The resource's, and each record's that has one | `Panel`, `Tenant` in a panel with tenants, `Resource`, `Keys` of up to 100 records, `Actor`, `Deleted` |
| `halogen.DiscussionChanged` | The record's or the page's discussion | `Message`, the message's ID |

A resource's channel is `halogen.{panel}.{resource}`, and a record's adds `.{key}`, its primary key. `{panel}` is the panel's path without its outer slashes, with each inner slash written `;`, `root` for a panel at `/`, and the host before it for a panel on a domain, as `write.example.com;admin`. In a panel with tenants, the tenant's segment follows it, as `halogen.shops.audio.coupons`. A cluster's `/` in a slug is `;` too. A key with a dot, or a character that a channel's name can't hold, leaves the resource's channel alone. [Notification broadcasts](../../shared/broadcasts.md) go to the recipient's `halogen-user.{key}`.

## Testing events

Install `eventtest.New(client)` before sending the request, then use `halogentest.AssertWriteEvent`, `AssertActionEvent` or `AssertSecurityEvent` with a predicate over the expected type. `AssertWriteEvent` takes the record events and `PageSaved`, and `AssertActionEvent` the five action events. The fake stops the dispatch, so test a listener on its own. For channel delivery, use the broadcast fake with `AssertRecordBroadcast` or `AssertDiscussionBroadcast`.

## See also

- How-to: [Set up broadcasting](../../panels/realtime.md#set-up)
- How-to: [Keep an activity log](../../resources/activity-log.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
- Reference: [Plugin registration and lifecycle](../../extending/build-a-plugin.md#write-events)
