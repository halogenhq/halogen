---
title: Doctor and observability
description: Inspect a migrated database, gate a release on readiness and use traces and events to investigate panel requests.
type: how-to
related:
  - test-and-deploy/deployment
  - test-and-deploy/workers
  - test-and-deploy/performance
  - reference/events
  - extending/plugins
---

Run `halogen:doctor` with the release's configuration after migrations. A [boot test](set-up-tests.md#smoke-tests) checks the declarations. The doctor compares them with the database and tries writing and deleting a file on the panel's files disk.

```sh
laravel halogen:doctor --strict
```

Without `--strict`, the command reports findings. With it, any finding fails the command. Check the panel ID first when the application serves several panels.

## Read the report as JSON

```sh
laravel halogen:doctor --json --strict --advisories
```

`--advisories` fetches the plugin directory's `advisories.toml` from GitHub. A failed fetch fails the command. Run this check in CI if production lacks network access. Check plugins without a recorded version separately.

| Key | What to inspect |
|---|---|
| `problems` | Total findings and matching advisories. |
| `panels` | Each panel's `id` and `findings`. |
| `plugins` | `id`, `name`, `version`, `schema`, `assetModules` and :rust[`configSection`]:go[`settings`]. Each module names its `module` and `renderer`. A null renderer denotes custom elements. |
| `advisories` | With the flag, each match's `id`, `severity`, `summary`, `url` and `fixed`. A null `fixed` means there's no listed fix. |
| `themes`, `iconSets` | Theme IDs and contract versions, and registered icon set IDs. |
| `resources` | The `slug`, `findings` and `policy` entries pairing each `ability` with its `method`. |

A plugin with no recorded version has a null `version`. :rust[`configSection` is `set` for supplied configuration, `default` when the panel uses the plugin's defaults and `none` when the plugin has no settings.]:go[`settings` is `checked` for a plugin with `CheckSettings` and `none` otherwise.] For each advisory, read `severity` (`low`, `medium`, `high` or `critical`) and follow `url` for the affected versions.

## Fix a database finding

Start with the named table and column. Check that the migration ran on the model's connection. Compare a nullable column with :rust[an `Option`]:go[a pointer or a type that can scan nulls]. The doctor doesn't compare database types.

- Give a [unique rule](../forms/validation.md) a matching unique index. Include the tenant key when uniqueness belongs to one tenant.
- Index a belongs-to key. For a polymorphic relationship, index the type and key together.
- Index the columns used for sorting and reordering. Shop's migration covers the order's user lookup and the category list's position sort.

::include[../../rust/examples/shop/database/migrations/2026_12_10_019000_index_the_order_lookups.rs#test-and-deploy/doctor/4]{meta='title="database/migrations/2026_12_10_019000_index_the_order_lookups.rs"'}

::include[../../go/examples/shop/database/migrations/index_the_order_lookups.go#test-and-deploy/doctor/4]{meta='title="database/migrations/index_the_order_lookups.go"'}

At 100,000 rows, inspect the [whole default order](../tables/search.md#index-the-default-order), including the key that breaks ties. Put tenant, parent and equality conditions first. Check [search and count plans](performance.md#large-tables) separately. A warning can persist with a count limit or a search index. The doctor doesn't inspect trigram or full-text indexes.

## Resolve panel findings

- Replace :rust[`any_user`, ]`sync` queues and cookie sessions in production. Review [history encryption](security.md) and [private storage](workers.md#keep-the-files-disk-private) if either check was disabled.
- Migrate the stores you enabled, including notifications, saved views, the activity log, discussions, assistant data and access tokens. Check [tokens missing a panel](../upgrade/0-5.md#token-panel) before issuing replacements.
- Check [import receipts and workflow tables](workers.md#give-imports-their-tables) on their respective connections.
- If the pages in `bootstrap/ssr` don't match the release, run `halogen:ssr` and restart Node.
- Review resources that send whole records. Keep [projection](security.md) enabled unless every returned attribute is safe to disclose.

## Probe a release before it takes traffic

Enable the panel's readiness route for the load balancer.

::include[../../rust/examples/shop/docs/test-and-deploy/src/doctor.rs#test-and-deploy/doctor/18]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/doctor/admin/panel.go#test-and-deploy/doctor/18]{meta='title="admin/panel.go"'}

`GET /admin/ready` needs no login and answers with no body.

| Status | When |
|---|---|
| `503` | A table or a column that the panel reads is missing, or the files disk can't be written to. |
| `500` | The database can't be inspected. |
| `204` | Anything else. The other findings, such as a missing index, are advice and never change the status. |

Run the command to read the findings. `--strict` fails on advice too. The route counts rows and writes to storage, so it allows six requests per minute. Use `/up` for frequent liveness checks.

## Observability

:rust[Enable Laravel Rust's `opentelemetry` feature alongside the database feature. ]Set `OTEL_SERVICE_NAME` and `OTEL_EXPORTER_OTLP_ENDPOINT` for your collector. Group spans by `halogen.resource` and `halogen.action`.

| Span | Work |
|---|---|
| `halogen.authorize` | Policy and action checks |
| `halogen.validate` | Form rules:rust[ and imported rows] |
| `halogen.write` | Changes:rust[, including reorders], deletes and action handlers |
| `halogen.query` | Record reads and counts:rust[, global search and export batches] |

### Follow a security event

Filter by panel, then by login and IP before sign-in or by actor afterward. Restrict log access. Paths, addresses and identifiers can identify users.

| [Events](../reference/events.md) | What to check |
|---|---|
| `LoginFailed`, `Lockout` | Distinguish refused credentials or admission from throttling. |
| `LoggedIn`, `LoggedOut` | Check `remembered` when a session starts without a password. |
| `PasswordResetRequested`, `PasswordReset` | A request alone doesn't establish that the address has an account. |
| `AuthorizationDenied` | Look for an authenticated `403` or a save denied with a toast. |
| `ExportDownloaded` | Match the actor and resource to the download. |
| `ImportStarted`, `ImportEnded` | Compare queued, written and refused rows. |

:rust[Read account events in `halogen::events`.]:go[For account changes, filter `Panel account event` by the `event` type in `accounts`.] Register a lockout listener :rust[with `#[listener]`]:go[through `laravel.Options.Listeners`] and [test the event](test-actions.md#events-and-notifications).

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/doctor.rs#test-and-deploy/doctor/observability-3]{meta='title="src/listeners/lockouts.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/doctor/listeners/lockouts.go#test-and-deploy/doctor/observability-3]{meta='title="listeners/lockouts.go"'}
