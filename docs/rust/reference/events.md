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

Use `halogen::events` to observe [panel writes](../concepts/writes.md), action runs and access decisions. Direct model writes use Laravel for Rust's model events. For token and client events, see [scoped access](../integrations/access.md#follow-token-and-client-events).

## Write events

| Event | Dispatched for |
|---|---|
| `RecordCreated` | A create. Its changes hold the initial form values, each from null. |
| `RecordUpdated` | A save that changes a field, with the fields it changed. An unchanged save dispatches none. |
| `RecordDeleted` | A delete or a move to the trash, with the values before it, each to null. |
| `ActionRan` | A record action's run, with the form's columns that it changed. |
| `BulkActionRan` | A bulk run on one record, with its changes. A skipped record and a rolled-back write leave no committed event. |
| `PageSaved` | A save of a [schema page](../pages/schema-pages.md) that changes a field from what its `mount` gave, with those fields. An unchanged save dispatches none. |
| `ResourceActionRan` | A resource action's run on no record, from one of the resource's headers or its toolbar. |
| `PageActionRan` | A header action's run on a schema page, a [custom page](../pages/custom-pages.md) or a [dashboard](../widgets/dashboards.md). |
| `PanelActionRan` | A run of the panel's own action: the user menu's, the tenant menu's, a multi-factor provider's, or a `PanelAction` that `Panel::action` adds. |

| Field | Type | Meaning |
|---|---|---|
| `panel` | `String` | Panel path, for example `/admin` |
| `resource` | `String` | Resource slug, for example `orders` |
| `key` | `Value` | Primary key, even when the URL uses a slug or number |
| `actor` | `Value` | User's key |
| `origin` | `Origin` | Interface through which the user acted |
| `action` | `String` | Wire name such as `mark-as-shipped`, on the five action events only |
| `changes` | `Vec<FieldChange>` | Changed fields with their values before and after the write |

`PageSaved` has `page`, the page's slug under its cluster's, such as `website/settings`, in place of `resource` and `key`. Its `password` fields are redacted, and the user's current password isn't among them.

`ResourceActionRan`, `PageActionRan` and `PanelActionRan` carry no `key` and no `changes`. `ResourceActionRan` has `resource`. `PageActionRan` has `page` in place of `resource`, as `PageSaved` does, and it's empty for the home dashboard. `PanelActionRan` has neither.

Each of the three follows the action's `handle` once it succeeds, inside the run's transaction when it has one. A refused run, a failed one and a Precognition request dispatch none. A [form action](../forms/form-actions.md) dispatches `ActionRan` on the edit page's record, `ResourceActionRan` from a create page and `PageActionRan` from a schema page's form, with no changes: the value it sets reaches the record with the save. An action that [`Panel::resources_with`](../resources/list-page.md#add-actions-and-columns-to-every-resource) adds dispatches `ActionRan`, `BulkActionRan` or `ResourceActionRan` with no changes, since the panel can't compare what it wrote.

Use `change(field)` to find one `FieldChange { field, old, new }`. Secret values appear as `[redacted]` unless null. Many-to-many changes use related keys as strings.

`Origin::current()` reads the request or job context and defaults to `Origin::Panel`. [MCP](../integrations/mcp-server.md) and [HTTP API](../integrations/http-api.md) calls carry `Mcp { client, token }` and `Api { client, token }`. The token field contains the credential ID. The [assistant](../integrations/assistant.md)'s carry `Assistant { conversation }`, with the ID of the conversation in which the user approved the write. Queued work inherits the actor, panel and origin. Read the tenant with `halogen::tenancy::key`.

This listener takes an `Event<RecordUpdated>`. It checks for a stock change to zero on products, reads the integer primary key and removes the product from the home page if it's featured.

::include[../../../rust/examples/shop/docs/reference/tests/samples/events.rs#reference/events/1]{meta='title="src/listeners/products.rs"'}

`#[listener(at_dispatch)]` puts the listener in the write's transaction when one is active, where its error rolls the write back. Other listeners wait for commit. A listener's error once the record is saved is reported, and the write answers as saved.

## Security events

Halogen logs each security event through `tracing` before calling listeners. It reports listener errors without failing the request. All events below carry `panel`. Restrict access to logs containing logins, email addresses and IP addresses.

| Event | Trigger | Other fields | Level |
|---|---|---|---|
| `LoginFailed` | Unknown login, wrong password, refused admission or custom authentication refusal | `login`, `ip` | `warn` |
| `Lockout` | Login or address limit reached | `login`, `ip` | `warn` |
| `LoggedIn` | Successful login, or a return with a remember cookie | `actor`, `ip`, `remembered` | `info` |
| `LoggedOut` | Logout | `actor` | `info` |
| `PasswordResetRequested` | Reset link requested, including for an unknown address | `email`, `ip` | `info` |
| `PasswordReset` | Password replaced through a reset link and other sessions signed out | `actor`, `ip` | `info` |
| `AuthorizationDenied` | Signed-in user receives a `403`, a policy refuses a save with a toast, or a policy refuses a tool call of an MCP client or the assistant | `actor`, `origin`, `method`, `path` | `warn` |
| `ExportDownloaded` | Stream or queued file downloaded | `resource`, `actor`, `file` | `info` |
| `ImportStarted` | Import queued | `resource`, `actor`, `rows` | `info` |
| `ImportEnded` | Import finished, failed or cancelled, and once more after each try again | `resource`, `actor`, `end`, such as `ImportEnd::Failed`, and the rows `written` and `refused` by then | `info`, or `warn` for a failure |

The denial path omits the query string. A tool call's is the endpoint's: `{panel}/mcp`, or the conversation's `{panel}/assistant/conversations/{id}`, with `POST`. The log includes the origin kind and client name and omits the token ID. A stream has no filename. The counts of an import's rows are `u64`. `remembered` is false for the login that asked for the cookie.

Laravel's own events of `laravel::auth::events` fire beside these, each once. They name the user and the login, and no panel.

| In the panel | Laravel's events |
|---|---|
| A login attempt | `AttemptingLogin`, then `LoggedIn<U>` or `LoginFailed<U>` |
| A login over a limit | `LoginThrottled` alone |
| A login through a provider | The same, whose `login` is the provider and account ID, such as `github:1234` |
| A return with a remember cookie | `LoggedIn<U>`, whose `remember` is true |
| A sign-up | `Registered<U>`, then `LoggedIn<U>` |
| A reset | `PasswordResetLinkSent<U>` once a link goes out, and `PasswordReset<U>` |
| A start and a stop of impersonation | `LoggedIn<U>`, which a listener [tells from a login](../users-and-access/impersonation.md#keep-the-acting-session-visible) |

`LoginFailed::user` holds a user whom the panel denied, and is `None` after a wrong password.

## Account events

Account events follow the same logging and dispatch rules. Each carries `panel` and `actor`. The panel and IP are strings. Actor and impersonated keys are JSON values. Passwords stay out of the payload.

| Event | Trigger | Other fields | Level |
|---|---|---|---|
| `Registered` | Guest completes [registration](../users-and-access/registration.md) | `ip` | `info` |
| `EmailChangeRequested` | Member requests an [email change](../users-and-access/email-change.md) | None | `info` |
| `EmailChanged` | Requested address verified | `ip` | `info` |
| `EmailChangeReverted` | Link at the original address blocks or reverses a change | `ip` | `warn` |
| `ImpersonationStarted` | User starts [impersonation](../users-and-access/impersonation.md) | `impersonated`, `ip` | `warn` |
| `ImpersonationStopped` | User returns to their account | `impersonated` | `info` |
| `PasswordConfirmed` | Successful [confirmation](../users-and-access/password-confirmation.md) by password or second factor | `ip` | `info` |
| `PasswordConfirmationFailed` | Wrong password, code or passkey | `ip` | `warn` |

## Realtime events

A broadcast identifies what changed. Each browser reloads under its own user's policy and scope.

| Type | Destination | Fields |
|---|---|---|
| `halogen::broadcast::RecordsChanged` | Resource channel and, when possible, the channel of each record | `panel`, `tenant`, `resource`, `keys` of up to 100 records, `actor`, `deleted` |
| `halogen::discussions::DiscussionChanged` | Private channel for the record or page discussion | `message` holds the message ID |

Start with `halogen.{panel}.{resource}`. Strip outer slashes from the panel path and replace internal slashes with semicolons. Insert the tenant segment before the resource when applicable. Append `.{key}` for a record channel. A key that can't appear in a channel leaves only the resource channel. Notifications go to the recipient's channel.

## Testing events

Install an event fake before the request and match the expected payload with `assert_write_event` or `assert_security_event`. `assert_write_event` takes each write event, the three runs on no record among them. Use the broadcast fake with `assert_record_broadcast` for delivery. Run a separate test with listeners active to verify that a sold-out product loses its featured flag.

## See also

- **Testing** [Test events, notifications and collaboration](../testing/events-and-notifications.md)
- **How-to** [Keep an activity log](../resources/activity-log.md)
- **Explanation** [The life of a write](../concepts/writes.md)
- **Explanation** [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
