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

Listen to `halogen::events` for panel [writes](../concepts/writes.md), action runs and access decisions. Direct model writes dispatch Laravel for Rust model events. See [token and client events](../integrations/access.md#follow-token-and-client-events) for AI access.

## Write events

| Event | Dispatched for |
|---|---|
| `RecordCreated` | A create. Its changes hold each field of the form, each from `null`. |
| `RecordUpdated` | A save that changes a field, with the fields that it changed. A [record page](../resources/record-pages.md)'s save, with the page's own fields beside the form's. A restore from the trash, and each record that a reorder moves, with its position. A save that changes nothing dispatches none. |
| `RecordDeleted` | A delete, a move to the trash or a delete for good, with the values before it, each to `null`. |
| `ActionRan` | A record action's run, with the form's columns that it changed and what the action reported that it changed beyond them. |
| `BulkActionRan` | A bulk run on one record, with its changes and what the run on that record reported. A record that the run skipped or rolled back dispatches none. |
| `PageSaved` | A save of a [schema page](../pages/schema-pages.md) that changes a field from what its `mount` gave, with those fields. A save that changes nothing dispatches none. |
| `ResourceActionRan` | A resource action's run on no record, from one of the resource's headers or its toolbar. |
| `PageActionRan` | A header action's run on a schema page, a [custom page](../pages/custom-pages.md) or a [dashboard](../widgets/dashboards.md). |
| `PanelActionRan` | A run of the panel's own action: the user menu's, the tenant menu's, a second factor's, or a `PanelAction` that `Panel::action` adds. |

| Field | Type | Meaning |
|---|---|---|
| `panel` | `String` | The panel's path, such as `/admin` |
| `resource` | `String` | The resource's slug, such as `orders` |
| `key` | `Value` | The primary key, even when the URL uses a slug or a number |
| `actor` | `Value` | The user's key |
| `origin` | `Origin` | What the user acted through |
| `action` | `String` | The action's wire name, such as `mark-as-shipped`, on the five action events |
| `changes` | `Vec<FieldChange>` | The changed fields, with their values before and after the write |
| `action_changes` | `Vec<ActionChange>` | What the action reported that it changed beyond the record's columns, on `ActionRan` and `BulkActionRan` |

`PageSaved` identifies the page by `page` in place of `resource` and `key`. The slug includes the cluster, as in `website/settings`. The event redacts `password` fields and lists containing them. It excludes the user's current password.

Actions without a record omit `key` and `changes`. `ResourceActionRan` carries `resource`. `PageActionRan` carries `page`, empty for the home dashboard. `PanelActionRan` carries neither.

Write events follow the resource's after hook, such as `after_save`, inside the transaction if there is one. A rejected hook prevents dispatch. An action without a record dispatches after `handle` succeeds. Refused runs, failures and Precognition requests dispatch nothing.

A [form action](../forms/form-actions.md) dispatches `ActionRan` on the edit page's record, `ResourceActionRan` from a create page and `PageActionRan` from a schema page's form, with no changes, since the value that it sets reaches the record with the save. An action that [`Panel::resources_with`](../resources/list-page.md#add-actions-and-columns-to-every-resource) adds dispatches `ActionRan`, `BulkActionRan` or `ResourceActionRan` with no `changes`, since the panel can't compare what it wrote.

`change(field)` finds one `FieldChange { field, label, old, new }`, whose `label` is `None`. A secret value reads `[redacted]` unless it is `null`: a `PasswordHash` or `Encrypted` column, or one that the model doesn't serialize. A many-to-many field's values are the related keys, as strings.

An action's `handle` reports what it wrote beyond the record's columns, such as a plugin's own table, with `halogen::action::changed(ActionChange::new(name, label, old, new))`. `ActionChange { name, label, old, new }` holds the label in the run's locale, and `secret()` reads `[redacted]` in place of each value that isn't `null`. The [activity log](../resources/activity-log.md#record-an-actions-own-changes) keeps each one as a `FieldChange` with its `label`, after the form's fields. An undo puts back `changes` alone.

`Origin::current()` reads the request's or the job's context, and is `Origin::Panel` without one. Calls to the [MCP server](../integrations/mcp-server.md) and the [HTTP API](../integrations/http-api.md) carry `Mcp { client, token }` and `Api { client, token }`: the name of the OAuth client or of the access token, and the credential's ID, never its secret. A write that the user approved in the [assistant](../integrations/assistant.md) carries `Assistant { conversation }`, the ID of the conversation. `Origin` is `#[non_exhaustive]`, so a `match` on it ends with a wildcard arm.

Queued work retains the initiating request's actor, panel and origin. Read the tenant with `halogen::tenancy::key` and `halogen::tenancy::id`.

This `Event<RecordUpdated>` listener reads the product's integer key when stock reaches zero. It removes featured products from the home page.

::include[../../../rust/examples/shop/docs/reference/tests/samples/events.rs#reference/events/1]{meta='title="src/listeners/products.rs"'}

Use `#[listener(at_dispatch)]` to run inside an open write transaction. A listener error there rolls back the write. Other listeners wait for commit. Halogen reports errors after commit and returns a successful save.

## Security events

Each security event includes `panel`. Halogen logs it through `tracing` before invoking listeners. A listener error gets reported and the request continues. Restrict access to logs containing logins, email addresses or IP addresses.

| Event | Dispatched for | Other fields | Level |
|---|---|---|---|
| `LoginFailed` | An unknown login, a wrong password, or a user whom the panel denies | `login`, `ip` | `warn` |
| `Lockout` | A [login attempt](../users-and-access/login.md#limit-failed-logins) blocked by the network limit or the limit for that login on the network | `login`, `ip` | `warn` |
| `LoggedIn` | A login, or a return with a remember cookie | `actor`, `ip`, `remembered` | `info` |
| `LoggedOut` | A logout | `actor` | `info` |
| `PasswordResetRequested` | A reset link asked for, an unknown address included | `email`, `ip` | `info` |
| `PasswordReset` | A password that a reset link replaced, which signs out the other sessions | `actor`, `ip` | `info` |
| `AuthorizationDenied` | A signed-in user's `403`, on a page, over MCP, through the HTTP API or in a tool call of the assistant, or a save that a policy refuses with a toast | `actor`, `origin`, `method`, `path` | `warn` |
| `ExportDownloaded` | A streamed export, or a queued export's file, downloaded | `resource`, `actor`, `file` | `info` |
| `ImportStarted` | An import queued | `resource`, `actor`, `rows` | `info` |
| `ImportEnded` | An import that finished, failed or was cancelled, and once more after each **Try again** | `resource`, `actor`, `end`, such as `ImportEnd::Failed`, and the rows `written` and `refused` by then | `info`, or `warn` for a failure |

Halogen counts an IPv4 address as one network and groups IPv6 addresses by `/64`. `Lockout.ip` identifies the client address. `LoggedIn.remembered` is false on the login that requested the cookie.

`path` excludes the query string. A tool call uses `POST` with `{panel}/mcp` or `{panel}/assistant/conversations/{id}`. A denial log names the origin kind and client and omits the token ID.

For a relation manager export, `resource` includes the owner record, as in `orders/12/relations/items`. A streamed export sets `file` to `None`. Import counts use `u64`.

Events in `laravel::auth::events` fire once each alongside panel events. They identify the login and user without naming a panel.

| In the panel | Laravel's events |
|---|---|
| A login attempt | `AttemptingLogin`, then `LoggedIn<U>` or `LoginFailed<U>` |
| A login over a limit | `LoginThrottled` alone |
| A login through a provider | The same, whose `login` is the provider and the account's ID, such as `github:1234` |
| A return with a remember cookie | `LoggedIn<U>`, whose `remember` is true |
| A sign-up | `Registered<U>`, then `LoggedIn<U>` |
| A reset | `PasswordResetLinkSent<U>` once a link goes out, and `PasswordReset<U>` |
| A start and a stop of impersonation | `LoggedIn<U>`, which a listener [tells from a login](../users-and-access/impersonation.md#keep-the-acting-session-visible) |

`LoginFailed::user` identifies a user denied admission. A wrong password leaves it `None`.

## Account events

Account events use the same logging and dispatch rules. Each includes `panel` and `actor`. The panel and IP address are strings. User and impersonation keys are JSON values. Payloads omit passwords.

| Event | Dispatched for | Other fields | Level |
|---|---|---|---|
| `Registered` | A guest's [registration](../users-and-access/registration.md) | `ip` | `info` |
| `EmailChangeRequested` | A member's request of an [email change](../users-and-access/email-change.md) | None | `info` |
| `EmailChanged` | A requested address verified | `ip` | `info` |
| `EmailChangeReverted` | The original address's link that blocks or reverses a change | `ip` | `warn` |
| `ImpersonationStarted` | A user who starts [impersonation](../users-and-access/impersonation.md) | `impersonated`, `ip` | `warn` |
| `ImpersonationStopped` | A user who returns to their account | `impersonated` | `info` |
| `PasswordConfirmed` | A [confirmation](../users-and-access/password-confirmation.md) by password or second factor | `ip` | `info` |
| `PasswordConfirmationFailed` | A wrong password, code or passkey | `ip` | `warn` |

## Realtime events

Broadcasts identify the change. Each browser reloads the affected data under its own user's policy and scope.

| Type | Channels | Fields |
|---|---|---|
| `halogen::broadcast::RecordsChanged` | The resource's, and each record's that has one | `panel`, `tenant`, `resource`, `keys` of up to 100 records, `actor`, `deleted` |
| `halogen::discussions::DiscussionChanged` | The record's or the page's discussion | `message`, the message's ID |

A resource's channel is `halogen.{panel}.{resource}`, and a record's adds `.{key}`, its primary key. `{panel}` is the panel's path without its outer slashes, with each inner slash written `;`, `root` for a panel at `/`, and the host before it for a panel on a domain, as `write.example.com;admin`. In a panel with tenants, the tenant's segment follows it, as `admin.forge`. A cluster's `/` in a slug is `;` too. A key with a dot, or a character that a channel's name can't hold, leaves the resource's channel alone. [Notification broadcasts](../../shared/broadcasts.md) go to the recipient's `halogen-user.{key}`.

## Testing events

Install the event fake before the request. Use `assert_security_event` for security payloads and `assert_write_event` for writes, including actions without records. The fake records a transactional write only after commit, so a rollback leaves no event.

Check delivery with the broadcast fake and `assert_record_broadcast`. For effects such as removing a sold-out product from the home page, run a separate test with listeners enabled.

## See also

- Testing: [Test events, notifications and collaboration](../testing/events-and-notifications.md)
- How-to: [Keep an activity log](../resources/activity-log.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Reference: [Plugin registration and lifecycle](../plugins/reference.md#write-events)
