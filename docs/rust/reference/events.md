---
title: Server events
description: Look up write, security, account, credential and realtime event payloads.
type: reference
related:
  - reference/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Panel events expose writes and access decisions to application listeners. [The write lifecycle](../concepts/writes.md) explains transaction boundaries.

## Write events

Panel writes dispatch events with primary keys, even when routes use slugs. Direct model writes use framework model events instead. Changed form attributes appear as `FieldChange { field, old, new }`: creates have null old values and deletes null resulting values. Secrets use `[redacted]`; many-to-many values are string keys.

`change(field)` returns a matching change. Dispatch-time listeners share the write transaction; ordinary listeners run after commit. Jobs inherit actor and panel context, and tenant identity is read through `halogen::tenancy::key`.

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
| `action` | `String` | `ActionRan` and `BulkActionRan` only: the action's wire name, such as `mark-as-shipped` |
| `changes` | `Vec<FieldChange>` | The form's fields whose columns the write changed |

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

Security events log through tracing before listener dispatch. Listener errors are reported without failing the request. Paths omit query strings; actor keys are JSON values, filenames optional strings and row counts unsigned integers. Restrict access to identifiers retained in logs.

| Event | When | Fields | Logged at |
|---|---|---|---|
| `LoginFailed` | A wrong password, a login no account has, a user the panel's access rule denies, or a login page's `authenticate` that refuses | `panel`, `login`, `ip` | `warn` |
| `Lockout` | A login over the throttle of its login or of its address | `panel`, `login`, `ip` | `warn` |
| `LoggedIn` | A login | `panel`, `actor`, `ip` | `info` |
| `LoggedOut` | A logout | `panel`, `actor` | `info` |
| `PasswordResetRequested` | A request for a reset link, whether or not the login has an account | `panel`, `login`, `ip` | `info` |
| `PasswordReset` | A replacement password set through a reset link, which logs the user's other sessions out | `panel`, `actor`, `ip` | `info` |
| `AuthorizationDenied` | A `403` to a logged-in user, or a save the policy denies, which returns to its form with a toast | `panel`, `actor`, `method`, `path` | `warn` |
| `ExportDownloaded` | A streamed export, or a queued export's file, downloaded | `panel`, `resource`, `actor`, `file` | `info` |
| `ImportStarted` | An import the panel queued | `panel`, `resource`, `actor`, `rows` | `info` |

## Account events

Account events use the same dispatch and logging rules. Actor and impersonated keys are JSON values; panel and IP fields are strings. Passwords are excluded.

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

## AI events

Credential events carry grant metadata without token secrets. Refused grants identify issuer and reason without the assertion. Actor-associated events can enter the activity log without a record association.

| Event | Dispatched when | Payload beyond `panel: String` | Level |
|---|---|---|---|
| `AccessTokenCreated` | A user creates a personal token | `actor: Value`, `token: String`, `name: String`, `grant: Grant`, `expires_at: Timestamp` | `info` |
| `AccessTokenRevoked` | A user or administrator revokes a token | `actor: Value`, `user: Value`, `token: String` | `info` |
| `AiClientAuthorized` | Consent or an identity provider grants client access | `actor: Value`, `client: String`, `grant: Grant`, `issuer: Option<String>` | `info` |
| `AiClientRevoked` | A user or administrator revokes client access and its tokens | `actor: Value`, `user: Value`, `client: String` | `info` |
| `AiScopeElevated` | A user grants additional scopes | `actor: Value`, `client: String`, `added: Grant` | `info` |
| `AiGrantRefused` | An identity-provider grant is refused | `issuer: Option<String>`, `client: String`, `reason: String`, `ip: String` | `warn` |

## Realtime events

Broadcast messages identify changes so each browser reloads through its own policy and scope. `RecordsChanged` includes panel, optional tenant, resource, key, actor and deletion flag. Discussion changes carry a message ID.

Channel names strip outer path slashes and replace inner slashes with semicolons. Tenant segments precede resources. An invalid record-channel key falls back to the resource channel. Notifications broadcast on the recipient channel.

| Event | Module | Channels | Fields |
|---|---|---|---|
| `RecordsChanged` | `halogen::broadcast` | `halogen.{panel}.{resource}`, and the record's own `halogen.{panel}.{resource}.{key}`, each under the write's tenant | `panel`, `tenant`, `resource`, `key`, `actor`, `deleted` |
| `DiscussionChanged` | `halogen::discussions` | The discussed record's or page's private channel | `message`, the message's ID |

## Testing events

Use event and broadcast fakes with `assert_write_event`, `assert_security_event` and `assert_record_broadcast`. Test database and notification delivery separately when fakes suppress listeners. See [event tests](../testing/events-and-notifications.md).

## See also

- How-to: [Deploy a panel](../deployment/deployment.md)
- Testing: [Set up tests](../testing/set-up.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
