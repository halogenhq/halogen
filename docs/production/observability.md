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

Export resource-level traces and retain security events so you can investigate slow requests and access decisions.

Before you start: configure the application's output using the framework's [logging guide](https://laravel.com/rust/docs/0.x/logging.md).

## Export traces

Enable the framework's OpenTelemetry feature and configure an OTLP endpoint:

```toml {title="Cargo.toml"}
[dependencies]
laravel-rust = { version = "0.3", features = ["database-postgres", "opentelemetry"] }
```

```ini {title=".env"}
OTEL_SERVICE_NAME=shop
OTEL_EXPORTER_OTLP_ENDPOINT=https://otel.example.com
```

The [tracing guide](https://laravel.com/rust/docs/0.x/tracing.md) covers exporter settings. Halogen adds resource spans beneath the request trace, grouping queries with the stage that runs them:

| Span | Work measured |
|---|---|
| `halogen.authorize` | Policy and action authorization, including bulk records that are skipped. |
| `halogen.validate` | Save validation and imported-row validation. |
| `halogen.write` | Record writes, action execution and deletion. |
| `halogen.query` | List pages and counts, record reads and export batches. |

Each span carries `halogen.resource`, such as `orders`, and `halogen.action`, such as `index`, `store`, `update`, `export` or an action's wire ID. These attributes distinguish requests that share a route pattern. Grouping `halogen.query` by `orders` and `index` isolates the order list's reads.

The resource spans don't include record values. The framework replaces SQL literals with `?` in query traces. For client authentication and the protected endpoint, see [MCP server](../ai-and-apis/mcp-server.md).

## Read the security events in the logs

The panel logs security events through `tracing` and dispatches their typed `halogen::events` values. Each identifies the panel and excludes passwords and record values.

| Event | Trigger | Identifying fields | Level |
|---|---|---|---|
| `LoginFailed` | Invalid credentials, denied panel access or refusal by custom authentication | Login and IP | `warn` |
| `Lockout` | Login or IP throttle exceeded | Login and IP | `warn` |
| `LoggedIn` | Successful login | Actor and IP | `info` |
| `LoggedOut` | Logout | Actor | `info` |
| `PasswordResetRequested` | Reset-link request, regardless of account existence | Login and IP | `info` |
| `PasswordReset` | Password reset through a link | Actor and IP | `info` |
| `PasswordConfirmed` | Successful identity confirmation | Actor and IP | `info` |
| `PasswordConfirmationFailed` | Failed password, code or passkey confirmation | Actor and IP | `warn` |
| `Registered` | Registration | Actor and IP | `info` |
| `EmailChangeRequested` | Email-change request | Actor | `info` |
| `EmailChanged` | Verification of the requested address | Actor and IP | `info` |
| `EmailChangeReverted` | Reversion or blocking through the old address's link | Actor and IP | `warn` |
| `ImpersonationStarted` | Impersonation begins | Both users and IP | `warn` |
| `ImpersonationStopped` | Impersonation ends | Both users | `info` |
| `AuthorizationDenied` | Authenticated `403` or denied save returned with a toast | Actor, HTTP method and path without query | `warn` |
| `ExportDownloaded` | Streamed or queued export download | Actor, resource and queued filename when present | `info` |
| `ImportStarted` | Import queued | Actor, resource and row count | `info` |

[AI access](../ai-and-apis/access.md) emits `AccessTokenCreated`, `AccessTokenRevoked`, `AiClientAuthorized`, `AiClientRevoked`, `AiScopeElevated` and `AiGrantRefused`. Refused identity-provider grants identify the issuer and reason without recording the assertion.

Messages such as "Panel login failed" have structured fields including `panel`, `login` and `ip`. Trust the load balancer before treating `ip` as the client's address; [Deploy a panel](deployment.md#trust-the-load-balancer-and-the-hosts) shows the configuration. Login identifiers and URL paths can be sensitive, so restrict access to retained logs.

## Act on an event

Register a listener to retain an event or send it to your alerting system:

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

This listener reports lockouts through application error reporting. Alert delivery depends on how you configure that reporting system.

The panel logs each event before dispatching it. Listener failures are reported without failing the request. The panel's handlers dispatch these security events; they don't depend on framework authentication events.

The [activity log](../realtime-and-collaboration/activity-log.md) can retain `LoggedIn`, `LoggedOut`, `PasswordReset`, `AuthorizationDenied`, `ExportDownloaded` and `ImportStarted` when an actor exists and the log's filters accept them. Use listeners for the rest of the security trail.

[CSP violation reporting](csp.md#collect-violation-reports) provides a separate `warn` log for browser policy violations.

## Test the trail

Use the framework's event fake and `halogen::testing::assert_security_event` to verify dispatch. For example, `assert_security_event::<LoginFailed>(&events, |event| event.login == "staff@example.com")` checks the login identifier. [Test events, notifications and realtime](../testing/events-and-notifications.md) shows a complete test.

## See also

- Reference: [Events](../reference/events.md)
- How-to: [Tune performance](performance.md)
- Concept: [Security](security.md)
