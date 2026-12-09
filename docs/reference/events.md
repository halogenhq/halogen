---
title: Events
description: The write, security, account, realtime and AI events that a panel dispatches, with their fields, when each fires and how to listen.
type: reference
related:
  - core-concepts/writes
  - testing/events-and-notifications
  - realtime-and-collaboration/activity-log
  - production/observability
---

A panel dispatches Laravel for Rust events at each write and at each edge of a security trail. Your `#[listener]` functions hear them as they hear any event, to keep an audit trail, notify someone or raise an alert. Every event lives in `halogen::events` unless noted, and none carries a password or a record's values beyond the changed fields of a write.

## Write events

A resource dispatches one event per record it writes, after the write and inside its database transaction when the panel has [transactions](../core-concepts/writes.md). A bulk action writes each record on its own, so it dispatches one event per record.

| Event | When |
|---|---|
| `RecordCreated` | The panel created a record. Its changes hold the value of each of the form's fields. |
| `RecordUpdated` | The panel updated a record. Its changes hold the fields whose columns the update changed. An update that changes nothing dispatches nothing. |
| `RecordDeleted` | The panel deleted a record, or moved it to the trash. Its changes hold the value each of the form's fields had. |
| `ActionRan` | The panel ran an action on a record. Its changes hold the form's fields whose columns the action changed. |
| `BulkActionRan` | The panel ran a bulk action on one of the selected records, inside that record's transaction. None for a record it skipped or that rolled back. |

Each carries:

| Field | Type | Holds |
|---|---|---|
| `panel` | `String` | The panel's path, such as `/admin` |
| `resource` | `String` | The resource's slug, such as `orders` |
| `key` | `Value` | The record's primary key, such as `42`, even when its URL uses a slug |
| `actor` | `Value` | The key of the user who wrote |
| `action` | `String` | `ActionRan` and `BulkActionRan` only: the action's wire name, such as `mark-as-shipped` |
| `changes` | `Vec<FieldChange>` | The form's fields whose columns the write changed |

A `FieldChange` holds `field`, the field's name, and `old` and `new`, its JSON values before and after. A create's `old` values are `null`, and a delete's `new` ones. A non-null value of a `PasswordHash` or `Encrypted` column, or one the model doesn't serialize, reads `[redacted]`, the constant `halogen::events::MASKED`. A `#[belongs_to_many]` field's values are the keys it links, as text.

`event.change("status")` returns one field's change as `Option<&FieldChange>`.

Only the panel's own writes dispatch these. A write your code makes through the model directly dispatches the model's events, not Halogen's.

### Listen inside the write's transaction

A listener marked `#[listener(at_dispatch)]` runs inside the write's transaction, so what it writes commits or rolls back with the record. Every other listener runs once the transaction commits. Shop takes a product off its home page when a save sells its stock out:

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

A job that a hook or an action dispatches learns who wrote, and in which panel, from the hidden context values `halogen::events::ACTOR` and `halogen::events::PANEL`, and the tenant from `halogen::tenancy::key`.

## Security events

The panel dispatches these at each edge that a security trail records, and logs each through `tracing` at the level shown. Their listeners run as they're dispatched, outside any transaction. A listener that fails is reported, and the request goes on.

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

`login` is what the user typed, such as an email address. `ip` is the client's address. `path` is the request's path without its query string. `file` is a queued export's file name, or `None` for a streamed one. `rows` is how many rows the file holds.

The Rust types are `String` for `panel`, `resource`, `login`, `ip`, `method` and `path`; `Value` for `actor`; `Option<String>` for `file`; and `u64` for `rows`.

## Account events

The account flows dispatch these, logged the same way:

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

`actor` and `impersonated` are JSON `Value` keys. `panel` and `ip` are `String`.

## AI events

The [AI access](../ai-and-apis/access.md) dispatches these security events, each with the user or the identity provider's issuer that acted, and the token or client acted on:

| Event | When |
|---|---|
| `AccessTokenCreated` | A user created a personal access token |
| `AccessTokenRevoked` | A token was revoked, by its user or an admin |
| `AiClientAuthorized` | A user allowed an AI client on the consent screen, or an identity provider's assertion granted one |
| `AiClientRevoked` | A connected client was revoked, which revokes its tokens |
| `AiScopeElevated` | A client gained a scope it didn't hold through a step-up: a new consent that the user allowed |
| `AiGrantRefused` | An identity provider's assertion was refused, with the reason and never the assertion |

The [activity log](../realtime-and-collaboration/activity-log.md) records every security, account and AI event beside the writes, with its actor and no record.

## Realtime events

A panel that [broadcasts](../realtime-and-collaboration/set-up.md) sends these to the browsers. Each carries identifiers and a deletion flag, since everyone on the channel receives it, and each browser reloads what it shows under its own user's policy.

| Event | Module | Channels | Fields |
|---|---|---|---|
| `RecordsChanged` | `halogen::broadcast` | `halogen.{panel}.{resource}`, and the record's own `halogen.{panel}.{resource}.{key}`, each under the write's tenant | `panel`, `tenant`, `resource`, `key`, `actor`, `deleted` |
| `DiscussionChanged` | `halogen::discussions` | The discussed record's or page's private channel | `message`, the message's ID |

`RecordsChanged` uses `String` for `panel` and `resource`, `Option<String>` for `tenant`, JSON `Value` for `key` and `actor`, and `bool` for `deleted`. `DiscussionChanged::message` is a `String`.

The channel names strip outer slashes from the panel path and replace inner slashes with `;`. A tenant adds its segment before the resource, as `halogen.admin.north-shop.orders`. A record key containing a dot or an invalid channel character has no record channel; the resource channel still receives the event.

A database notification sent with `Notification::broadcast` reaches its user's channel under the name `halogen.notification`.

## Testing events

`halogen::testing` asserts each kind: `assert_write_event` a write event, `assert_security_event` a security, account or AI event, and the broadcast fake `assert_record_broadcast`. See [Test events, notifications and realtime](../testing/events-and-notifications.md).

## See also

- Concept: [The life of a write](../core-concepts/writes.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
- How-to: [Keep an activity log](../realtime-and-collaboration/activity-log.md)
- How-to: [Trace requests and audit security](../production/observability.md)
