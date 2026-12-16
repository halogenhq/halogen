---
title: Server events
description: Match a panel write, account operation or broadcast to its event type and payload.
type: reference
related:
  - concepts/writes
  - testing/events-and-notifications
  - realtime/set-up
  - users-and-access/policies
prerequisites:
  - concepts/schema-and-renderers
---

Use Halogen events to react to work done through a panel. Direct calls to the model package follow Laravel's model event path. [The life of a write](../concepts/writes.md) explains when the panel validates and saves the record.

## Write events

The following types live in `halogenhq.dev/halogen`. Each carries `Panel` (a path such as `/admin`), `Resource` (the slug), `Key` (the primary key as `any`), `Actor` (the user's string identifier) and `Changes` (a slice of `FieldChange`). A product's key is its ID even when its URL uses a slug.

| Event | When it fires |
|---|---|
| `RecordCreated` | Creation. The old field values are JSON null. |
| `RecordUpdated` | A save changes form values. An unchanged save emits no update. |
| `RecordDeleted` | Deletion. The changes describe the values before deletion. |
| `ActionRan` | A record action runs. `Action` identifies the command. |
| `BulkActionRan` | A bulk action runs on one record. `Action` and `Batch` identify the work. |

Each change gives the field name in `Field` and its JSON in `Old` and `New`, both `jsontext.Value`. Hidden model attributes use `[redacted]`. On create and update events, `Change("stock")` returns the change and a boolean indicating whether the field is present.

Pass the following `listeners.All` to `laravel.Options.Listeners`. When a save takes stock to zero, the listener removes the product from the home page in the same transaction.

::include[../../../go/examples/shop/docs/reference/events/listeners/products.go#reference/events/1]{meta='title="listeners/products.go"'}

`laravel.ListenAtDispatch` runs the function during dispatch. Use `laravel.Listen` for work that should wait for the [transaction to commit](https://laravel.com/go/docs/0.x/events#database-transactions). A listener's error once the record is saved is reported, and the write answers as saved. In a tenant request, read the store key from the context with [`tenancy.Key`](../tenancy/set-up.md#read-the-selected-store).

## Security events

These types also live in the root package. Each includes `Panel`. Halogen logs failures, lockouts and access denials at warning level and the other operations below at info level. Keep logs containing logins, email addresses and IP addresses private.

| Event | Trigger | Other fields |
|---|---|---|
| `LoginFailed` | Refused credentials or panel admission | `Login`, `IP` |
| `Lockout` | Login throttle reached | `Login`, `IP` |
| `LoggedIn` | Successful sign-in, or a return with a remember cookie | `Actor`, `IP`, `Remembered` |
| `LoggedOut` | Sign-out | `Actor` |
| `PasswordResetRequested` | Reset link requested, including an unknown address | `Email`, `IP` |
| `PasswordReset` | Password replaced through a reset link | `Actor`, `IP` |
| `AuthorizationDenied` | A member's operation was refused, on a page or through the [HTTP API](../integrations/http-api.md#limits-and-origin) | `Actor`, `Method`, `Path` without the query string |
| `ExportDownloaded` | Export downloaded | `Resource`, `Actor`, `File` (empty for a stream) |
| `ImportStarted` | Import queued | `Resource`, `Actor`, `Rows` as an integer |

`Remembered` is false for the login that asked for the cookie. The events of access tokens and AI clients live in package `ai`: see [scoped access](../integrations/access.md#follow-token-and-client-events).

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

These types live in `halogenhq.dev/halogen/accounts`, beside the account features that dispatch them. They all carry `Panel` and `Actor` as strings. The panel logs the event and reports listener errors. Passwords and verification codes stay out of the payload.

| Event | Trigger | Additional fields |
|---|---|---|
| `Registered` | Account created through registration | `IP` |
| `EmailChangeRequested` | Member requested an [address change](../users-and-access/email-change.md) | None |
| `EmailChanged` | Requested address verified | `IP` |
| `EmailChangeReverted` | Previous address's link cancelled or reversed a change | `IP` |
| `ImpersonationStarted` | Member began [acting as another user](../users-and-access/impersonation.md) | `Impersonated`, `IP` |
| `ImpersonationStopped` | Member returned to their account | `Impersonated` |
| `PasswordConfirmed` | Successful [confirmation](../users-and-access/password-confirmation.md) | `IP` |
| `PasswordConfirmationFailed` | Refused confirmation | `IP` |

## Realtime events

A broadcast tells a browser what changed. The browser reloads under its own access rules.

| Type | Private channels | Payload |
|---|---|---|
| `halogen.RecordsChanged` | Resource and, when its key fits, each record | `Panel`, optional `Tenant`, `Resource`, `Keys` of up to 100 records, `Actor`, `Deleted` |
| `halogen.DiscussionChanged` | The record or page discussion | `Message`, the message ID |

A resource channel such as `halogen.shops.audio.coupons` includes the tenant segment before the resource. An inner path slash becomes a semicolon. The record channel adds the primary key after a dot. A key containing a dot or an unsupported character leaves only the resource channel. [Notification broadcasts](../../shared/broadcasts.md) go to the recipient.

## Testing events

Install `eventtest.New(client)` before sending the request. Use `halogentest.AssertWriteEvent`, `AssertActionEvent` or `AssertSecurityEvent` with a predicate over the expected type. Test the listener separately because the fake intercepts dispatch. Use the broadcast fake with `AssertRecordBroadcast` or `AssertDiscussionBroadcast` for channel delivery.

## See also

- How-to: [Set up broadcasting](../realtime/set-up.md)
- How-to: [Keep an activity log](../resources/activity-log.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
