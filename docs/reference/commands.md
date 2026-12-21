---
title: Commands
description: Find installation flags, generators, template overrides, release checks, retention settings and development tools.
type: reference
related:
  - getting-started/installation
  - reference/configuration
  - extending/build-a-plugin
  - test-and-deploy/doctor
  - test-and-deploy/workers
---

Check arguments with `laravel help <command>`. In production, invoke the application binary directly.

:::rust
`HalogenServiceProvider::<R>` selects the generator's renderer. Keep the default `generators` feature for installation, stubs and scaffolding.
:::

:::go
List `console.New[models.User]()` beside your panels in `laravel.Options.Packages`. You can also run commands with `go run . <command>`.
:::

## Installation [#halogeninstall]

:::rust
```sh
laravel halogen:install
```

The installer registers `src/admin` in `src/app.rs` and writes the dashboard, policy, boot test and user command. It enables `contract-checks` for tests. Complete any edits it reports, including required user columns.
:::

:::go
```sh
laravel halogen:install --renderer halogenhq.dev/halogen/react
```

The installer writes `admin/panel.go` and its boot test. Add the printed registration in `bootstrap/app.go` and run `go mod tidy`. Repeat installations can omit `--renderer` once the panel exists.
:::

The installer preserves existing files. Replace its development admission rule before deploying. Apply the printed registrations and migrate the stores you select.

| Flag | Adds |
|---|---|
| `--notifications` | Database notifications for the bell |
| `--saved-views` | Saved lists |
| `--activity-log` | Record history |
| `--discussions` | Discussion messages |
| `--collaboration` | Rich editor drafts |
| `--imports` | Imported rows and :rust[workflow tables if missing]:go[instructions to register `workflow.CreateTables`] |
| `--ai` | Personal access tokens and OAuth stores:go[, with MCP access] |
| `--assistant` | Conversations and saved screens |
| `--agents` | [Coding agent skill](../getting-started/coding-agents.md) and development server instructions |

`make:halogen-user` prompts for omitted values. Pass `--name` if the column exists, `--email` for login and `--verified` to set `email_verified_at`. Omit `--password` for a hidden prompt.

## Resources and relations

```sh
laravel make:halogen-resource Product --generate
```

| Option | Rust | Go | Does |
|---|---|---|---|
| Model | `--model` | `--model` | Names the model when omitted from positional arguments. |
| Source | `--path` | `--dir` | Selects a Rust model file or a Go panel directory. |
| Generate | `--generate`, `-G` | `--generate`, `-G` | Reads model columns. |
| Overwrite | `--force`, `-F` | `--force`, `-F` | Replaces existing files where supported. |

:::rust
Pass `--path src/models/product.rs` when `src/lib.rs` doesn't lead to the model. Commands that read no model reject model flags.
:::

:::go
`--dir` defaults to `admin`. It applies to installation and generators except panel and user creation. Apply printed registrations such as `Resources` and `RelationManagers`. Only panel, cluster and stub generation support `--force`.
:::

Migrate before generation. Review generated policies. They let every panel user manage records.

| Command | Arguments and flags |
|---|---|
| `make:halogen-resource Product` | `--record-title-attribute sku` labels records. `--view` gives View its own ability. `--simple` uses list modals. `--generate` fills fields, columns, filters and relation managers. |
| `make:halogen-resource --all` | Covers models without resources. Omit the model and title column.:rust[ Omit `--path` too.] |
| :rust[`make:halogen-relation-manager Customer orders`]:go[`make:halogen-relation-manager Customer Orders`] | Names the owner and relationship field. Generate related fields with `-G`. |
| `make:halogen-exporter Order` | Exports table columns as CSV. `-G` adds model columns. `--xlsx` queues a workbook :rust[instead of CSV]:go[alongside CSV]. |
| `make:halogen-importer Customer` | Writes rows through the resource form. Include each writable field there. |

Relation managers support `has_many`, `has_many_through`, `morph_many`, `belongs_to_many`, `morph_to_many` and `morphed_by_many`:rust[, plus `has_one`]. Let the relationship supply the owner key.

## Actions, pages and widgets [#makehalogen-action]

:::rust
```sh
laravel make:halogen-action MarkAsShipped --resource OrderResource
```
:::

:::go
```sh
laravel make:halogen-action MarkAsShipped --model Order
```
:::

Add `--bulk` for selected rows or `--input` for modal fields. For a page header, use `--page Reports` without :rust[`--resource`]:go[`--model`] or `--bulk`. Place the action using the printed setter.

| Command | Arguments and flags |
|---|---|
| `make:halogen-panel Wholesale` | Creates another panel:rust[ and registers it in `src/app.rs`]:go[. Supply `--renderer halogenhq.dev/halogen/react`]. |
| `make:halogen-cluster Catalog` | Groups pages under one navigation item and path. |
| `make:halogen-page StoreSettings` | Creates a schema page. Choose `--form` to save, `--read-only` for entries or `--custom` for typed props and a component. Add `--element` to `--custom` for a custom element. |
| `make:halogen-page` with a name | Choose `--profile`, `--registration`, `--tenant-registration` or `--tenant-profile`. Tenant pages infer the model from the name unless given `--model`.:rust[ Select another panel by ID type with `--panel Wholesale`.] |
| `make:halogen-widget RecentOrders` | `--stats` (default) or `--chart` counts records with `--model Order`. For a table use :rust[`--table --resource OrderResource` without model flags. `--without-dashboard` skips placement]:go[`--table --model Order`]. |

## Components and packages

| Command | Arguments and flags |
|---|---|
| `make:halogen-component StockGauge` | Generates a field, `--column` or `--entry` with props schema and browser code. `--element` generates a custom element and also supports `--widget` or `--hook`. |
| `make:halogen-theme` | Writes a Tailwind entry. Supply `Soft` and :rust[`--crate`]:go[`--module`] for a packaged preset. |
| `make:halogen-icon-set Phosphor` | Creates a standalone icon set without browser code. |
| `make:halogen-plugin StockAlerts` | Generates an application plugin. `--element` uses custom elements. Add :rust[`--crate`]:go[`--module`] for a standalone plugin and `--migration` for its own table. |

For icon sets, `PhosphorIcons` and `Phosphor` name the same package. Replace the drawings in `icons.json` and run the generated test with :rust[`assert_icon_set_conforms`]:go[`AssertIconSetConforms`]. Register a set with :rust[`icon_set`]:go[`IconSet`] and a theme preset with :rust[`theme_preset`]:go[`ThemePreset`].

Standalone repositories under `packages/` accept `--vendor` for naming. :rust[`--repository` supplies the manifest URL.]:go[`--repository` is required to derive the module path under `go/`.] [Install packaged plugins](../extending/plugins.md) separately.

## Generator stubs [#generators]

`laravel halogen:stubs` copies server and renderer templates into `stubs/halogen`. It fills gaps unless `--force` (`-F`) replaces edits. Keep only overrides. Deleting one restores the bundled template for future runs.

:::rust
For resource access, edit `policy.rs.stub`. Preserve `{{ uses }}`, `{{ policy }}` and `{{ model }}`. Check `user-command` templates for installer changes and `plugin.crate.*`, `theme.crate.*` and `plugin/` for packages.
:::

:::go
For resource access, edit `resource.go.stub`. Preserve `{{.Package}}`, `{{.Module}}`, `{{.Function}}` and `{{.Model}}` in the Go template. Check `plugin.module.*`, `theme.module.*` and `plugin/` for packages.
:::

| Family | Output |
|---|---|
| Panel, dashboard, cluster, policy | Access and navigation |
| Models and migrations | Installer storage |
| Resource, relation manager, action, page, widget | Declarations and tests |
| Component and element | Schemas, components and registrations |
| Plugin and theme | Application files and package repositories |
| Renderer | Browser templates and build settings |

Renderer stubs cover `component.field`, `component.column`, `component.entry`, `page.custom`, `theme.css` and `extensions.vite.config`. Keep `{{ entry }}`, `{{ out_dir }}`, `{{ file_name }}`, `{{ build_script }}`, `{{ watch_script }}` and `{{ external }}`. Isolate the [module build](../extending/asset-modules.md) with hashed chunks and its own `manifest.json`. Build plugins in `ui/`. Check generated registrations in a scratch application.

## Release checks [#halogendoctor]

Run `halogen:doctor` after migrations. `--strict` exits with `1` for findings. Inspection failures always fail. `--advisories` checks installed plugins against directory advisories. `--json` prints `panels` and the `problems` count. Each panel lists `id`, `findings`, `plugins`, `themes`, `iconSets` and `resources`.

::include[../../rust/examples/shop/docs/reference/tests/samples/commands.rs#reference/commands/17]{meta='title="tests/doctor.rs"'}

::include[../../go/examples/shop/docs/reference/commands/tests/doctor_test.go#reference/commands/17]{meta='title="tests/doctor_test.go"'}

## Cleanup [#halogenprune]

`halogen:prune` removes orphaned discussions and uploads left unused for 24 hours. It also removes expired or revoked tokens and OAuth codes after a day. Failed row cleanup preserves import files. Cleanup continues after errors and exits with `1` if any part failed.

| Option | Rust | Go | Does |
|---|---|---|---|
| Transfers | `exports_retention` | `ExportsRetention` | Keeps files and import rows one week by default. |
| Activity | `activity_log_retention` | `ActivityLogRetention` | Keeps entries indefinitely unless set. |
| Drafts | `collaboration_draft_retention` | `CollaborationDraftRetention` | Removes idle drafts after 30 days by default. |
| Assistant | `retention` | `Retention` | Keeps conversations for 90 days after the last message by default. |

:rust[Schedule hourly cleanup.]:go[Panels schedule hourly cleanup. Keep workflow maintenance on the application schedule.]

::include[../../rust/examples/shop/docs/reference/tests/samples/commands.rs#reference/commands/19]{meta='title="src/schedule.rs"'}

::include[../../go/examples/shop/bootstrap/schedule.go#reference/commands/19]{meta='title="bootstrap/schedule.go"'}

## Other commands

- `halogen:ssr` prepares `bootstrap/ssr` after frontend builds, preserving your `app.js`. Enable server rendering on at least one panel and use one renderer.
- [`halogen:openapi`](../integrations/http-api.md#export-the-api-description) accepts `--panel` and `--output`.
- `halogen:mcp` serves coding agents over standard input and output. Use `LOG_CHANNEL=stderr` and :rust[`cargo run --features halogen/dev-mcp -- halogen:mcp`]:go[`go run -tags halogen_dev_mcp . halogen:mcp`].

:::rust
`halogen:down` returns 503 across panels using shared cache. Set `--retry` and `--refresh` in seconds. Generate a bypass URL with `--with-secret` or supply `--secret` using letters, digits, `-` and `_`. Opening it grants 12 hours. `halogen:up` restores service.
:::

:::go
Drain traffic at the load balancer until readiness returns 204.
:::
