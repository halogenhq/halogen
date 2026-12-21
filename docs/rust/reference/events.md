---
title: Server events
description: Look up write, security, account and realtime event payloads.
type: reference
related:
  - reference/index
  - getting-started/how-it-works
prerequisites:
  - getting-started/how-it-works
---

`halogen::events` tells your listeners about the work done through a panel: its [writes](../../getting-started/how-it-works.md#writes), its action runs and its access decisions. A write straight through the model dispatches Laravel Rust's model events instead. The events of tokens and AI clients are on [Give clients scoped access](../../integrations/access.md#follow-token-and-client-events).

## Write events

| Event | Dispatched for |
|---|---|
| `RecordCreated` | A create. Its changes hold each field of the form, each from `null`. |
| `RecordUpdated` | A save that changes a field, with the fields that it changed. A [record page](../../resources/record-pages.md)'s save, with the page's own fields beside the form's. A restore from the trash, and each record that a reorder moves, with its position. A save that changes nothing dispatches none. |
| `RecordDeleted` | A delete, a move to the trash or a delete for good, with the values before it, each to `null`. |
| `FilesNotDeleted` | [Files of a deleted record](../../forms/file-upload.md#keep-or-remove-stored-files) that stay on their disk, since the disk refused to delete them or the database couldn't tell whether another record holds them. Its changes hold the paths, each to `null`. It follows the delete's commit. |
| `ActionRan` | A record action's run, with the form's columns that it changed and what the action reported that it changed beyond them. |
| `BulkActionRan` | A bulk run on one record, with its changes and what the run on that record reported. A record that the run skipped or rolled back dispatches none. |
| `PageSaved` | A save of a [schema page](../../panels/pages.md#schema-pages) that changes a field from what its `mount` gave, with those fields. A save that changes nothing dispatches none. |
| `ResourceActionRan` | A resource action's run on no record, from one of the resource's headers or its toolbar. |
| `PageActionRan` | A header action's run on a schema page, a [custom page](../../panels/pages.md#custom-pages) or a [dashboard](../../widgets/dashboards.md). |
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

`PageSaved` has `page`, the page's slug under its cluster's, such as `website/settings`, in place of `resource` and `key`. Its `password` fields, and a list whose items hold one, are redacted, and the user's current password isn't among them.

`ResourceActionRan`, `PageActionRan` and `PanelActionRan` carry no `key` and no `changes`. `ResourceActionRan` has `resource`. `PageActionRan` has `page` in place of `resource`, as `PageSaved` does, empty for the home dashboard. `PanelActionRan` has neither.

An event is a write's last step. It follows the resource's after hook, such as `after_save`, inside the write's transaction when the panel runs one, so a write that its hook refused dispatches none. A run on no record dispatches its event once the action's `handle` succeeds. A refused run, a failed one and a Precognition request dispatch none.

A [form action](../../forms/field-basics.md#form-actions) dispatches `ActionRan` on the edit page's record, `ResourceActionRan` from a create page and `PageActionRan` from a schema page's form, with no changes, since the value that it sets reaches the record with the save. An action that [`Panel::resources_with`](../../resources/pages.md#extend-several-lists) adds dispatches `ActionRan`, `BulkActionRan` or `ResourceActionRan` with no `changes`, since the panel can't compare what it wrote.

`change(field)` finds one `FieldChange { field, label, old, new }`, whose `label` is `None`. A secret value reads `[redacted]` unless it is `null`: a `PasswordHash` or `Encrypted` column, or one that the model doesn't serialize. A many-to-many field's values are the related keys, as strings.

An action's `handle` reports what it wrote beyond the record's columns, such as a plugin's own table, with `halogen::action::changed(ActionChange::new(name, label, old, new))`. `ActionChange { name, label, old, new }` holds the label in the run's locale, and `secret()` reads `[redacted]` in place of each value that isn't `null`. The [activity log](../../resources/activity-log.md#record-an-actions-own-changes) keeps each one as a `FieldChange` with its `label`, after the form's fields. An undo puts back `changes` alone.

`Origin::current()` reads the request's or the job's context, and is `Origin::Panel` without one. Calls to the [MCP server](../../integrations/mcp-server.md) and the [HTTP API](../../integrations/http-api.md) carry `Mcp { client, token }` and `Api { client, token }`: the name of the OAuth client or of the access token, and the credential's ID, never its secret. A write that the user approved in the [assistant](../../integrations/assistant.md) carries `Assistant { conversation }`, the ID of the conversation. `Origin` is `#[non_exhaustive]`, so a `match` on it ends with a wildcard arm.

Queued work keeps the actor, the panel and the origin of the request that queued it. `halogen::tenancy::key` and `halogen::tenancy::id` read its tenant.

This listener takes an `Event<RecordUpdated>`. When a save takes a product's stock to zero, it reads the integer key and takes the product off the home page if it's featured.

::include[../../../rust/examples/shop/docs/reference/tests/samples/events.rs#reference/events/1]{meta='title="src/listeners/products.rs"'}

`#[listener(at_dispatch)]` runs the listener inside the write's transaction when one is open, where its error rolls the write back. Other listeners wait for the commit. A listener's error once the record is saved is reported, and the write answers as saved.

## Security events

Halogen logs each security event through `tracing` before it calls the listeners, and reports a listener's error without failing the request. Each event carries `panel`. Keep the logs that hold logins, email addresses and IP addresses private.

| Event | Dispatched for | Other fields | Level |
|---|---|---|---|
| `LoginFailed` | An unknown login, a wrong password, or a user whom the panel denies | `login`, `ip` | `warn` |
| `Lockout` | A login over the limit of its login or of its address | `login`, `ip` | `warn` |
| `LoggedIn` | A login, or a return with a remember cookie | `actor`, `ip`, `remembered` | `info` |
| `LoggedOut` | A logout | `actor` | `info` |
| `PasswordResetRequested` | A reset link asked for, an unknown address included | `email`, `ip` | `info` |
| `PasswordReset` | A password that a reset link replaced, which signs out the other sessions | `actor`, `ip` | `info` |
| `AuthorizationDenied` | A signed-in user's `403`, on a page, over MCP, through the HTTP API or in a tool call of the assistant, or a save that a policy refuses with a toast | `actor`, `origin`, `method`, `path` | `warn` |
| `ExportDownloaded` | A streamed export, or a queued export's file, downloaded | `resource`, `actor`, `file` | `info` |
| `ImportStarted` | An import queued | `resource`, `actor`, `rows` | `info` |
| `ImportEnded` | An import that finished, failed or was cancelled, and once more after each **Try again** | `resource`, `actor`, `end`, such as `ImportEnd::Failed`, and the rows `written` and `refused` by then | `info`, or `warn` for a failure |

`path` leaves out the query string. A tool call's is its endpoint's, with `POST`: `{panel}/mcp`, or the conversation's `{panel}/assistant/conversations/{id}`. The log line of a denial names the origin's kind and client, and leaves out the token's ID. An export's `resource` is a relation manager's path under its owner record for that manager's export, such as `orders/12/relations/items`. `file` is `None` for a streamed export. An import's counts are `u64`. `remembered` is false for the login that asked for the cookie.

Laravel's own events of `laravel::auth::events` fire beside these, each once. They name the user and the login, and no panel.

| In the panel | Laravel's events |
|---|---|
| A login attempt | `AttemptingLogin`, then `LoggedIn<U>` or `LoginFailed<U>` |
| A login over a limit | `LoginThrottled` alone |
| A login through a provider | The same, whose `login` is the provider and the account's ID, such as `github:1234` |
| A return with a remember cookie | `LoggedIn<U>`, whose `remember` is true |
| A sign-up | `Registered<U>`, then `LoggedIn<U>` |
| A reset | `PasswordResetLinkSent<U>` once a link goes out, and `PasswordReset<U>` |
| A start and a stop of impersonation | `LoggedIn<U>`, which a listener [tells from a login](../../users-and-access/impersonation.md#keep-the-acting-session-visible) |

`LoginFailed::user` holds a user whom the panel denied, and is `None` after a wrong password.

## Account events

Account events follow the same logging and dispatch. Each carries `panel` and `actor`. The panel and the IP address are strings, and the actor's and the impersonated user's keys are JSON values. Passwords stay out of the payload.

| Event | Dispatched for | Other fields | Level |
|---|---|---|---|
| `Registered` | A guest's [registration](../../users-and-access/registration.md) | `ip` | `info` |
| `EmailChangeRequested` | A member's request of an [email change](../../users-and-access/profile.md#email-change) | None | `info` |
| `EmailChanged` | A requested address verified | `ip` | `info` |
| `EmailChangeReverted` | The original address's link that blocks or reverses a change | `ip` | `warn` |
| `ImpersonationStarted` | A user who starts [impersonation](../../users-and-access/impersonation.md) | `impersonated`, `ip` | `warn` |
| `ImpersonationStopped` | A user who returns to their account | `impersonated` | `info` |
| `PasswordConfirmed` | A [confirmation](../../users-and-access/profile.md#password-confirmation) by password or second factor | `ip` | `info` |
| `PasswordConfirmationFailed` | A wrong password, code or passkey | `ip` | `warn` |
| `AccountDeleted` | A user who [deletes their own account](../../users-and-access/profile.md#delete-the-account), inside the deletion's transaction | `ip` | `warn` |

## Realtime events

A broadcast names what changed, and each browser reloads under its own user's policy and scope.

| Type | Channels | Fields |
|---|---|---|
| `halogen::broadcast::RecordsChanged` | The resource's, and each record's that has one | `panel`, `tenant`, `resource`, `keys` of up to 100 records, `actor`, `deleted` |
| `halogen::discussions::DiscussionChanged` | The record's or the page's discussion | `message`, the message's ID |

A resource's channel is `halogen.{panel}.{resource}`, and a record's adds `.{key}`, its primary key. `{panel}` is the panel's path without its outer slashes, with each inner slash written `;`, `root` for a panel at `/`, and the host before it for a panel on a domain, as `write.example.com;admin`. In a panel with tenants, the tenant's segment follows it, as `admin.forge`. A cluster's `/` in a slug is `;` too. A key with a dot, or a character that a channel's name can't hold, leaves the resource's channel alone. [Notification broadcasts](../../shared/broadcasts.md) go to the recipient's `halogen-user.{key}`.

## Testing events

Install the event fake before the request, and match the payload with `assert_write_event` or `assert_security_event`. `assert_write_event` takes each write event, the runs on no record among them. The fake records a write's event once its transaction commits, so a write that rolled back dispatched none. For delivery, use the broadcast fake with `assert_record_broadcast`. Test a listener's effect, such as a sold-out product that leaves the home page, in a separate test with the listeners running.

## See also

- Testing: [Test events, notifications and collaboration](../testing/events-and-notifications.md)
- How-to: [Keep an activity log](../../resources/activity-log.md)
- Explanation: [The life of a write](../../getting-started/how-it-works.md#writes)
- Reference: [Plugin registration and lifecycle](../../extending/build-a-plugin.md#write-events)
