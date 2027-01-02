# Commands

Look up every Halogen command, the files it writes and the options it takes.

## Introduction

Some of Halogen's commands write the first version of your resources, pages and widgets. Others check your panels or clean up old files. Run them in your application's directory:

```sh
php artisan make:halogen-resource Product
```

To see every option of a command, put `help` before its name:

```sh
php artisan help make:halogen-resource
```

The commands come with the package, so there is nothing to register. If you leave out a name, the command asks for it.

## Installing Halogen

### halogen

This command adds a panel to your application:

```sh tab="React" tab-group="renderer"
php artisan halogen:install --renderer=react
```

```sh tab="Svelte" tab-group="renderer"
php artisan halogen:install --renderer=svelte
```

```sh tab="Vue" tab-group="renderer"
php artisan halogen:install --renderer=vue
```

`--renderer` names the [renderer](../getting-started/installation.md#choosing-a-renderer) that draws your panel: `react`, `vue` or `svelte`. If you leave it out, the command asks. For a renderer of your own, pass its class.

The command writes the panel in `app/Providers/AdminPanelProvider.php` and a test in `tests/Feature/AdminPanelTest.php`. It also adds the provider to `bootstrap/providers.php`, and offers to install Larastan, which [checks your columns](error-messages.md#compile-errors) while you write them.

The panel is called `admin` unless you pass another name, as in `php artisan halogen:install office`. The name is the panel's ID and its address.

You may add any of these flags. On a panel that you already have, the command adds the migrations and leaves the method in your panel to you:

| Flag | Adds |
|---|---|
| `--notifications` | The [bell](../panels/notifications.md#database) that keeps each user's messages. |
| `--saved-views` | [Saved views](../tables/tabs-and-saved-views.md#saved-views) of a list. |
| `--dashboard-layouts` | [Layouts](../widgets/dashboards.md#layouts) of the dashboards that each user arranges. |
| `--activity-log` | The [activity log](../resources/activity-log.md). |
| `--discussions` | [Comments](../panels/collaboration.md#discussions) on a record or a page, with the bell. |
| `--collaboration` | Drafts that several people [edit together](../panels/collaboration.md#collaborative-editing). |
| `--ai` | [Access tokens](../ai-and-api/access-tokens.md) and the tables for [connecting AI apps](../ai-and-api/oauth.md). |
| `--assistant` | The [assistant's](../ai-and-api/assistant.md) conversations and saved screens. It needs the `laravel/ai` package. |
| `--agents` | A skill for your [coding agent](../getting-started/ai-coding-agents.md). The command also prints how to connect the agent to the [development server](#halogenmcp). |

The command ends with the steps that are left and the address of your panel. The [installation guide](../getting-started/installation.md) goes through them one by one.

:::warning
While you develop and test, the first panel lets in every user who is signed in. In production, it lets nobody in. [Choose who may open it](../getting-started/installation.md#choosing-who-may-open-the-panel) before you deploy.
:::

### make

This command creates a user who can log in. It asks for whatever you leave out:

```sh
php artisan make:halogen-user --name="Olivia Martin" --email=admin@example.com --verified
```

| Option | Does |
|---|---|
| `--name` | Set the name. |
| `--email` | Set the email address. |
| `--password` | Set the password without a prompt. It then stays in your shell's history. |
| `--verified` | Mark the email address as verified. |
| `--set` | Set another column, as in `--set=role=admin`. You may repeat it. |
| `--panel` | Create a user of this panel, in the model of its guard. |
| `--force` | Create the user even if no panel lets them in. |

The command also asks for each column that your model casts to an enum, and for booleans such as `is_admin`.

Before it keeps the user, the command asks your panels' [access rules](../users/index.md) whether one of them lets the user in. If none does, it creates nothing and tells you so. You would otherwise have an account that can't log in.

When the user is created, the command prints the address of the first panel that lets them in. If your database has no users table yet, it asks you to run the migrations and stops.

## Writing files

The `make:halogen-*` commands write ordinary code for you to change. A few options work on most of them:

| Option | Does |
|---|---|
| `--panel` | Choose the panel, by its ID. The default is `admin`. |
| `--force`, `-f` | Replace a file that exists. Without it, the command stops. |

The classes go to a directory named after the panel, such as `app/Admin`. The panel finds the resources, the pages and the dashboards there by itself. A command adds an export, an import and a relation manager to the resource of the model, and a component to the asset module in your panel's provider.

If the file is laid out in another way, the command leaves it alone and prints the line to add. For anything else, such as an action, a widget or a plugin, it always prints the line.

### make

This command writes a [resource](../resources/index.md) for a model, with its policy and test:

```sh
php artisan make:halogen-resource Product --view
```

The command reads the model and the columns of its table, so run your migrations first. It fills in the fields, the columns, the filters and the relation managers. If the model has no policy, it writes one too, and asks whether nobody or everyone in the panel may manage the records.

| Option | Does |
|---|---|
| `--record-title-attribute` | Name each record by this column, such as `sku`. |
| `--view` | Give the View page [a permission of its own](../resources/viewing-records.md#letting-someone-read-a-record-they-cant-edit). |
| `--simple` | Create and edit records [in a modal](../resources/listing-records.md#simple-resources) instead of on pages. |
| `--all` | Write a resource for every model in `app/Models` that has none. Leave out the model and the title column. |

:::warning
By default, the policy it writes refuses everyone. If you choose everyone, [say who may do what](../users/policies.md) before you deploy.
:::

If your model belongs to another one, the form and the filters offer its records, for which your panel needs a resource of that model too. Without one, the form has a text field for the key. The command then prints the command that writes the missing resource, and the code to put in place of the field.

### make

This command writes a [relation manager](../resources/managing-relationships.md). Give it the model and the name of the relationship. Your panel needs a resource of the related model first. Without one, the command stops and tells you how to create it:

```sh
php artisan make:halogen-relation-manager Customer orders
```

It reads the table of the related model and fills in the fields, the columns and the filters. Then it adds the manager to the `relationManagers` of the owner's resource. If that method does more than return a list, the command prints the line to add.

Halogen fills in the owner's key when a record is saved, so the form doesn't need a field for it.

### make

This command adds an [export](../resources/exporting.md) of the table's columns to a resource, as a CSV file:

```sh
php artisan make:halogen-exporter Order
```

| Option | Does |
|---|---|
| `--xlsx` | Write an Excel workbook in the queue, beside the CSV file. It needs OpenSpout [5.21.0 or later](../resources/exporting.md). |

### make

This command adds an [import](../resources/importing.md). The rows are saved through your resource's form, so the form needs a field for each column you import:

```sh
php artisan make:halogen-importer Customer
```

### make

This command writes an [action](../actions/index.md):

```sh
php artisan make:halogen-action MarkAsShipped --model=Order --test
```

| Option | Does |
|---|---|
| `--model`, `-m` | Choose the model whose records it runs on. |
| `--bulk` | Run it on the [selected records](../actions/bulk-actions.md). |
| `--page` | Write an action for the header of a page. Leave out `--model` and `--bulk`. |
| `--input` | Ask for values in a [modal](../actions/modals.md#collecting-input) first. |

Add `--test` to write a test that runs the action on a record from the model's factory. The command prints where to add the action.

### make

This command writes a [page of your own](../panels/custom-pages.md):

```sh
php artisan make:halogen-page StoreSettings --form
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

The two store pages use the tenant of your panel. If the panel has none yet, name the model with `--model`.

### make

This command writes a [dashboard](../widgets/dashboards.md):

```sh
php artisan make:halogen-dashboard Sales
```

It writes `app/Admin/Dashboards/SalesDashboard.php`, where your panel finds it.

| Option | Does |
|---|---|
| `--home` | Make it the first page of the panel. A panel has one, so the command refuses if there is another. It also writes a widget that counts the records of your first resources. |
| `--panel` | Name the panel by its ID. The default is `admin`. |
| `--force`, `-f` | Replace the file of the same dashboard. |

A panel without a home of your own shows Halogen's.

### make

This command writes a [widget](../widgets/index.md) for your dashboard:

```sh
php artisan make:halogen-widget RecentOrders --table --model=Order
```

| Option | Does |
|---|---|
| `--stats` | Write a row of figures. This is the default. |
| `--chart` | Write a chart. |
| `--table` | List five records of the model that you name with `--model`: the latest, if it has timestamps. |
| `--element` | Draw the widget with a [custom element](../customization/custom-elements.md) of your own. |
| `--model` | Use the records of this model. To count several in a row of figures, repeat it, as in `--model=Order --model=Customer`. |
| `--resource` | Choose the resource that a table reads, if the model has several. |

The command prints the line that adds the widget to a dashboard.

If a resource of your panel lists the model, only users who may list its records see the count or the chart. If none does, everyone who opens the page sees it.

Without a model, a widget says "No data yet" until you give it your own figures.

### make

Halogen for Laravel PHP has no such command. The installer writes [another panel](../panels/index.md#multiple-panels) when you give it a name:

```sh tab="React" tab-group="renderer"
php artisan halogen:install wholesale --renderer=react
```

```sh tab="Svelte" tab-group="renderer"
php artisan halogen:install wholesale --renderer=svelte
```

```sh tab="Vue" tab-group="renderer"
php artisan halogen:install wholesale --renderer=vue
```

It writes `app/Providers/WholesalePanelProvider.php` and its test.

### make

This command writes a [cluster](../panels/navigation.md#clusters), which groups pages under one item of the menu:

```sh
php artisan make:halogen-cluster Catalog
```

### make

This command writes a [component of your own](../customization/custom-components.md), with its code for the server and the browser:

```sh
php artisan make:halogen-component StockGauge --column
```

| Option | Writes |
|---|---|
| No option | A form field. |
| `--column` | A table column. |
| `--entry` | An entry of an infolist. |
| `--element` | A [custom element](../customization/custom-elements.md), which needs no build step. |
| `--hook` | A [render hook](../customization/render-hooks.md). It needs `--element`. |

### make

This command writes `resources/css/halogen/theme.css`, the start of [a theme](../customization/themes.md#compiling-your-own-stylesheet):

```sh
php artisan make:halogen-theme
```

### make

This command writes a [plugin](../plugins/build-a-plugin.md) inside your application:

```sh
php artisan make:halogen-plugin StockAlerts --element
```

| Option | Does |
|---|---|
| `--element` | Draw its parts with [custom elements](../customization/custom-elements.md). |
| `--package` | Write [a package](../plugins/publish-a-plugin.md) that you can share. |
| `--migration` | Add a table of its own. |
| `--vendor` | Put your name before the package's, as in `acme/halogen-stock-alerts`. |
| `--repository` | Give the address of its repository. You need it, because the files of the package name it. |

The last three options are for a package, so they need `--package`.

To use a package that you wrote in your application, [install it](../plugins/index.md#install) like any other.

## Changing the templates

If you make the same change after every command, you may change the template it writes from. Copy the templates into your application first:

```sh
php artisan vendor:publish --tag=halogen-stubs
```

They go to `stubs/halogen`. Change the ones you want and delete the rest, since a command uses Halogen's own template when yours is missing. Running it again brings back missing files, but keeps the ones you changed. To replace those too, add `--force`.

For example, change `resource.stub` to start each resource with your own methods. Keep the words in double braces, such as `{{ model }}`, which the command fills in.

The first part of a name tells you what the template is for:

| Name | Written by |
|---|---|
| `panel-provider`, `panel-test`, `phpstan*` | `halogen:install` |
| `resource`, `policy`, `relation-manager` | The commands for a resource and a relation manager |
| `action*`, `page*`, `dashboard`, `widget`, `cluster` | The command of that name |
| `component*`, `element.*`, `elements.js`, `extensions.ts` | The command for a component |
| `plugin*`, `plugin/`, `package/` | The command for a plugin |

A policy that refuses everyone comes from Laravel's own `make:policy`.

Six more come from your panel's renderer. These are `component.field`, `component.column`, `component.entry`, `page.custom`, `theme.css` and `extensions.vite.config`. Copy the one you want to `stubs/halogen` from `vendor/halogen/halogen/react/stubs`, with `vue` or `svelte` in place of `react` if that is your renderer.

If you change `extensions.vite.config`, keep these words in double braces: `entry`, `out_dir`, `file_name`, `build_script`, `watch_script` and `external`. The build of [your components](../customization/custom-components.md#building-the-javascript) also needs a directory of its own, with a `manifest.json` in it. A plugin that you share keeps its frontend, with a build of its own, in `ui`.

## Checking the panels

The `halogen:doctor` command compares your panels with your database, and finds missing tables, columns and indexes:

```sh
php artisan halogen:doctor --strict
```

| Option | Does |
|---|---|
| `--strict` | Exit with `1` when it finds something. |
| `--advisories` | Also [look for known security problems](../production/health-checks.md#advisories) in Halogen. |
| `--json` | Print the report [as JSON](../production/health-checks.md#reading-the-report-as-json). |

It also looks at the panel's published assets, the queue and the settings of production. On your own machine, where `APP_ENV` is `local`, it also says what your PHPStan lacks to check your columns, which `--strict` doesn't count. For known security problems in your other packages, use `composer audit`.

You may run it in a test, so that a mistake never reaches production:

```php title="tests/Feature/DoctorTest.php"
use Illuminate\Support\Facades\Artisan;

it('has the tables and the indexes that the panel asks for', function () {
    expect(Artisan::call('halogen:doctor', ['--strict' => true]))->toBe(0, Artisan::output());
});
```

If the command can't read your database, it always fails. The page about [health checks](../production/health-checks.md#fixing-what-it-finds) explains each finding.

## Translating the panel

The `halogen:lang` command adds Halogen's messages to a language file of your application, so that you can translate the panel:

```sh
php artisan halogen:lang es
```

It writes to `lang/es.json`, with the English text as the key. The translation is the [community's](../panels/languages.md#community-languages) if the language has one, and empty otherwise. Messages that you translated already stay as they are. Run it again after an upgrade to get the messages that Halogen added. For English and Vietnamese it does nothing, because Halogen has them.

`halogen:doctor` lists the labels of your own that a language leaves in English.

[Translating the panel](../panels/languages.md#translations) explains the file.

## Cleaning up

The `halogen:prune` command deletes files and rows that aren't needed, such as old exports, uploads that were never saved and the old rows of a plugin:

```sh
php artisan halogen:prune
```

Run it every hour from your schedule:

```php title="routes/console.php"
use Illuminate\Support\Facades\Schedule;

Schedule::command('halogen:prune')->hourly();
```

If one part fails, the command goes on with the others and exits with `1` at the end. If it can't delete the record of an import's rows, it keeps the files of old exports and imports until the next run. See [what the cleanup deletes](../production/queues-and-files.md#schedule-halogenprune), and after how long.

## Erasing a user

The `halogen:forget-user` command erases a user from the tables that your panels keep, by their ID. Run it before you delete them:

```sh
php artisan halogen:forget-user 7
```

It prints how many rows it changed in each table. [Personal Data](../production/personal-data.md#removing-a-user) says what it deletes, what it empties and what is left for you.

| Option | Does |
|---|---|
| `--panel` | Name a panel that the user logs in to, by its ID. You need it if your panels have users of several models. |

## Running the panel in production

Two commands belong to a release:

```sh
php artisan halogen:cache
php artisan halogen:clear
```

`halogen:cache` checks what each panel declares. It caches the resources and pages that the panel discovers, and the files that its pages read. `halogen:clear` removes that cache. You rarely run them yourself, because Laravel's `optimize` and `optimize:clear` run them too. If a panel has a mistake, `halogen:cache` fails with its message.

### halogen

This command writes the script that Node runs to [draw pages on the server](../production/performance.md#server-rendering). Run it after each frontend build:

```sh
php artisan halogen:ssr
```

It writes to `bootstrap/ssr` and keeps a script of your own. At least one panel must turn on `ssr`, and all of those must share one renderer.

### Pausing the panel

The panel follows Laravel's own maintenance mode, so Halogen has no command for it. The `down` command shows a maintenance page on your whole application, and `up` brings it back:

```sh
php artisan down --retry=60 --refresh=15 --with-secret
php artisan up
```

| Option | Does |
|---|---|
| `--retry` | Tell clients to try again after this many seconds. |
| `--refresh` | Reload the page after this many seconds. |
| `--with-secret` | Print an address that lets you in. |
| `--secret` | Choose the secret in that address. |

Opening the address lets that browser through for 12 hours. If you have several servers, set `APP_MAINTENANCE_DRIVER=cache` and `APP_MAINTENANCE_STORE` to a cache they share, so that all of them see the change. See [releasing a version](../production/deployment.md#pausing-the-panel) for the other steps.

## Describing the API

The `halogen:openapi` command writes a [description of your HTTP API](../ai-and-api/http-api.md#export-the-api-description), which many tools can read:

```sh
php artisan halogen:openapi --panel=admin --output=openapi.json
```

| Option | Does |
|---|---|
| `--panel` | Choose the panel, which is `admin` by default. |
| `--output` | Write to this file instead of the terminal. |

## Helping a coding agent

The `halogen:mcp` command lets a [coding agent](../getting-started/ai-coding-agents.md#connecting-the-development-server) read your panels and these docs. Your agent starts it for you:

```sh
LOG_CHANNEL=stderr php artisan halogen:mcp
```

It needs the `laravel/mcp` package in your development dependencies.

It only works when `APP_ENV` is `local` or `testing`. The agent reads the command's output, so the log has to go to `stderr`.
