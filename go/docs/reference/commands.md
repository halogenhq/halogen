# Commands

Look up every Halogen command, the files it writes and the options it takes.

## Introduction

Some of Halogen's commands write the first version of your resources, pages and widgets. Others check your panels or clean up old files. Run them in your application's directory:

```sh
laravel make:halogen-resource Product
```

To see every option of a command, put `help` before its name:

```sh
laravel help make:halogen-resource
```

On a production server, run the same commands with your application's binary, as in `./shop halogen:doctor`.

The commands come with `console.New[models.User]()`. List it beside your panels in `Packages`, in your `laravel.Options`.

## Installing Halogen

### halogen

This command adds a panel to your application:

```sh tab="React" tab-group="renderer"
laravel halogen:install --renderer react
```

```sh tab="Svelte" tab-group="renderer"
laravel halogen:install --renderer svelte
```

```sh tab="Vue" tab-group="renderer"
laravel halogen:install --renderer vue
```

It writes `admin/panel.go` and its test, and lists the panel in `bootstrap/app.go`. Then run `go mod tidy`.

`--renderer` names the [renderer](../getting-started/installation.md#choosing-a-renderer) that draws your panel: `react`, `vue` or `svelte`. If you leave it out, the command asks. For a renderer of your own, pass the import path of its package. You need the option only the first time.

The command keeps the files you already have. You may run it again with any of these flags to add a feature:

| Flag | Adds |
|---|---|
| `--notifications` | The [bell](../panels/notifications.md#database) that keeps each user's messages. |
| `--saved-views` | [Saved views](../tables/tabs-and-saved-views.md#saved-views) of a list. |
| `--dashboard-layouts` | [Layouts](../widgets/dashboards.md#layouts) of the dashboards that each user arranges. |
| `--activity-log` | The [activity log](../resources/activity-log.md). |
| `--discussions` | [Comments](../panels/collaboration.md#discussions) on a record or a page. |
| `--collaboration` | Drafts that several people [edit together](../panels/collaboration.md#collaborative-editing). |
| `--imports` | A table that remembers which rows an [import](../resources/importing.md) has written. An import also needs the workflow tables, which you add with the line that the command prints. |
| `--ai` | [Access tokens](../ai-and-api/access-tokens.md) and the tables for [connecting AI apps](../ai-and-api/oauth.md), with the [MCP server](../ai-and-api/mcp-server.md). |
| `--assistant` | The [assistant's](../ai-and-api/assistant.md) conversations and saved screens. |
| `--agents` | A skill for your [coding agent](../getting-started/ai-coding-agents.md). The command also prints how to connect the agent to the [development server](#halogenmcp). |

The command ends with the steps that are left and the address of your panel. The [installation guide](../getting-started/installation.md) goes through them one by one.

:::warning
While you develop and test, the first panel lets in every user who is signed in. In production, it lets nobody in. [Choose who may open it](../getting-started/installation.md#choosing-who-may-open-the-panel) before you deploy.
:::

### make

This command creates a user who can log in. It asks for whatever you leave out:

```sh
laravel make:halogen-user --name "Olivia Martin" --email admin@example.com --verified
```

| Option | Does |
|---|---|
| `--name` | Set the name. The command asks for it only if your user model has a `name`. |
| `--email` | Set the email address. |
| `--password` | Set the password without a prompt. It then stays in your shell's history. |
| `--verified` | Mark the email address as verified. It fails unless your user model has an `email_verified_at` column. |
| `--role` and others | Set a column that holds one of your enums, such as `role`. The command asks for it if you leave it out. |
| `--is-admin` and others | Turn on a boolean column whose name starts with `is_`. |
| `--force` | Create the user even if no panel lets them in. |

Before it keeps the user, the command asks your panels' [access rules](../users/index.md) whether one of them lets the user in. If none does, it creates nothing and tells you so. You would otherwise have an account that can't log in.

When the user is created, the command prints the address of the first panel that lets them in. If your database has no users table yet, it asks you to run the migrations and stops.

## Writing files

The `make:halogen-*` commands write ordinary code for you to change. A few options work on most of them:

| Option | Does |
|---|---|
| `--dir` | Choose the panel's directory. The default is `admin`. |
| `--force`, `-F` | Replace a file that exists. Only the commands for a panel, a cluster and the templates have it. |

The commands also register what they write:

| What | Where |
|---|---|
| A panel | `Packages` in `bootstrap/app.go` |
| A migration | `All` in `database/migrations/migrations.go` |
| A resource, a page, a dashboard, a component, a plugin or a theme | The panel, in `panel.go` |
| A relation manager, an export or an import | The resource of the model |

If the file is laid out in another way, or your code sets the same thing in another place, the command leaves it alone and prints the line to add. For an action, a widget and a cluster it always prints the line, since you choose the place.

Your application checks at the start that the files of a panel exist. After you add a theme, or a component that needs a build, run the build before the next command.

### make

This command writes a [resource](../resources/index.md) for a model, with its access rules and test:

```sh
laravel make:halogen-resource Product --view
```

The command reads the model and the columns of its table, so run your migrations first. It fills in the fields, the columns, the filters and the relation managers. If the model has no policy, it writes one too, in the `policies` package, and asks whether nobody or everyone in the panel may manage the records.

| Option | Does |
|---|---|
| `--record-title-attribute` | Name each record by this column, such as `sku`. |
| `--view` | Give the View page [a permission of its own](../resources/viewing-records.md#letting-someone-read-a-record-they-cant-edit). |
| `--simple` | Create and edit records [in a modal](../resources/listing-records.md#simple-resources) instead of on pages. |
| `--all` | Write a resource for every model that has none. Leave out the model and the title column. |

:::warning
By default, the policy it writes refuses everyone. If you choose everyone, [say who may do what](../users/policies.md) before you deploy.
:::

If your model belongs to another one, the form and the filters offer its records, for which your panel needs a resource of that model too. Without one, the form has a text field for the key. The command then prints the command that writes the missing resource, and the code to put in place of the field.

### make

This command writes a [relation manager](../resources/managing-relationships.md). Give it the model and the name of the relationship. Your panel needs a resource of the related model first. Without one, the command stops and tells you how to create it:

```sh
laravel make:halogen-relation-manager Customer Orders
```

It reads the related model and its table, and fills in the fields, the columns and the filters.

It works with `has_many`, `has_many_through`, `morph_many`, `belongs_to_many`, `morph_to_many` and `morphed_by_many`. The command adds the manager to the resource of the owner.

Halogen fills in the owner's key when a record is saved, so the form doesn't need a field for it.

### make

This command adds an [export](../resources/exporting.md) of the table's columns, as a CSV file:

```sh
laravel make:halogen-exporter Order
```

| Option | Does |
|---|---|
| `--xlsx` | Write an Excel workbook in the queue, beside the CSV file. |

### make

This command adds an [import](../resources/importing.md). The rows are saved through your resource's form, so the form needs a field for each column you import:

```sh
laravel make:halogen-importer Customer
```

### make

This command writes an [action](../actions/index.md) and its test:

```sh
laravel make:halogen-action MarkAsShipped --model Order
```

| Option | Does |
|---|---|
| `--model` | Choose the model whose records it runs on. |
| `--bulk` | Run it on the [selected records](../actions/bulk-actions.md). |
| `--page` | Write an action for the header of a page, such as `--page Reports`. Leave out `--model` and `--bulk`. |
| `--input` | Ask for values in a [modal](../actions/modals.md#collecting-input) first. |

The command prints where to add the action.

The action asks the `Update` function of the model's policy, such as `policies.UpdateOrder`. If you have none, the command writes one that refuses everyone, for you to change.

### make

This command writes a [page of your own](../panels/custom-pages.md):

```sh
laravel make:halogen-page StoreSettings --form
```

| Option | Writes |
|---|---|
| No option | A page made of Halogen's components. |
| `--form` | A page with a form to save. |
| `--read-only` | A page that shows values and saves nothing. |
| `--custom` | A page [drawn by your own component](../panels/custom-pages.md#custom-pages). Add `--element` to draw it with a custom element. |
| `--profile` | A [profile page](../users/profile.md) of your own. |
| `--registration` | A [sign-up page](../users/registration.md) of your own. |
| `--tenant-registration` | A page to [open a new store](../users/tenant-domains-and-billing.md#register-a-store). |
| `--tenant-profile` | A page to edit the current store. |

The two store pages read the model from the page's name. To name it yourself, add `--model`.

### make

This command writes a [dashboard](../widgets/dashboards.md):

```sh
laravel make:halogen-dashboard Sales
```

It writes `admin/sales_dashboard.go` and adds the dashboard to your panel.

| Option | Does |
|---|---|
| `--home` | Make it the first page of the panel. A panel has one, so the command refuses if there is another. It also writes a widget that counts the records of your first resources. |
| `--dir` | Name the package of the panel. The default is `admin`. |
| `--force`, `-F` | Replace the file of the same dashboard. |

A panel without a home of your own shows Halogen's.

### make

This command writes a [widget](../widgets/index.md) for your dashboard:

```sh
laravel make:halogen-widget RecentOrders --table --model Order
```

| Option | Does |
|---|---|
| `--stats` | Write a row of figures. This is the default. |
| `--chart` | Write a chart. |
| `--table` | List five records of the model that you name with `--model`: the latest, if it has a `created_at` time. |
| `--model` | Use the records of this model. To count several in a row of figures, repeat it, as in `--model Order --model Customer`. |

The command prints the line that adds the widget to a dashboard.

If a resource of your panel lists the model, only users who may list its records see the count or the chart. If none does, everyone who opens the page sees it.

Without a model, a widget says "No data yet" until you give it your own figures.

### make

This command writes [another panel](../panels/index.md#multiple-panels):

```sh tab="React" tab-group="renderer"
laravel make:halogen-panel Wholesale --renderer react
```

```sh tab="Svelte" tab-group="renderer"
laravel make:halogen-panel Wholesale --renderer svelte
```

```sh tab="Vue" tab-group="renderer"
laravel make:halogen-panel Wholesale --renderer vue
```

It writes `wholesale/panel.go` and its test.

### make

This command writes a [cluster](../panels/navigation.md#clusters), which groups pages under one item of the menu:

```sh
laravel make:halogen-cluster Catalog
```

### make

This command writes a [component of your own](../customization/custom-components.md), with its code for the server and the browser:

```sh
laravel make:halogen-component StockGauge --column
```

| Option | Writes |
|---|---|
| No option | A form field. |
| `--column` | A table column. |
| `--entry` | An entry of an infolist. |
| `--element` | A [custom element](../customization/custom-elements.md), which needs no build step. |
| `--widget` | A widget. It needs `--element`. |
| `--hook` | A [render hook](../customization/render-hooks.md). It needs `--element`. |

### make

This command writes `resources/css/halogen/theme.css`, the start of [a theme](../customization/themes.md#compiling-your-own-stylesheet):

```sh
laravel make:halogen-theme
```

### make

This command writes a [plugin](../plugins/build-a-plugin.md) inside your application:

```sh
laravel make:halogen-plugin StockAlerts --element
```

| Option | Does |
|---|---|
| `--element` | Draw its parts with [custom elements](../customization/custom-elements.md). |
| `--module` | Write [a package](../plugins/publish-a-plugin.md) that you can share. |
| `--migration` | Add a table of its own. |
| `--vendor` | Put your name before the package's, as in `acme-halogen-stock-alerts`. |
| `--repository` | Give the address of its repository. You need it, because the module's path comes from it. |

The last three options are for a package, so they need `--module`.

To use a package that you wrote in your application, [install it](../plugins/index.md#install) like any other.

## Changing the templates

If you make the same change after every command, you may change the template it writes from. Copy the templates into your application first:

```sh
laravel halogen:stubs
```

They go to `stubs/halogen`. Change the ones you want and delete the rest, since a command uses Halogen's own template when yours is missing. Running it again brings back missing files, but keeps the ones you changed. To replace those too, add `--force`.

For example, change `resource.go.stub` to start each resource with your own access rules. Keep the words in double braces, such as `{{.Model}}`, which the command fills in.

The first part of a name tells you what the template is for:

| Name | Written by |
|---|---|
| `panel.*`, `*_migration` | `halogen:install` and the command for a panel |
| `resource.*`, `policy`, `relation_manager`, `exporter`, `importer` | The commands for a resource and its parts. An action writes a `policy` too. |
| `action.*`, `page.*`, `dashboard`, `widget.*`, `cluster` | The command of that name |
| `component.*`, `element.*` | The command for a component |
| `plugin.*`, `plugin/` | The command for a plugin |

Six more come from your panel's renderer. These are `component.field`, `component.column`, `component.entry`, `page.custom`, `theme.css` and `extensions.vite.config`.

If you change `extensions.vite.config`, keep these words in double braces: `entry`, `out_dir`, `file_name`, `build_script`, `watch_script` and `external`. The build of [your components](../customization/custom-components.md#building-the-javascript) also needs a directory of its own, with a `manifest.json` in it. A plugin that you share keeps its frontend, with a build of its own, in `ui`.

## Checking the panels

The `halogen:doctor` command compares your panels with your database, and finds missing tables, columns and indexes:

```sh
laravel halogen:doctor --strict
```

| Option | Does |
|---|---|
| `--strict` | Exit with `1` when it finds something. |
| `--advisories` | Also [look for known security problems](../production/health-checks.md#advisories) in Halogen and your plugins. |
| `--json` | Print the report [as JSON](../production/health-checks.md#reading-the-report-as-json). |

You may run it in a test, so that a mistake never reaches production:

```go title="tests/doctor_test.go"
import "testing"

func TestTheShopPassesTheDoctor(t *testing.T) {
	New(t).Command("halogen:doctor --strict").AssertSuccessful()
}

```

If the command can't read your database, it always fails. The page about [health checks](../production/health-checks.md#fixing-what-it-finds) explains each finding.

## Translating the panel

The `halogen:lang` command adds Halogen's messages to a language file of your application, so that you can translate the panel:

```sh
laravel halogen:lang es
```

It writes to `lang/es.json`, with the English text as the key. The translation is the [community's](../panels/languages.md#community-languages) if the language has one, and empty otherwise. Messages that you translated already stay as they are. Run it again after an upgrade to get the messages that Halogen added. For English and Vietnamese it does nothing, because Halogen has them.

[Translating the panel](../panels/languages.md#translations) explains the file.

## Cleaning up

The `halogen:prune` command deletes files and rows that aren't needed, such as old exports, uploads that were never saved and the old rows of a plugin:

```sh
laravel halogen:prune
```

Each panel already runs it every hour, so your schedule needs only the commands for workflows:

```go title="bootstrap/schedule.go"
import (
	"context"

	"go.laravel.com/schedule"
)

// Schedule recovers the workflows' stranded runs every five minutes and
// prunes their finished runs daily. Each panel prunes its own files every
// hour.
func Schedule(_ context.Context, s *schedule.Schedule) {
	s.Command("workflow:recover").EveryFiveMinutes()
	s.Command("workflow:prune").Daily()
}

```

If one part fails, the command goes on with the others and exits with `1` at the end. If it can't delete the record of an import's rows, it keeps the files of old exports and imports until the next run. See [what the cleanup deletes](../production/queues-and-files.md#schedule-halogenprune), and after how long.

## Erasing a user

The `halogen:forget-user` command erases a user from the tables that your panels keep, by their ID. Run it before you delete them:

```sh
laravel halogen:forget-user 7
```

It prints how many rows it changed in each table. [Personal Data](../production/personal-data.md#removing-a-user) says what it deletes, what it empties and what is left for you.

| Option | Does |
|---|---|
| `--panel` | Name a panel that the user logs in to, by its ID. You need it if your panels have users of several models. |

## Running the panel in production

### halogen

This command writes the script that Node runs to [draw pages on the server](../production/performance.md#server-rendering). Run it after each frontend build:

```sh
laravel halogen:ssr
```

It writes to `bootstrap/ssr` and keeps an `app.js` of your own. At least one panel must turn on `SSR`, and all of those must share one renderer.

### Pausing the panel

The `halogen:down` command shows a maintenance page on every panel, and `halogen:up` brings them back:

```sh
laravel halogen:down --retry=60 --refresh=15 --with-secret
laravel halogen:up
```

| Option | Does |
|---|---|
| `--retry` | Tell clients to try again after this many seconds. |
| `--refresh` | Reload the page after this many seconds. |
| `--with-secret` | Print an address that lets you in. |
| `--secret` | Choose the secret in that address, from letters, digits, `-` and `_`. |

Opening the address lets that browser through for 12 hours. Your servers need a cache they share, so that all of them see the change. See [releasing a version](../production/deployment.md#pausing-the-panel) for the other steps.

## Describing the API

The `halogen:openapi` command writes a [description of your HTTP API](../ai-and-api/http-api.md#export-the-api-description), which many tools can read:

```sh
laravel halogen:openapi --panel admin --output openapi.json
```

| Option | Does |
|---|---|
| `--panel` | Choose the panel, if several have an API. |
| `--output` | Write to this file instead of the terminal. |

## Helping a coding agent

The `halogen:mcp` command lets a [coding agent](../getting-started/ai-coding-agents.md#connecting-the-development-server) read your panels and these docs. Your agent starts it for you:

```sh
LOG_CHANNEL=stderr go run -tags halogen_dev_mcp . halogen:mcp
```

It only works when `APP_ENV` is `local` or `testing`. The agent reads the command's output, so the log has to go to `stderr`.
