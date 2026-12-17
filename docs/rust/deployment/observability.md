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

Use request spans to locate slow panel operations and typed events to follow access decisions. Configure application logging and restrict who can read the resulting traces and logs.

## Export traces

Enable OpenTelemetry alongside your database feature. Keep your application's driver when adapting this PostgreSQL example.

```toml {title="Cargo.toml"}
[dependencies]
laravel-rust = { version = "0.4", features = ["database-postgres", "opentelemetry"] }
```

Give the service a recognizable name and point the OTLP exporter at your collector's base URL. Laravel for Rust appends `/v1/traces`.

```ini {title=".env"}
OTEL_SERVICE_NAME=shop
OTEL_EXPORTER_OTLP_ENDPOINT=https://otel.example.com
```

Look beneath the request trace for the resource and action. Those attributes distinguish operations that share a route. Halogen omits record values and the framework replaces SQL literals in query traces.

| Span | Work to inspect |
|---|---|
| `halogen.authorize` | Policy and action checks, including rejected bulk records. |
| `halogen.validate` | Save rules and checks on individual import rows. |
| `halogen.write` | Record changes, action handlers and deletes. |
| `halogen.query` | List reads, counts, individual records and export batches. |

## Read the security events in the logs

Use the panel and the actor or login to connect events. Configure [proxy trust](deployment.md#trust-the-load-balancer-and-the-hosts) before relying on client addresses. Identifiers and paths can be sensitive even when passwords and record values are absent.

| Event | When to expect it | Identifiers | Level |
|---|---|---|---|
| `LoginFailed` | Credentials, admission or custom authentication refused | Login, IP | `warn` |
| `Lockout` | Login or address throttle reached | Login, IP | `warn` |
| `LoggedIn` | Sign-in succeeded, or a remember cookie brought the user back | Actor, IP, `remembered` | `info` |
| `LoggedOut` | User signed out | Actor | `info` |
| `PasswordResetRequested` | Reset link requested, even for an unknown address | Email, IP | `info` |
| `PasswordReset` | Reset link used | Actor, IP | `info` |
| `PasswordConfirmed` | Identity confirmed | Actor, IP | `info` |
| `PasswordConfirmationFailed` | Password, code or passkey refused | Actor, IP | `warn` |
| `Registered` | Account created | Actor, IP | `info` |
| `EmailChangeRequested` | Change requested | Actor | `info` |
| `EmailChanged` | Replacement address verified | Actor, IP | `info` |
| `EmailChangeReverted` | Original address blocked or reversed the change | Actor, IP | `warn` |
| `ImpersonationStarted` | User began acting as another | Both users, IP | `warn` |
| `ImpersonationStopped` | User returned to their account | Both users | `info` |
| `AuthorizationDenied` | Authenticated `403` or save denial with toast | Actor, method, path without query | `warn` |
| `ExportDownloaded` | Streamed or queued file downloaded | Actor, resource, queued filename if present | `info` |
| `ImportStarted` | Import dispatched | Actor, resource, row count | `info` |
| `ImportEnded` | Import finished, failed or cancelled | Actor, resource, rows written and refused | `info`, or `warn` for a failure |

The panel checks a login's credentials apart from Laravel's guard, so it dispatches Laravel's own events from `laravel::auth::events` as well, each once: `AttemptingLogin` and `LoginFailed` for a login, `LoginThrottled` beside `Lockout`, and `Registered` for a new account. A listener of the application's for them hears the panel's logins too.

For [AI access](../integrations/access.md), token creation and revocation events identify tokens without their plain text. Client authorization, revocation and scope changes identify the client. `AiGrantRefused` records the reason without retaining the assertion.

## Act on an event

Import `Lockout` from `halogen::events` and receive it as `Event<Lockout>` in a Laravel for Rust listener. `report_lockout` sends the login, panel and IP to the application's error reporter.

::include[../../../rust/examples/shop/docs/deployment/tests/samples/observability.rs#deployment/observability/3]{meta='title="src/listeners/lockouts.rs"'}

The panel logs before dispatch. It reports a listener failure and lets the request continue. Use the [activity log](../resources/activity-log.md) for supported actor events that pass its filters and listeners for other retention or alerting needs.

## Test the trail

Use an event fake and `assert_security_event` to check the fields you rely on. For a failed login, match the submitted identifier. Test the listener's reporting separately from dispatch.

## See also

- Reference: [Production checklist](checklist.md)
- Testing: [Test events, notifications and collaboration](../testing/events-and-notifications.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
