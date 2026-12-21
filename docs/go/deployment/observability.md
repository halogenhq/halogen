---
title: Trace requests and audit security
description: Trace time spent in panel requests, find account events in the logs and send a lockout alert from a listener.
type: how-to
related:
  - concepts/security
  - getting-started/how-it-works
  - users-and-access
  - testing/authorization
prerequisites:
  - getting-started/how-it-works
---

Use a request trace to investigate a slow orders list. Use the panel's event log to follow a sign-in attempt or a refused write.

## Export traces

Set the service name and the address of your OTLP collector in the application's environment. For a local collector accepting HTTP, use these settings.

```ini {title=".env"}
OTEL_SERVICE_NAME=shop
OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4318
```

Laravel sends traces to `/v1/traces` under the endpoint. Open a request or a queued job in the collector and group its panel spans by `halogen.resource` and `halogen.action`. These attributes identify the operation without including the record's values.

| Span | Where to look |
|---|---|
| `halogen.authorize` | A policy or action access check |
| `halogen.validate` | Validation before a save, and of each imported row |
| `halogen.write` | Storing a record, a move in a reorder, a deletion or an action handler |
| `halogen.query` | Reading a record, loading a list, the global search, or each batch of an export |

The action is the page's, such as `index`, `store` or `update`, or the name of the action that runs. Four operations have a name of their own: `export`, `import`, `reorder` and `global_search`. A save through the HTTP API, an AI client or the assistant takes the page's names.

## Read the security events in the logs

Filter by panel first. Look for the login and IP before authentication, then the actor's identifier after sign-in. Restrict access to retained logs, since paths, identifiers and addresses can identify someone. Configure trusted proxies, so the logged address identifies the client.

The following events belong to [halogen](https://pkg.go.dev/halogenhq.dev/halogen). Each carries the panel name.

| Event | When to look for it | Other fields | Level |
|---|---|---|---|
| `LoginFailed` | Sign-in refused | Login, IP | Warn |
| `Lockout` | Login or IP limit reached | Login, IP | Warn |
| `LoggedIn` | Sign-in succeeded, or a remember cookie brought the user back | Actor, IP, `remembered` | Info |
| `LoggedOut` | Sign-out | Actor | Info |
| `PasswordResetRequested` | A reset link was requested, even for an unknown address | Email, IP | Info |
| `PasswordReset` | A link was used to reset a password | Actor, IP | Info |
| `AuthorizationDenied` | An authenticated request returned `403` or a save reported a denial in a toast | Actor, method, path without query | Warn |
| `ExportDownloaded` | An export was downloaded | Actor, resource, file for a queued export | Info |
| `ImportStarted` | An import was queued | Actor, resource, row count | Info |
| `ImportEnded` | An import finished, failed or was cancelled | Actor, resource, rows written and refused | Info, or Warn for a failure |

The account events belong to the [accounts package](https://pkg.go.dev/halogenhq.dev/halogen/accounts), and the panel logs each at Info as `Panel account event`, with the event's type, such as `accounts.PasswordConfirmationFailed`, under `event`. Match that name to tell a refused confirmation from a successful one.

| Event | Other fields besides the panel |
|---|---|
| `Registered`, `PasswordConfirmed`, `PasswordConfirmationFailed` | Actor, IP |
| `EmailChangeRequested` | Actor |
| `EmailChanged`, `EmailChangeReverted` | Actor, IP |
| `ImpersonationStarted` | Actor, impersonated user, IP |
| `ImpersonationStopped` | Actor, impersonated user |

Beside them, the panel dispatches Laravel's own events of package [`auth`](https://pkg.go.dev/go.laravel.com/auth), once each, so a listener of the application's hears the panel's logins as it hears its own pages'. A login attempt dispatches `auth.AttemptingLogin`, then `auth.LoggedIn` or `auth.LoginFailed`, and one over the throttle `auth.LoginThrottled` alone. A sign-up dispatches `auth.Registered`, then `auth.LoggedIn`. An impersonation dispatches none of them, since nobody logged in.

For [AI access](../../integrations/access.md#follow-token-and-client-events), the events of a token's creation and revocation name it by its ID, and those of a client's consent, wider scopes and revocation name the client. `ai.GrantRefused`, logged at Warn, gives the reason of an identity provider's refused grant without its assertion.

## Act on an event

Pass `listeners.All` to `laravel.Options.Listeners` to flag a lockout for review. The listener can route the alert without repeating the submitted login.

::include[../../../go/examples/shop/docs/deployment/observability/listeners/lockouts.go#deployment/observability/3]{meta='title="listeners/lockouts.go"'}

Halogen logs the event before dispatch. It reports a listener's error apart, so a failure to deliver an alert doesn't change the request's result. The [activity log](../../resources/activity-log.md) keeps the security events that pass its filters on record timelines and its Activity page. Use a listener for other retention or alerting needs.

## Test the trail

Install the event fake with `eventtest.New(client)`. Exercise a refused login and use [halogentest.AssertSecurityEvent](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertSecurityEvent) to match the panel and submitted login on `halogen.LoginFailed`. Test the listener separately to check what reaches the alert channel.

## See also

- Reference: [Production checklist](checklist.md)
- Testing: [Test events, notifications and collaboration](../testing/events-and-notifications.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
- How-to: [Test authorization](../testing/authorization.md)
