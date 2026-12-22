---
title: Health Checks
description: Check your panels against the database, tell a load balancer when a server is ready and see what happens in production.
type: how-to
related:
  - production/deployment
  - production/queues-and-files
  - production/performance
  - reference/commands
  - reference/events
---

## Introduction

A panel can compile and start while its database misses a column or an index. The `halogen:doctor` command compares your panels with the real database and tells you what to fix:

```sh
laravel halogen:doctor
```

It also checks your production settings, and it writes a small file to the panel's private disk and deletes it again.

## Running the checks in a release

Run the command after you migrate, with the settings of your production server. Add `--strict`, so that the release stops when it finds something:

```sh
./shop migrate --force
./shop halogen:doctor --strict
```

These options change what the command does:

| Option | Does |
|---|---|
| `--strict` | Fail when there is a finding. |
| `--json` | Print the report as JSON. |
| `--advisories` | Look for known security problems in your plugins. |

The last one downloads a list from GitHub, and the command fails if it can't. If your production server has no internet access, run it in your continuous integration instead. It can't check a plugin whose version is unknown.

## Fixing what it finds

### Tables and columns

A missing table or column usually means that a migration didn't run, or ran on another connection. The command also reports a column that may be `null` when its field in your model can't, or the other way around. :rust[In Rust, a column that may be `null` is an `Option`.]:go[In Go, a column that may be `null` is a pointer, or a type that can read `null`.] The command compares nullability, but it doesn't compare database types.

### Indexes

The command asks for an index in these cases:

- A field must be [unique](../forms/validation.md). It needs a unique index on its column alone. In a list that belongs to a tenant, the tenant's column and the field's together are fine too.
- A column holds the key of a related record. If that record can be of several types, index the type and the key together.
- Your team can sort or reorder by a column, or the list starts with that order. In a list that belongs to a tenant or a parent record, put the owner's column first.

It doesn't ask for an index on a [translated](../forms/translatable-fields.md) column, since no index on the column would help its order.

Shop adds the ones it needs in a migration:

::include[../../rust/examples/shop/database/migrations/2026_12_10_019000_index_the_order_lookups.rs#test-and-deploy/doctor/4]{meta='title="database/migrations/2026_12_10_019000_index_the_order_lookups.rs"'}

::include[../../go/examples/shop/database/migrations/index_the_order_lookups.go#test-and-deploy/doctor/4]{meta='title="database/migrations/index_the_order_lookups.go"'}

When a table reaches 100,000 rows, the command looks at three more things. Read about [large tables](performance.md#large-tables) to fix them:

- **The order.** The list's default order needs an index on all of its columns. The command prints the exact one, which ends with the record's key and starts with a tenant's or a parent's column.
- **The search.** The command can't see trigram or full-text indexes, so this finding may stay after you add one.
- **The count.** The finding goes away when the list uses :rust[`simple_paginate` or `cursor_paginate`]:go[`SimplePaginate` or `CursorPaginate`]. It stays with :rust[`count_limit`]:go[`CountLimit`], although that makes the count cheap.

### Settings

Some settings are fine while you develop but not in production:

- The queue uses `sync`, or the session is kept in a cookie. Choose others when you [deploy](deployment.md#setting-the-environment).
- The private disk may be public, or the browser's history isn't encrypted. Read about [private files](queues-and-files.md#files) and [the history](security.md#protecting-the-browsers-history).
- A resource sends [whole records](security.md#sending-whole-records).
- The files for [server rendering](performance.md#server-rendering) belong to an older release. Run `halogen:ssr` and restart Node.

:::rust
In Rust, the command also reports a panel that uses `any_user`, since every user of your application may then enter.
:::

### Tables of a feature

Some features need tables of their own, such as [notifications](../panels/notifications.md), [saved views](../tables/tabs-and-saved-views.md#saved-views), the [activity log](../resources/activity-log.md) or [imports](queues-and-files.md#preparing-for-imports). If you turned one on without its migration, the command names the missing table.

It also counts access tokens that belong to no panel. The [upgrade guide](../prologue/upgrade/0-5.md#token-panel) explains how to give them one.

### Texts without a translation

If the panel speaks more than one language, the command lists the texts that a language leaves in English, such as a label you added last week. Add them to that language's [file](../panels/languages.md#translating-your-own-texts). This is advice, so `--strict` still succeeds and your readiness route still answers `204`.

## Reading the report as JSON

If a script reads the result, ask for JSON:

```sh
laravel halogen:doctor --json --strict
```

At the top, the report has only `problems` and `panels`. Everything else is inside a panel:

| Path | Holds |
|---|---|
| `problems` | The number of findings and advisories. |
| `panels[].id`, `panels[].findings` | The name of a panel, and what is wrong with it. |
| `panels[].resources[]` | The `slug` and the `findings` of each resource. Its `policy` pairs each `ability` with the `method` that answers it. |
| `panels[].plugins[]` | The `id`, `name`, `version`, `schema` and `assetModules` of each plugin, and its :rust[`configSection`]:go[`settings`]. |
| `panels[].plugins[].advisories[]` | The `id`, `severity`, `summary`, `url` and `fixed` version of each known problem, with `--advisories`. |
| `panels[].themes`, `panels[].iconSets` | The themes and icon sets the panel uses. |
| `panels[].untranslated[]` | The `locale` and the `words` that it leaves in English. |

A plugin's `version` is `null` when it isn't known. In an advisory, `fixed` is `null` when no version fixes the problem. The `severity` is `low`, `medium`, `high` or `critical`.

:::rust
The `configSection` is `set` when your configuration has the plugin's section, `default` when it uses the default values, and `none` when the plugin has no settings.
:::

:::go
The `settings` are `checked` when the plugin checks its settings at boot, and `none` otherwise.
:::

Each asset module names its `module` and its `renderer`. The renderer is `null` for custom elements, which work with any.

## Checking a server before it gets traffic

Laravel answers `/up` as soon as the application runs. If your load balancer should also wait for the database and the disk, add a readiness route using the :rust[`readiness_route`]:go[`ReadinessRoute`] method:

::include[../../rust/examples/shop/docs/test-and-deploy/src/doctor.rs#test-and-deploy/doctor/18]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/doctor/admin/panel.go#test-and-deploy/doctor/18]{meta='title="admin/panel.go"'}

`GET /admin/ready` checks this panel alone, and answers with one of these statuses:

| Status | When |
|---|---|
| `204` | The panel can work. |
| `503` | A table or a column that the panel reads is missing, or the disk can't be written to. |
| `500` | The database can't be checked. |

It also answers `503` during [maintenance](deployment.md#pausing-the-panel). Anything else the command finds is advice, such as a missing index. It doesn't change the status, so a slow list never takes your servers out of the load balancer.

Nobody has to log in, and the answer doesn't say what is wrong. Run the command to see that. With `--strict`, the command fails on advice too.

The checks count rows and write a file, so the route accepts six requests a minute. Ask it during a release, and use `/up` for a check every few seconds.

## Tracing requests [#observability]

Laravel can send traces to a tool such as Grafana or Honeycomb, where you see what each request did. :rust[Turn on Laravel's `opentelemetry` feature, and then name]:go[Name] your application and the address of the collector:

```ini
OTEL_SERVICE_NAME=shop
OTEL_EXPORTER_OTLP_ENDPOINT=https://otel.example.com
```

Halogen adds these steps to each trace:

| Span | Covers |
|---|---|
| `halogen.authorize` | Checking policies and actions. |
| `halogen.validate` | Checking a form or an imported row. |
| `halogen.query` | Reading and counting records. |
| `halogen.write` | Saving, deleting and running actions. |

You may group them by `halogen.resource` and `halogen.action` to find the slowest page.

## Watching for security events

The panel sends an [event](../reference/events.md) when something happens that you may want to know about:

| Event | Sent when |
|---|---|
| `LoginFailed` | Somebody gives a wrong password, or may not enter the panel. The event holds the reason. |
| `SecondFactorFailed` | Somebody knows a password but gives a wrong code or passkey. |
| `Lockout` | Too many attempts stopped a login. |
| `LoggedIn` | A user logs in. :rust[`remembered`]:go[`Remembered`] is true when a cookie from an earlier login let them in without a password. |
| `LoggedOut` | A user logs out. |
| `PasswordResetRequested`, `PasswordReset` | Somebody asks for a reset link, or uses it. The first is sent even if no account has the address. |
| `AuthorizationDenied` | A user tries something they may not do. |
| `ExportDownloaded` | A user downloads an export. |
| `ImportStarted`, `ImportEnded` | An import starts, or ends with its count of written and refused rows. |

This listener reports each lockout:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/doctor.rs#test-and-deploy/doctor/observability-3]{meta='title="src/listeners/lockouts.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/doctor/listeners/lockouts.go#test-and-deploy/doctor/observability-3]{meta='title="listeners/lockouts.go"'}

:::rust
Laravel finds the listener by its `#[listener]` attribute. The events are in `halogen::events`.
:::

:::go
Pass `listeners.All` to `Listeners` in your `laravel.Options`. Most [account events](../reference/events.md#account-events), such as a changed email address, are in your log as `Panel account event`.
:::

These events hold logins, addresses and names of records. Decide who may read them, and how long you keep them. You may also [test that an event is sent](../testing/actions-and-accounts.md#events-and-notifications).

## Available methods

This method goes on the panel:

| Option | Rust | Go | Does |
|---|---|---|---|
| Readiness | `readiness_route` | `ReadinessRoute` | Tell a load balancer when a server is ready. |
