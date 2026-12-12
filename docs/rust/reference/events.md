---
title: Server events
description: Look up write, security, account and realtime event payloads.
type: reference
related:
  - reference/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Panel events expose writes and access decisions to your application's listeners. [The write lifecycle](../concepts/writes.md) explains their transaction boundaries. The events of personal access tokens and AI clients are on [Give clients scoped access](../integrations/access.md#follow-token-and-client-events).

## Write events

The panel's writes dispatch events that carry primary keys, even where routes use slugs. Writes of your own code to a model dispatch the framework's model events instead. Changed form attributes appear as `FieldChange { field, old, new }`: a create has null old values and a delete null new ones. Secret values read `[redacted]`, and many-to-many values are string keys.

`change(field)` returns the change of one field. Listeners registered with `#[listener(at_dispatch)]` run inside the write's transaction; other listeners run after the commit. A job that a write dispatches inherits the request's actor, panel and origin, and reads the tenant through `halogen::tenancy::key`.

| Event | When |
|---|---|
| `RecordCreated` | The panel created a record. Its changes hold the value of each of the form's fields. |
| `RecordUpdated` | The panel updated a record. Its changes hold the fields whose columns the update changed. An update that changes nothing dispatches nothing. |
| `RecordDeleted` | The panel deleted a record, or moved it to the trash. Its changes hold the value each of the form's fields had. |
| `ActionRan` | The panel ran an action on a record. Its changes hold the form's fields whose columns the action changed. |
| `BulkActionRan` | The panel ran a bulk action on one of the selected records, inside that record's transaction. None for a record it skipped or that rolled back. |

| Field | Type | Holds |
|---|---|---|
| `panel` | `String` | The panel's path, such as `/admin` |
| `resource` | `String` | The resource's slug, such as `orders` |
| `key` | `Value` | The record's primary key, such as `42`, even when its URL uses a slug |
| `actor` | `Value` | The key of the user who wrote |
| `origin` | `Origin` | Where the write comes from: `Origin::Panel` for the panel's pages, or the client that acted as the user, with its name and its token's ID |
| `action` | `String` | `ActionRan` and `BulkActionRan` only: the action's wire name, such as `mark-as-shipped` |
| `changes` | `Vec<FieldChange>` | The form's fields whose columns the write changed |

`Origin` is `Panel`, `Mcp { client, token }` for an AI client of the [MCP server](../integrations/mcp-server.md), `Api { client, token }` for a client of the [HTTP API](../integrations/http-api.md), or `Assistant` for the panel's [assistant](../integrations/assistant.md). `Origin::current()` reads the origin of the request or job that runs, `Origin::Panel` outside one. A token's ID names the credential, never its secret.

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

## Security events

Security events log through `tracing` before their listeners run. A listener's error is reported without failing the request. Paths leave out query strings; actor keys are JSON values, file names optional strings and row counts unsigned integers. Restrict who reads the logs that keep these identifiers.

| Event | When | Fields | Logged at |
|---|---|---|---|
| `LoginFailed` | A wrong password, a login no account has, a user the panel's access rule denies, or a login page's `authenticate` that refuses | `panel`, `login`, `ip` | `warn` |
| `Lockout` | A login over the throttle of its login or of its address | `panel`, `login`, `ip` | `warn` |
| `LoggedIn` | A login | `panel`, `actor`, `ip` | `info` |
| `LoggedOut` | A logout | `panel`, `actor` | `info` |
| `PasswordResetRequested` | A request for a reset link, whether or not the login has an account | `panel`, `login`, `ip` | `info` |
| `PasswordReset` | A replacement password set through a reset link, which logs the user's other sessions out | `panel`, `actor`, `ip` | `info` |
| `AuthorizationDenied` | A `403` to a logged-in user, or a save the policy denies, which returns to its form with a toast | `panel`, `actor`, `origin`, `method`, `path` | `warn` |
| `ExportDownloaded` | A streamed export, or a queued export's file, downloaded | `panel`, `resource`, `actor`, `file` | `info` |
| `ImportStarted` | An import the panel queued | `panel`, `resource`, `actor`, `rows` | `info` |

The log line of `AuthorizationDenied` names its origin's kind and its client's name, never the token's ID.

## Account events

Account events follow the same dispatch and logging rules. Actor and impersonated keys are JSON values; panel and IP fields are strings. No event carries a password.

| Event | When | Fields | Logged at |
|---|---|---|---|
| `Registered` | A guest signed up through the panel's [registration](../users-and-access/registration.md) | `panel`, `actor`, `ip` | `info` |
| `EmailChangeRequested` | A user asked to [change their email address](../users-and-access/email-change.md), which waits for the requested address's link | `panel`, `actor` | `info` |
| `EmailChanged` | The requested address was verified through its link | `panel`, `actor`, `ip` | `info` |
| `EmailChangeReverted` | The old address's link undid a change, or blocked one that waited | `panel`, `actor`, `ip` | `warn` |
| `ImpersonationStarted` | A user began to [act as another](../users-and-access/impersonation.md) | `panel`, `actor`, `impersonated`, `ip` | `warn` |
| `ImpersonationStopped` | A user stopped acting as another | `panel`, `actor`, `impersonated` | `info` |
| `PasswordConfirmed` | A user [confirmed it's them](../users-and-access/password-confirmation.md), with their password or second factor | `panel`, `actor`, `ip` | `info` |
| `PasswordConfirmationFailed` | A confirmation with a wrong password, code or passkey | `panel`, `actor`, `ip` | `warn` |

## Realtime events

Broadcast messages identify a change, and each browser reloads what changed through its own user's policy and scope. `RecordsChanged` carries the panel, the tenant when there is one, the resource, the key, the actor and whether the record was deleted. A discussion's change carries the message's ID.

A channel's name drops the panel path's outer slashes and turns its inner slashes into semicolons. A tenant's segment comes before the resource. A record key that can't name a channel falls back to the resource's channel. Notifications broadcast on their recipient's channel.

| Event | Module | Channels | Fields |
|---|---|---|---|
| `RecordsChanged` | `halogen::broadcast` | `halogen.{panel}.{resource}`, and the record's own `halogen.{panel}.{resource}.{key}`, each under the write's tenant | `panel`, `tenant`, `resource`, `key`, `actor`, `deleted` |
| `DiscussionChanged` | `halogen::discussions` | The discussed record's or page's private channel | `message`, the message's ID |

## Testing events

Fake events and broadcasts, then assert with `assert_write_event`, `assert_security_event` and `assert_record_broadcast`. A fake holds back listeners, so test database and notification delivery in tests of their own. [Test events, notifications and collaboration](../testing/events-and-notifications.md) shows each.

## See also

- Testing: [Test events, notifications and collaboration](../testing/events-and-notifications.md)
- How-to: [Keep an activity log](../resources/activity-log.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
