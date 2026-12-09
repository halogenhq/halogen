---
title: Events
description: Write, security, account, AI and realtime events, including payloads and dispatch behavior.
type: reference
related:
  - core-concepts/writes
  - testing/events-and-notifications
  - realtime-and-collaboration/activity-log
  - production/observability
---

Panel events report record writes, security decisions and account activity to Laravel for Rust listeners.

## Write events

Write events live in `halogen::events`. They identify a record by its primary key and carry changes to form columns. Only panel writes dispatch them; direct model writes dispatch the model's own events.

| Event | When |
|---|---|
| `RecordCreated` | The panel created a record. Its changes hold the value of each of the form's fields. |
| `RecordUpdated` | The panel updated a record. Its changes hold the fields whose columns the update changed. An update that changes nothing dispatches nothing. |
| `RecordDeleted` | The panel deleted a record, or moved it to the trash. Its changes hold the value each of the form's fields had. |
| `ActionRan` | The panel ran an action on a record. Its changes hold the form's fields whose columns the action changed. |
| `BulkActionRan` | The panel ran a bulk action on one of the selected records, inside that record's transaction. None for a record it skipped or that rolled back. |

A write dispatches after changing the record, inside its transaction when [panel transactions](../core-concepts/writes.md) are enabled. Bulk runs dispatch for each successful record and omit skipped or rolled-back records.

| Field | Type | Holds |
|---|---|---|
| `panel` | `String` | The panel's path, such as `/admin` |
| `resource` | `String` | The resource's slug, such as `orders` |
| `key` | `Value` | The record's primary key, such as `42`, even when its URL uses a slug |
| `actor` | `Value` | The key of the user who wrote |
| `action` | `String` | `ActionRan` and `BulkActionRan` only: the action's wire name, such as `mark-as-shipped` |
| `changes` | `Vec<FieldChange>` | The form's fields whose columns the write changed |

`FieldChange` contains `field: String`, `old: Value` and `new: Value`. Create changes have `old: null`; delete changes have `new: null`. Non-null secrets use `halogen::events::MASKED`, the string `[redacted]`: this covers `PasswordHash`, `Encrypted` and columns excluded from model serialization. A `#[belongs_to_many]` field contains related keys as strings.

Use `event.change("status")` to obtain an `Option<&FieldChange>`.

### Listen inside the write's transaction

`#[listener(at_dispatch)]` runs with the write, so database work in the listener commits or rolls back with it. Other listeners run after commit. This listener removes a sold-out product from the featured selection:

```rust,standalone_crate {title="src/listeners/products.rs"}
# use app::*;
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
# fn main() {}
```

Jobs dispatched from hooks or actions inherit hidden context: `halogen::events::ACTOR` holds the user's key and `halogen::events::PANEL` the panel path. Read the tenant with `halogen::tenancy::key`.

## Security events

Security listeners run when dispatched, outside a transaction. The panel logs each event through `tracing`; listener failures are reported without stopping the request.

| Event | When | Fields | Logged at |
|---|---|---|---|
| `LoginFailed` | A wrong password, a login no account has, a user the panel's access rule denies, or a login page's `authenticate` that refuses | `panel`, `login`, `ip` | `warn` |
| `Lockout` | A login over the throttle of its login or of its address | `panel`, `login`, `ip` | `warn` |
| `LoggedIn` | A login | `panel`, `actor`, `ip` | `info` |
| `LoggedOut` | A logout | `panel`, `actor` | `info` |
| `PasswordResetRequested` | A request for a reset link, whether or not the login has an account | `panel`, `login`, `ip` | `info` |
| `PasswordReset` | A new password set through a reset link, which logs the user's other sessions out | `panel`, `actor`, `ip` | `info` |
| `AuthorizationDenied` | A `403` to a logged-in user, or a save the policy denies, which returns to its form with a toast | `panel`, `actor`, `method`, `path` | `warn` |
| `ExportDownloaded` | A streamed export, or a queued export's file, downloaded | `panel`, `resource`, `actor`, `file` | `info` |
| `ImportStarted` | An import the panel queued | `panel`, `resource`, `actor`, `rows` | `info` |

`panel`, `resource`, `login`, `ip`, `method` and `path` are `String`. `actor` is a JSON `Value`; `file` is `Option<String>` and `rows` is `u64`. The path omits the query string. Streamed exports have no file name.

## Account events

Account flows use the same security-event dispatch and logging behavior:

| Event | When | Fields | Logged at |
|---|---|---|---|
| `Registered` | A guest signed up through the panel's [registration](../users-and-access/registration.md) | `panel`, `actor`, `ip` | `info` |
| `EmailChangeRequested` | A user asked to [change their email address](../users-and-access/email-change.md), which waits for the new address's link | `panel`, `actor` | `info` |
| `EmailChanged` | The new address was verified through its link | `panel`, `actor`, `ip` | `info` |
| `EmailChangeReverted` | The old address's link undid a change, or blocked one that waited | `panel`, `actor`, `ip` | `warn` |
| `ImpersonationStarted` | A user began to [act as another](../users-and-access/impersonation.md) | `panel`, `actor`, `impersonated`, `ip` | `warn` |
| `ImpersonationStopped` | A user stopped acting as another | `panel`, `actor`, `impersonated` | `info` |
| `PasswordConfirmed` | A user [confirmed it's them](../users-and-access/password-confirmation.md), with their password or second factor | `panel`, `actor`, `ip` | `info` |
| `PasswordConfirmationFailed` | A confirmation with a wrong password, code or passkey | `panel`, `actor`, `ip` | `warn` |

`actor` and `impersonated` are JSON keys. `panel` and `ip` are strings. Events contain identifiers, never passwords.

## AI events

[AI access](../ai-and-apis/access.md) dispatches these through `halogen::events`. `Value` below is a JSON value and `Grant` is `halogen::ai::Grant`.

| Event | Dispatched when | Payload beyond `panel: String` | Level |
|---|---|---|---|
| `AccessTokenCreated` | A user creates a personal token | `actor: Value`, `token: String`, `name: String`, `grant: Grant`, `expires_at: Timestamp` | `info` |
| `AccessTokenRevoked` | A user or administrator revokes a token | `actor: Value`, `user: Value`, `token: String` | `info` |
| `AiClientAuthorized` | Consent or an identity provider grants client access | `actor: Value`, `client: String`, `grant: Grant`, `issuer: Option<String>` | `info` |
| `AiClientRevoked` | A user or administrator revokes client access and its tokens | `actor: Value`, `user: Value`, `client: String` | `info` |
| `AiScopeElevated` | A user grants additional scopes | `actor: Value`, `client: String`, `added: Grant` | `info` |
| `AiGrantRefused` | An identity-provider grant is refused | `issuer: Option<String>`, `client: String`, `reason: String`, `ip: String` | `warn` |

`Timestamp` is `laravel::time::Timestamp`. Creation events omit token secrets; refused grants omit the assertion. The [activity log](../realtime-and-collaboration/activity-log.md) records security, account and AI events with their actor, without a record association.

## Realtime events

[Broadcasting](../realtime-and-collaboration/set-up.md) sends identifiers to subscribed browsers. Each browser reloads record data under its own user's policy.

| Event | Module | Channels | Fields |
|---|---|---|---|
| `RecordsChanged` | `halogen::broadcast` | `halogen.{panel}.{resource}`, and the record's own `halogen.{panel}.{resource}.{key}`, each under the write's tenant | `panel`, `tenant`, `resource`, `key`, `actor`, `deleted` |
| `DiscussionChanged` | `halogen::discussions` | The discussed record's or page's private channel | `message`, the message's ID |

`RecordsChanged` contains `panel: String`, `tenant: Option<String>`, `resource: String`, `key: Value`, `actor: Value` and `deleted: bool`. `DiscussionChanged::message` is a string ID.

Channel names remove outer slashes from panel paths and replace inner slashes with `;`. A tenant segment precedes the resource: `halogen.admin.north-shop.orders`. Invalid channel characters or dots in a record key prevent its record channel; the resource channel still receives the event. `Notification::broadcast` uses the event name `halogen.notification` on the recipient's channel.

## Testing events

Use `assert_write_event` for write events, `assert_security_event` for security, account and AI events, and `assert_record_broadcast` with the broadcast fake. [Test events, notifications and realtime](../testing/events-and-notifications.md) shows these assertions. [Trace requests and audit security](../production/observability.md) covers their logs.
