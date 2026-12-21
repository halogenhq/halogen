---
title: Events
description: Find the event a panel operation dispatches, its payload and when a listener can roll back a write.
type: reference
related:
  - resources/activity-log
  - resources/lifecycle-hooks
  - shared/broadcasts
  - testing/events-and-notifications
api:
  rust: halogen::events
  go: halogenhq.dev/halogen.RecordUpdated
---

Listen to :rust[`halogen::events`]:go[events in `halogenhq.dev/halogen`] for work through a panel. Direct model writes have their own Laravel events.

## Write events

:rust[`#[listener(at_dispatch)]`]:go[`laravel.ListenAtDispatch`] joins an open write transaction. An error there can roll back the write. Other listeners wait for commit. :go[Register `listeners.All` in `laravel.Options.Listeners`.]

::include[../../rust/examples/shop/docs/reference/tests/samples/events.rs#reference/events/1]{meta='title="src/listeners/products.rs"'}

::include[../../go/examples/shop/docs/reference/events/listeners/products.go#reference/events/1]{meta='title="listeners/products.go"'}

| Event | Trigger |
|---|---|
| `RecordCreated` | Create, with values from `null` |
| `RecordUpdated` | Changed Edit or record page values, restore or reorder |
| `RecordDeleted` | Trash or permanent deletion |
| `FilesNotDeleted` | File paths left behind after deletion commits |
| `ActionRan` | Record action |
| `BulkActionRan` | Each processed record, excluding skips:go[. `Batch` identifies the run] |
| `PageSaved` | Schema page changes since mount |
| `ResourceActionRan` | Resource action without a record |
| `PageActionRan` | Page or dashboard action |
| `PanelActionRan` | Panel, menu or second-factor action |

| Field | Type | Contains |
|---|---|---|
| :rust[`panel`]:go[`Panel`] | :rust[`String`]:go[`string`] | Panel path |
| :rust[`actor`]:go[`Actor`] | :rust[`Value`]:go[`string`] | User key |
| :rust[`origin`]:go[`Origin`] | `Origin` | Panel, MCP or API client and token ID, or assistant conversation |
| :rust[`resource`]:go[`Resource`] | :rust[`String`]:go[`string`] | Resource slug. Pages use :rust[`page`]:go[`Page`], empty at home. |
| :rust[`key`]:go[`Key`] | :rust[`Value`]:go[`any`] | Record primary key, even on slug routes |
| :rust[`action`]:go[`Action`] | :rust[`String`]:go[`string`] | Action name |
| :rust[`changes`]:go[`Changes`] | :rust[`Vec<FieldChange>`]:go[`[]FieldChange`] | Values before and after. Non-null secrets read `[redacted]`. |
| :rust[`action_changes`]:go[`ActionChanges`] | :rust[`Vec<ActionChange>`]:go[`[]ActionChange`] | Values reported by :rust[`halogen::action::changed`]:go[`action.Changed`] on record and bulk runs |

Look up a field with :rust[`change(field)`]:go[`Change(field)`]. Mark extra changes with :rust[`secret()`]:go[`Secret()`] to redact their values.

Read the origin with :rust[`Origin::current()`]:go[`OriginOf(ctx)`]. :rust[Match `Origin::Panel`, `Mcp`, `Api` or `Assistant` with a wildcard for other variants.]:go[An empty `Kind` means panel. Other kinds include `schema.ActivityOriginKindMCP`, `schema.ActivityOriginKindAPI` and `schema.ActivityOriginKindAssistant`.] Queued work retains it. Form actions dispatch the corresponding record, resource or page action event without saving the form.

## Security events

Each includes the panel. Failed logins, lockouts, denials and failed imports log at `warn`. Other rows log at `info`. Listener errors leave the response intact. See also [token and OAuth events](../integrations/access.md).

| Event | Trigger | Additional fields |
|---|---|---|
| `LoginFailed` | Credentials or admission refused | :rust[`login`, `ip`]:go[`Login`, `IP`] |
| `Lockout` | Throttle | :rust[`login`, `ip`]:go[`Login`, `IP`] |
| `LoggedIn` | Sign-in or remembered session | :rust[`actor`, `ip`, `remembered`]:go[`Actor`, `IP`, `Remembered`] |
| `LoggedOut` | Sign-out | :rust[`actor`]:go[`Actor`] |
| `PasswordResetRequested` | Reset request, including unknown addresses | :rust[`email`, `ip`]:go[`Email`, `IP`] |
| `PasswordReset` | Reset completed | :rust[`actor`, `ip`]:go[`Actor`, `IP`] |
| `AuthorizationDenied` | Signed-in denial, including refused saves | :rust[`actor`, `origin`, `method`, `path`]:go[`Actor`, `Origin`, `Method`, `Path`] without query |
| `ExportDownloaded` | Download | :rust[`resource`, `actor`, `file`]:go[`Resource`, `Actor`, `File`] |
| `ImportStarted` | Enqueued import | :rust[`resource`, `actor`, `rows`]:go[`Resource`, `Actor`, `Rows`] |
| `ImportEnded` | Completion, cancellation or failure per attempt | :rust[`resource`, `actor`, `end`, `written`, `refused`]:go[`Resource`, `Actor`, `End`, `Written`, `Refused`] |

### Laravel authentication events

:rust[`laravel::auth::events`]:go[`auth`] also reports authentication without a panel identifier.

| Operation | Events |
|---|---|
| Attempt | `AttemptingLogin` then `LoggedIn` or `LoginFailed` |
| Throttled | `LoginThrottled` alone |
| Social | Same sequence with a login like `github:1234` |
| Remember cookie | `LoggedIn` with :rust[`remember`]:go[`Remember`] set |
| Registration | `Registered` then `LoggedIn` |
| Reset | `PasswordResetLinkSent` on delivery, `PasswordReset` on completion |
| Impersonation | :rust[`LoggedIn` at start and stop]:go[No login event] |

## Account events

:go[Import these from `halogenhq.dev/halogen/accounts`.] Each includes panel and actor.

| Event | Trigger | Additional fields | Level |
|---|---|---|---|
| `Registered` | Sign-up | :rust[`ip`]:go[`IP`] | info |
| `EmailChangeRequested` | Address requested | None | info |
| `EmailChanged` | Verified | :rust[`ip`]:go[`IP`] | info |
| `EmailChangeReverted` | Cancelled or reversed | :rust[`ip`]:go[`IP`] | warn |
| `ImpersonationStarted` | Switch | :rust[`impersonated`, `ip`]:go[`Impersonated`, `IP`] | warn |
| `ImpersonationStopped` | Return | :rust[`impersonated`]:go[`Impersonated`] | info |
| `PasswordConfirmed` | Confirmation | :rust[`ip`]:go[`IP`] | info |
| `PasswordConfirmationFailed` | Refusal | :rust[`ip`]:go[`IP`] | warn |
| `AccountDeleted` | Self-deletion | :rust[`ip`]:go[`IP`] | warn |

## Realtime events

| [Broadcast](../shared/broadcasts.md) | Channel and payload |
|---|---|
| :rust[`halogen::broadcast::RecordsChanged`]:go[`halogen.RecordsChanged`] | Resource and record channels. :rust[`panel`, `tenant`, `resource`, `actor`, `deleted`, `keys`]:go[`Panel`, `Tenant`, `Resource`, `Actor`, `Deleted`, `Keys`] (up to 100). |
| :rust[`halogen::discussions::DiscussionChanged`]:go[`halogen.DiscussionChanged`] | Discussion channel. :rust[`message`]:go[`Message`] identifies the message. |

Check [event payloads](../rust/testing/events-and-notifications.md) with :rust[`assert_write_event` or `assert_security_event`]:go[`halogentest.AssertWriteEvent`, `AssertActionEvent` or `AssertSecurityEvent`]. Check delivery with :rust[`assert_record_broadcast` or `assert_discussion_broadcast`]:go[`AssertRecordBroadcast` or `AssertDiscussionBroadcast`].
