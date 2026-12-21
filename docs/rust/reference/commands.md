---
title: Console commands
description: Look up each Halogen console command, its arguments and flags, the files it writes and its exit status.
type: reference
related:
  - reference/index
  - extending/generators
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Run a command with `laravel <command>` while you develop, and with your application's built binary in production. `laravel help <command>` lists the arguments and flags of the release you run. `HalogenServiceProvider::<R>` and your panels register the commands, and the generators write components for the renderer `R`.

| Task | Command |
|---|---|
| Set up the panel and its first account | [`halogen:install`](#halogeninstall), [`make:halogen-user`](#makehalogen-user) |
| Generate a resource and related code | [`make:halogen-resource`](#makehalogen-resource) and the generators below |
| Inspect a release or remove expired data | [`halogen:doctor`](#halogendoctor), [`halogen:prune`](#halogenprune) |
| Write the files that render pages on the server | [`halogen:ssr`](#halogenssr) |
| Start or end maintenance | [`halogen:down`](#halogendown), [`halogen:up`](#halogenup) |
| Inspect an application from a coding agent | [`halogen:mcp`](#halogenmcp) |
| Export the HTTP API's description | [`halogen:openapi`](../../integrations/http-api.md#export-the-api-description), with `--panel` and `--output` |

## The flags every generator shares

`halogen:install`, `halogen:stubs` and the `make:halogen-*` generators need the `generators` feature, which is on by default. A generator finds your modules through the declarations and re-exports of `src/lib.rs`, sorts what it inserts and formats with your rustfmt settings. [Custom templates](../../extending/generators.md) change the files it writes.

Every `make:halogen-*` command takes these flags:

| Flag | Does |
|---|---|
| `--model <MODEL>` | Names the model, such as `Product`. A command that also takes the model as its argument refuses two different names. |
| `--path <FILE>` | Points at the model's file, relative to the application, when the modules of `src/lib.rs` don't lead to it |
| `-G`, `--generate` | Fills the generated code in from the model's columns |
| `-F`, `--force` | Overwrites the files that the command refuses to replace otherwise |

A command refuses a flag that doesn't apply. The action, importer and widget generators refuse `--generate` with a reason of their own, and a command that reads no model refuses `--model`, `--path` and `--generate`, naming the ones you passed:

```text
`make:halogen-cluster` reads no model, so it takes no --generate.
```

## Installation [#halogeninstall]

`halogen:install` writes the admin panel in `src/admin`, drawn by the renderer that `HalogenServiceProvider` names, with its dashboard, its policy in `src/policies/admin.rs`, the boot test `tests/panel_boots.rs` and the `make:halogen-user` command in `src/console/make_halogen_user.rs`. It registers the panel in `src/app.rs` and turns on `contract-checks` in your dev-dependencies. It leaves every file that exists as it is, so it can run again, and prints each edit it can't place.

```shell
laravel halogen:install
```

The policy's `view_panel` admits users in the `local` and `testing` environments only, and only those with a verified email address when `User` has `email_verified_at`. Replace it with your own rule before you deploy.

Each storage flag adds a model and its migration and prints the call that gives the panel the store. A store of the users' rows follows the key type of `User` and cascades when a user is deleted.

| Flag | Also writes |
|---|---|
| `--notifications` | The users' [database notifications](../../panels/notifications.md#database) |
| `--saved-views` | The lists' [saved views](../../tables/saved-views.md) |
| `--activity-log` | The [activity log](../../resources/activity-log.md) |
| `--discussions` | The [discussions](../../panels/collaboration.md#discussions) of records and pages |
| `--collaboration` | The drafts of the [collaborative fields](../../panels/collaboration.md#collaborative-editing) |
| `--imports` | The `imported_rows` table of the [imports](../../resources/exports.md), and the workflow tables unless a migration declares `workflow::tables!`. It warns when the queue's batch tables or the database notifications are missing. |
| `--ai` | The users' [personal access tokens](../../integrations/access.md) and the [OAuth server's](../../integrations/oauth.md) clients, consents, codes, tokens and identities |
| `--assistant` | The [assistant](../../integrations/assistant.md)'s conversations and saved [screens](../../integrations/screens.md), and prints the code that turns the assistant on |
| `--agents` | The [agent skill](../getting-started/coding-agents.md#install-the-skill) in `.agents/skills/halogen`, and prints the command that starts the development server |

## User creation [#makehalogen-user]

`make:halogen-user` is the command that the installer wrote into your application. It creates a user who logs in to the panel, asks for each value you leave out and hides the password as you type it. It checks the email's format, that no user has it yet, and your password rule. If the installer reported a column that it couldn't fill, such as Shop's role, complete the command's code first.

```shell
laravel make:halogen-user --name "Olivia Martin" --email admin@example.com --verified
```

| Flag | Does |
|---|---|
| `--name <NAME>` | The user's name, when the model has a `name` column |
| `--email <EMAIL>` | The email address that the user logs in with |
| `--password <PASSWORD>` | The user's password. Without it, the command asks for it. |
| `--verified` | Marks the email address as verified, when the model has `email_verified_at` |

## Resource generation [#makehalogen-resource]

`make:halogen-resource` writes `src/admin/resources/<plural>.rs` and registers the resource on the admin panel. It uses the model's policy, or writes one that lets every panel user manage the records, and leaves the model's file as it is. Without a model or `--all`, it asks for one.

```shell
laravel make:halogen-resource Product --generate
```

| Argument or flag | Does |
|---|---|
| `MODEL` | The model, such as `Product` |
| `--record-title-attribute <COLUMN>` | The column that labels the records, such as `sku`, in place of a text column such as `name` or `title` |
| `--view` | Authorizes the View page with the policy's own `view`, in place of `update` |
| `--simple` | A [simple resource](../../resources/pages.md), whose list creates and edits in modals |
| `--all` | Writes a resource for each model that has none. It takes no model, `--path` or `--record-title-attribute`. |
| `-G`, `--generate` | Fills the form, the table and the filters in, writes a relation manager for each has-many and belongs-to-many relation, and writes `tests/products_resource.rs`, the resource's smoke and snapshot tests |

Run the migrations first, so that the generator reads the columns' lengths and unique indexes. Review the generated policy and factories against your rules.

## Relation manager generation [#makehalogen-relation-manager]

`make:halogen-relation-manager` takes the owner model and the relation, a `#[has_many]`, `#[has_one]`, `#[has_many_through]`, `#[morph_many]`, `#[belongs_to_many]`, `#[morph_to_many]` or `#[morphed_by_many]` field. It writes `src/admin/relation_managers/<relation>.rs` and adds the manager to the owner's resource.

```shell
laravel make:halogen-relation-manager Customer orders
```

## Exporter generation [#makehalogen-exporter]

`make:halogen-exporter` adds the export method to the model's resource. The export takes the table's columns and streams a CSV file of the records that the list selects.

```shell
laravel make:halogen-exporter Order --xlsx
```

| Flag | Does |
|---|---|
| `--xlsx` | Writes an Excel workbook instead, which the queue writes and a database notification links to |
| `-G`, `--generate` | Exports the model's own columns as well |

## Importer generation [#makehalogen-importer]

`make:halogen-importer` adds the import method to the model's resource. An import writes each row through the resource's form, so its columns are the form's writable fields: add a missing input to the form before you generate the import.

```shell
laravel make:halogen-importer Customer
```

## Page generation [#makehalogen-page]

`make:halogen-page` writes one kind of page in the panel's `pages` module and registers it. A schema page comes with its test in `tests/<name>_page.rs`. A custom page comes with its component, and with the asset module's setup when the application has none.

```shell
laravel make:halogen-page StoreSettings --form
```

| Flag | Writes |
|---|---|
| None | A [schema page](../../panels/pages.md#schema-pages) |
| `--form` | A schema page whose form `mount` fills and `submit` saves, with a test of the save |
| `--read-only` | A schema page whose entries show what `mount` reads |
| `--custom` | A [custom page](../../panels/pages.md#custom-pages), which a component of your asset module renders with typed props |
| `--element` | With `--custom`, the page's component as a [custom element](../../extending/custom-elements.md), which every renderer hosts |
| `--profile` | The signed-in user's [profile](../../users-and-access/profile.md), which leads the user menu |
| `--registration` | The panel's [sign-up page](../../users-and-access/registration.md) for guests |
| `--tenant-registration` | The page that [registers a tenant](../../users-and-access/tenant-pages.md), with the user as its member |
| `--tenant-profile` | The current tenant's profile |
| `--panel <PANEL>` | The panel that the page joins, by its ID type, such as `Wholesale`, in place of the admin panel |

A tenant's page takes its model from `--model`, or else from its name, as `RegisterStore` gives `Store`. It refuses `--path` and `--generate`.

## Panel generation [#makehalogen-panel]

`make:halogen-panel` writes another panel, drawn by the renderer that `HalogenServiceProvider` names. The name is its ID type, whose snake case names its module and whose kebab case its path, so `Wholesale` writes `src/wholesale/mod.rs` at `/wholesale`. It registers the panel in `src/app.rs`.

```shell
laravel make:halogen-panel Wholesale
```

The panel admits whom `AdminPolicy::view_panel` admits until you give it a rule of its own.

## Cluster generation [#makehalogen-cluster]

`make:halogen-cluster` writes a [cluster](../../panels/navigation.md#clusters) type in `src/admin/clusters/`, which needs no registration. A resource or a page that names the cluster shares its navigation item and URL prefix.

```shell
laravel make:halogen-cluster Catalog
```

## Widget generation [#makehalogen-widget]

`make:halogen-widget` writes a [widget](../../widgets/index.md#write-a-widget) in `src/admin/widgets/` and places it on the dashboard. The widget's name comes from its type.

```shell
laravel make:halogen-widget RecentOrders --table --resource OrderResource
```

| Flag | Writes |
|---|---|
| `--stats` | A stats overview, the default. With `--model`, it shows the model's count. |
| `--chart` | A line chart. With `--model`, it counts the records created each day. |
| `--table` | A table of the records of the resource that `--resource` names. It takes no `--model` or `--path`. |
| `--resource <RESOURCE>` | The resource of a table widget |
| `--without-dashboard` | Leaves the widget off the dashboard, for a resource's page |

## Component generation [#makehalogen-component]

`make:halogen-component` writes the component's Rust props, its props' `.schema.json` and its browser code, and registers it in the asset module. For the application's first module, it also writes the Vite configuration, the build and watch scripts and the panel's registration, and prints the setup commands.

```shell
laravel make:halogen-component StockGauge --column
```

| Flag | Writes |
|---|---|
| None | A form field |
| `--column` | A table column |
| `--entry` | An infolist entry |
| `--element` | The component as a custom element in `public/halogen/components/`, which `public/halogen/elements.js` registers, with no build step |
| `--widget` | With `--element`, a widget's content |
| `--hook` | With `--element`, a [render hook's](../../extending/render-hooks.md) component |

## Action generation [#makehalogen-action]

`make:halogen-action` writes the action's module and its test, and prints the setter that places it. Name what runs it with `--resource` or `--page`. Without either, the command fails with `Name what runs the action: --resource, or --page for a page's header.`

```shell
laravel make:halogen-action MarkAsShipped --resource OrderResource
```

| Flag | Does |
|---|---|
| `--resource <RESOURCE>` | Runs the action on a record of the resource, with the resource's model and policy |
| `--bulk` | With `--resource`, runs the action on the records selected in the resource's table |
| `--page <PAGE>` | Runs the action from the header of a schema or custom page, on no record. It takes no `--resource`. |
| `--input` | Gives the action an input struct, which its modal asks for before it runs |

## Theme generation [#makehalogen-theme]

`make:halogen-theme` writes the Tailwind entry `resources/css/halogen/theme.css`, which compiles the renderer's stylesheet with your components' utilities, and loads `/build/halogen/theme.css` in the panel with `.theme(..)`. It prints the commands that install the CLI and the renderer's package and compile the theme.

```shell
laravel make:halogen-theme
```

| Argument or flag | Does |
|---|---|
| `NAME` | With `--crate`, the theme, such as `Soft` |
| `--crate` | Makes the theme a repository under `packages/`, with its crate in `rust/`, its npm package in `ui/` and its CI, release and compatibility workflows. Any panel layers it with `theme_preset`. |
| `--vendor <VENDOR>` | With `--crate`, the vendor of a community theme, which names the crate `<vendor>-halogen-<name>-theme` |
| `--repository <URL>` | With `--crate`, the repository's URL, which the manifests name |

## Icon set generation [#makehalogen-icon-set]

`make:halogen-icon-set` writes the repository of an [icon set](../../panels/branding.md#icon-sets) under `packages/`, with its crate in `rust/` and no frontend. A trailing `Icons` in the name is dropped, so `Phosphor` and `PhosphorIcons` both write `packages/halogen-phosphor-icons`, whose set has the ID `phosphor-icons`.

```shell
laravel make:halogen-icon-set Phosphor --repository https://github.com/acme/halogen-phosphor-icons
```

| Argument or flag | Does |
|---|---|
| `NAME` | The set, such as `Phosphor`, which names its type and its crate |
| `--vendor <VENDOR>` | Names the crate `<vendor>-halogen-<name>-icons`, whose ID keeps the vendor |
| `--repository <URL>` | The repository's URL, which the crate's manifest names. Without it, the command reminds you to set it. |

The crate's `icons.json` starts with a square for each place where a panel shows an icon of its own, each named under the set's ID, and its `IconSet` gives every alias one of them. Its test runs `assert_icon_set_conforms` and boots a panel that adds the set. The repository holds the README, the changelog, the license, and the CI, release and compatibility workflows, the last of which runs the plugin directory's `icon-set` check. The command prints the `cargo add` line for your application and the `.icon_set::<..>()` call for your panel.

## Plugin generation [#makehalogen-plugin]

`make:halogen-plugin` writes an application plugin in `src/admin/plugins/`, with a configuration section, its embedded asset module, the panel's registration and a conformance test.

```shell
laravel make:halogen-plugin Reviews
```

| Flag | Does |
|---|---|
| `--element` | Writes the asset module as custom elements, which every renderer hosts, with a render hook's notice |
| `--crate` | Makes the plugin the repository `packages/halogen-<name>`, with its crate in `rust/`, its frontend in `ui/`, its docs, license and workflows, and prints the application's setup steps |
| `--vendor <VENDOR>` | With `--crate`, names the crate `<vendor>-halogen-<name>` |
| `--repository <URL>` | With `--crate`, the repository's URL, which the crate's manifest names |
| `--migration` | With `--crate`, a migration of the plugin's own table, which the plugin registers, and CI that runs the tests on SQLite, PostgreSQL, MySQL and MariaDB |

[Build a plugin](../../extending/build-a-plugin.md) walks through the generated plugin, and [Package and publish a plugin](../../extending/publish-a-plugin.md) tests the crate outside your application.

## Generator templates [#halogenstubs]

`halogen:stubs` copies the server's and the renderer's generator templates to `stubs/halogen`, where the generators read them first. A second run fills in the templates that are missing and leaves the others, unless you pass `-F` or `--force`.

```shell
laravel halogen:stubs
```

## Release inspection [#halogendoctor]

`halogen:doctor` inspects each panel's database and runtime settings. Run it after the migrations. The report lists each panel's findings, its resources' policies, its plugins with their versions, schema versions, asset modules and configuration sections, its themes with the version of the theme contract that each targets, and its icon sets by their IDs.

```shell
laravel halogen:doctor --strict
```

::include[../../../rust/examples/shop/docs/reference/tests/samples/commands.rs#reference/commands/17]{meta='title="tests/doctor.rs"'}

| Flag | Does |
|---|---|
| `--strict` | Exits with `1` when the report finds a problem. Without it, the command exits with `0` whatever it finds. |
| `--advisories` | Fetches the plugin directory's security advisories and counts each one that names an installed plugin's version as a problem. The command fails when it can't fetch them. |
| `--json` | Prints the report as one JSON document on the standard output: `panels`, each with its `id`, `findings`, `plugins`, `themes`, `iconSets` and `resources`, and `problems`, the count of findings and advisories |

An error during the inspection fails either mode. [Check a release with halogen:doctor](../../test-and-deploy/doctor.md) explains each finding.

## Coding agents [#halogenmcp]

`halogen:mcp` serves the documentation of the installed version, the panels' declarations and the doctor's findings to a [coding agent](../getting-started/coding-agents.md), as an MCP server over the standard input and output. It takes no flags and runs until the agent closes the input.

```shell
cargo run --features halogen/dev-mcp -- halogen:mcp
```

Only a build with the `dev-mcp` feature has the command. The server lists no tool where `APP_ENV` isn't `local` or `testing`. It fails when the application writes its log to the standard output, and asks you to start it with `LOG_CHANNEL=stderr`.

## Retention cleanup [#halogenprune]

`halogen:prune` deletes each panel's expired files and stored rows. A part that fails is reported in the error log, the rest of the cleanup goes on, and the command exits with `1`. While the record of an import's rows can't be deleted, the panel's export and import files stay, since the files are how the panel knows its imports. One prune runs at a time on the servers that share a cache store: another prints that the command is already running and exits with `0`.

```shell
laravel halogen:prune
```

Schedule it every hour in the function that `#[schedule::tasks]` marks in `src/schedule.rs`, and watch the scheduler for failed runs:

::include[../../../rust/examples/shop/docs/reference/tests/samples/commands.rs#reference/commands/19]{meta='title="src/schedule.rs"'}

| Data | Deleted when |
|---|---|
| Temporary uploads | No save took them within 24 hours |
| Export and import files, and the imports' row records | Older than `exports_retention`, one week by default |
| Activity entries | Older than `activity_log_retention`. Kept when it is unset. |
| Discussion messages | Their record was deleted |
| Collaborative drafts | Idle beyond `collaboration_draft_retention`, 30 days by default |
| Personal access tokens, OAuth codes and OAuth tokens | More than a day past their expiry or revocation |

## Server rendering [#halogenssr]

`halogen:ssr` writes to `bootstrap/ssr` what renders the pages of every panel with `ssr()`: the renderer's `halogen.js`, `halogen.json` with the panels' messages and asset versions, and `app.js`, which Node runs. An `app.js` that the application wrote stays as it is. Run it on each deploy, after the application's frontend builds.

```shell
laravel halogen:ssr
```

It exits with `1` when no panel has `ssr()`, and when two that have it use different renderers, since the application runs one SSR server. [Render pages on the server](../../test-and-deploy/performance.md#server-rendering) covers the process that it prepares.

## Maintenance mode [#halogendown]

`halogen:down` holds every panel in [maintenance](../../test-and-deploy/deployment.md#hold-the-panels-in-maintenance). The web servers must share the default cache store, so the command refuses the `memory` and `discard` stores. Running it again replaces the options and the secret.

```shell
laravel halogen:down --with-secret --retry=60
```

A panel's request gets a `503` with the maintenance page, or with JSON for a request that asks for it. The readiness probe, the MCP server and the OAuth endpoints answer a bare `503`.

| Flag | Does |
|---|---|
| `--with-secret` | Generates a secret of 32 letters and digits and prints its URL |
| `--secret <SECRET>` | Takes your own secret, of letters, digits, `-` and `_` |
| `--retry <SECONDS>` | Sets the `Retry-After` header |
| `--refresh <SECONDS>` | Sets the `Refresh` header, so the browser reloads the page |

Opening `{panel}/{secret}`, such as `/admin/{secret}`, sets an encrypted bypass cookie for 12 hours. The cache keeps only the secret's SHA-256 hash.

## End of maintenance [#halogenup]

`halogen:up` clears the shared marker, and the panels answer again. When the panels aren't in maintenance, the command says so and changes nothing.

```shell
laravel halogen:up
```

## See also

- **How-to** [Customize the generators](../../extending/generators.md)
- **How-to** [Deploy a panel](../../test-and-deploy/deployment.md)
- **How-to** [Check a release with halogen:doctor](../../test-and-deploy/doctor.md)
- **Explanation** [Types, boot checks and request checks](../concepts/type-safety.md)
- **Testing** [Smoke-test every resource](../../test-and-deploy/set-up-tests.md#smoke-tests)
