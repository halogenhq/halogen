---
title: Trace requests and audit security
description: Export panel spans and retain typed security events for investigation.
type: how-to
related:
  - deployment/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Track slow requests and security decisions without placing record values in the panel’s trace attributes. Configure application logging before exporting telemetry.

## Export traces

Enable the framework’s OpenTelemetry feature and configure the OTLP exporter. Halogen places authorization, validation, write and query spans beneath request traces. Each identifies resource and action, which distinguishes work sharing a route. Resource spans omit record values; framework query traces replace SQL literals.

```toml {title="Cargo.toml"}
[dependencies]
laravel-rust = { version = "0.3", features = ["database-postgres", "opentelemetry"] }
```

```ini {title=".env"}
OTEL_SERVICE_NAME=shop
OTEL_EXPORTER_OTLP_ENDPOINT=https://otel.example.com
```

| Span | Work measured |
|---|---|
| `halogen.authorize` | Policy and action authorization, including bulk records that are skipped. |
| `halogen.validate` | Save validation and imported-row validation. |
| `halogen.write` | Record writes, action execution and deletion. |
| `halogen.query` | List pages and counts, record reads and export batches. |

## Read the security events in the logs

The panel logs and dispatches typed security events, identifying panel, actor or login, and relevant request details. They exclude passwords and record values. Restrict retained log access: identifiers and paths may still be sensitive. Correct proxy trust is required for useful client addresses.

AI credential events omit token secrets and assertions. Match the event catalogue to the access flows your application enables.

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

## Act on an event

Register framework listeners for retention or alerting. The panel logs before dispatch; listener failures are reported without failing the request. The activity log can retain supported actor-associated events according to its filters; use listeners for other security history.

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

## Test the trail

Use the event fake with `assert_security_event` and match the fields relevant to the incident trail. For example, a failed-login test should match the submitted login identifier. Test delivery separately from dispatch.

## See also

- Reference: [Production checklist](checklist.md)
- Testing: [Test events and collaboration](../testing/events-and-notifications.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
