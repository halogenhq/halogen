---
title: Trace requests and audit security
description: Export the panel's tracing spans by resource and action, and keep a trail of its security events, without record values.
type: how-to
related:
  - reference/events
  - realtime-and-collaboration/activity-log
  - testing/events-and-notifications
  - production/performance
  - production/security
prerequisites:
  - core-concepts/request-lifecycle
---

See which resource and which step of a request takes the time, and keep a trail of who logged in, who was refused and who downloaded what.

Before you start: the application logs as the framework's [logging guide](https://laravel.com/rust/docs/0.x/logging.md) describes. Nothing here needs code in the panel.

## Export traces

Turn on laravel-rust's OpenTelemetry exporter, as its [tracing guide](https://laravel.com/rust/docs/0.x/tracing.md) describes:

```toml {title="Cargo.toml"}
[dependencies]
laravel-rust = { version = "0.3", features = ["database-postgres", "opentelemetry"] }
```

```ini {title=".env"}
OTEL_SERVICE_NAME=shop
OTEL_EXPORTER_OTLP_ENDPOINT=https://otel.example.com
```

Each request's trace then shows its queries. Every resource shares the panel's routes, such as `/admin/{resource}`, so a trace grouped by route alone would put every list together. The panel opens spans of its own under the request's span, around each stage of a resource's request and the queries that stage runs:

| Span | What it times |
|---|---|
| `halogen.authorize` | A policy check: `view_any` before a list or an export, `create` or `update` before a save, and an action's `authorize` on each record it runs on, the records a bulk action skips included |
| `halogen.validate` | The form's validation of a save, or of an imported row |
| `halogen.write` | The write of a record, an action's run on one, or a delete |
| `halogen.query` | The read of a list's page or its count, of a record, or of each batch of an export |
| `halogen.mcp` | A call of the [MCP server](../ai-and-apis/mcp-server.md)'s tools, with the tool and the resource |

The four resource spans carry two attributes: `halogen.resource`, the resource's slug, such as `orders`, and `halogen.action`, which names the operation, such as `index`, `view`, `edit`, `store`, `update`, `delete`, `restore`, `force-delete`, `global_search`, `export` or `import`, or the action’s wire ID. A tracing tool groups the time by both, so "orders, index, `halogen.query`" is the time Shop's order list spends reading.

No span carries a record's values, a tool call's arguments or its results. The framework replaces every literal in a query's SQL with `?`.

## Read the security events in the logs

At each moment that belongs in a security trail, the panel logs an event through `tracing` and dispatches it as an event of `halogen::events`. Each carries the panel's path, and none carries a password or a record's values:

| Event | When | Carries | Logged at |
|---|---|---|---|
| `LoginFailed` | A wrong password, an unknown login, a user the access rule denies, or a request a custom login page's `authenticate` refuses | The login typed, the address | `warn` |
| `Lockout` | A login over the throttle of its login or of its address | The login typed, the address | `warn` |
| `LoggedIn` | A login | The user's key, the address | `info` |
| `LoggedOut` | A logout | The user's key | `info` |
| `PasswordResetRequested` | A request for a reset link, whether or not the login has an account | The login typed, the address | `info` |
| `PasswordReset` | A password set through a reset link | The user's key, the address | `info` |
| `PasswordConfirmed` | A user confirmed it's them before an action that asks | The user's key, the address | `info` |
| `PasswordConfirmationFailed` | A wrong password, code or passkey on the confirm page | The user's key, the address | `warn` |
| `Registered` | A guest signed up through the panel's registration | The new user's key, the address | `info` |
| `EmailChangeRequested` | A user asked to change their email address | The user's key | `info` |
| `EmailChanged` | A new address verified through its link | The user's key, the address | `info` |
| `EmailChangeReverted` | The old address's link undid or blocked a change | The user's key, the address | `warn` |
| `ImpersonationStarted` | A user began to act as another | Both users' keys, the address | `warn` |
| `ImpersonationStopped` | A user stopped acting as another | Both users' keys | `info` |
| `AuthorizationDenied` | A `403` to a logged-in user, or a denied save that returns to its form with a toast | The user's key, the method and the path without its query string | `warn` |
| `ExportDownloaded` | A streamed export, or a queued export's file, downloaded | The resource, the user's key, a queued export's file name | `info` |
| `ImportStarted` | An import queued | The resource, the user's key, the file's row count | `info` |

The panel's [AI access](../ai-and-apis/access.md) adds six more: `AccessTokenCreated` and `AccessTokenRevoked` for a user's personal access tokens, `AiClientAuthorized` and `AiClientRevoked` for the AI clients a user connects, `AiScopeElevated` when a client is granted a wider scope, and `AiGrantRefused` when an identity provider's grant is refused, with the issuer and the reason, never the assertion. An MCP tool call that the policies deny dispatches `AuthorizationDenied` with its origin.

Each is logged with its message, such as "Panel login failed", and its fields, `panel`, `login` and `ip`, in the application's log format. Behind a load balancer, the address is the client's only once the application trusts the load balancer, as [Deploy a panel](deployment.md#trust-the-load-balancer-and-the-hosts) shows.

## Act on an event

A `#[listener]` hears these as it hears any event, to keep an audit trail of your own or to raise an alert. This one reports every lockout to the application's error reporting, which pages whoever is on call:

```rust,standalone_crate {title="src/listeners/lockouts.rs"}
use halogen::events::Lockout;
use laravel::event::{Event, listener};

#[listener]
pub async fn report_lockout(event: Event<Lockout>) {
    laravel::report(laravel::Error::msg(format!(
        "The login {} was locked out of {} from {}",
        event.login, event.panel, event.ip
    )));
}
# fn main() {}
```

The panel logs each security event before dispatching it. A listener that fails is reported, and the request carries on, so a broken audit never locks users out. Laravel for Rust dispatches no authentication events of its own, so the panel dispatches these from its own handlers.

The [activity log](../realtime-and-collaboration/activity-log.md) records `LoggedIn`, `LoggedOut`, `PasswordReset`, `AuthorizationDenied`, `ExportDownloaded` and `ImportStarted` when they have an actor, subject to the log’s filters. Use listeners to retain the other events. [Content Security Policy](csp.md#collect-violation-reports) logs the browsers' reports of what the policy refused, at `warn`.

## Test the trail

`halogen::testing::assert_security_event` asserts that a request dispatched an event, over the framework's event fake, as `assert_security_event::<LoginFailed>(&events, |event| event.login == "staff@example.com")`. [Test events, notifications and realtime](../testing/events-and-notifications.md) shows the whole test.

## See also

- Reference: [Events](../reference/events.md)
- How-to: [Keep an activity log](../realtime-and-collaboration/activity-log.md)
- How-to: [Tune performance](performance.md)
- Concept: [Security](security.md)
