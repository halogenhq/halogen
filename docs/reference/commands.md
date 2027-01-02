---
title: Commands
description: Look up every Halogen command, the files it writes and the options it takes.
---

## Introduction

Some of Halogen's commands write the first version of your resources, pages and widgets. Others check your panels or clean up old files. Run them in your application's directory:

:::rust
```sh
laravel make:halogen-resource Product
```
:::

:::go
```sh
laravel make:halogen-resource Product
```
:::

:::php
```sh
php artisan make:halogen-resource Product
```
:::

To see every option of a command, put `help` before its name:

:::rust
```sh
laravel help make:halogen-resource
```
:::

:::go
```sh
laravel help make:halogen-resource
```
:::

:::php
```sh
php artisan help make:halogen-resource
```
:::

:::rust
On a production server, run the same commands with your application's binary, as in `./shop halogen:doctor`.
:::

:::go
On a production server, run the same commands with your application's binary, as in `./shop halogen:doctor`.
:::

:::php
The commands come with the package, so there is nothing to register. If you leave out a name, the command asks for it.
:::

:::rust
Before you have a panel, the commands come with `HalogenServiceProvider`. [Add it to your providers](../getting-started/installation.md) before you install Halogen. Once your application has a panel, the panel brings the same commands.

The installer, `halogen:stubs` and every `make:halogen-*` command need the `generators` feature, which is on by default.
:::

:::go
The commands come with `console.New[models.User]()`. List it beside your panels in `Packages`, in your `laravel.Options`.
:::

## Installing Halogen [#halogeninstall]

### halogen:install

This command adds a panel to your application:

:::rust
```sh
laravel halogen:install
```

It writes the panel, its policy and a test in `src/admin`, `src/policies` and `tests`. It also writes the [`make:halogen-user`](#makehalogen-user) command and adds the panel to `src/app.rs`.
:::

:::go
```sh
laravel halogen:install --renderer {renderer}
```

It writes `admin/panel.go` and its test, and lists the panel in `bootstrap/app.go`. Then run `go mod tidy`.

`--renderer` names the [renderer](../getting-started/installation.md#choosing-a-renderer) that draws your panel: `react`, `vue` or `svelte`. If you leave it out, the command asks. For a renderer of your own, pass the import path of its package. You need the option only the first time.
:::

:::php
```sh
php artisan halogen:install --renderer={renderer}
```

`--renderer` names the [renderer](../getting-started/installation.md#choosing-a-renderer) that draws your panel: `react`, `vue` or `svelte`. If you leave it out, the command asks. For a renderer of your own, pass its class.

The command writes the panel in `app/Providers/AdminPanelProvider.php` and a test in `tests/Feature/AdminPanelTest.php`. It also adds the provider to `bootstrap/providers.php`, and offers to install Larastan, which [checks your columns](error-messages.md#compile-errors) while you write them.

The panel is called `admin` unless you pass another name, as in `php artisan halogen:install office`. The name is the panel's ID and its address.
:::

:rust[The command keeps the files you already have. You may run it again with any of these flags to add a feature:]:go[The command keeps the files you already have. You may run it again with any of these flags to add a feature:]:php[You may add any of these flags. On a panel that you already have, the command adds the migrations and leaves the method in your panel to you:]

:::rust
| Flag | Adds |
|---|---|
| `--notifications` | The [bell](../panels/notifications.md#database) that keeps each user's messages. |
| `--saved-views` | [Saved views](../tables/tabs-and-saved-views.md#saved-views) of a list. |
| `--dashboard-layouts` | [Layouts](../widgets/dashboards.md#layouts) of the dashboards that each user arranges. |
| `--activity-log` | The [activity log](../resources/activity-log.md). |
| `--discussions` | [Comments](../panels/collaboration.md#discussions) on a record or a page. |
| `--collaboration` | Drafts that several people [edit together](../panels/collaboration.md#collaborative-editing). |
| `--imports` | A table that remembers which rows an [import](../resources/importing.md) has written. An import also needs the workflow tables, which the command adds if you have none. |
| `--ai` | [Access tokens](../ai-and-api/access-tokens.md) and the tables for [connecting AI apps](../ai-and-api/oauth.md). |
| `--assistant` | The [assistant's](../ai-and-api/assistant.md) conversations and saved screens. |
| `--agents` | A skill for your [coding agent](../getting-started/ai-coding-agents.md). The command also prints how to connect the agent to the [development server](#halogenmcp). |
:::

:::go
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
:::

:::php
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
:::

The command ends with the steps that are left and the address of your panel. The [installation guide](../getting-started/installation.md) goes through them one by one.

:::warning
While you develop and test, the first panel lets in every user who is signed in:rust[ and, if your users table has `email_verified_at`, has a verified email address]. In production, it lets nobody in. [Choose who may open it](../getting-started/installation.md#choosing-who-may-open-the-panel) before you deploy.
:::

### make:halogen-user

This command creates a user who can log in. It asks for whatever you leave out:

:::rust
```sh
laravel make:halogen-user --name "Olivia Martin" --email admin@example.com --verified
```
:::

:::go
```sh
laravel make:halogen-user --name "Olivia Martin" --email admin@example.com --verified
```
:::

:::php
```sh
php artisan make:halogen-user --name="Olivia Martin" --email=admin@example.com --verified
```
:::

:::rust
| Option | Does |
|---|---|
| `--name` | Set the name. The command asks for it only if your user model has a `name`. |
| `--email` | Set the email address. |
| `--password` | Set the password without a prompt. It then stays in your shell's history. |
| `--verified` | Mark the email address as verified. The command has this option only if your user model has an `email_verified_at` column. |
| `--role` and others | Set a column that holds one of your enums, such as `role`. The command asks for it if you leave it out. |
| `--is-admin` and others | Turn on a boolean column whose name starts with `is_`. |
| `--force` | Create the user even if no panel lets them in. |
:::

:::go
| Option | Does |
|---|---|
| `--name` | Set the name. The command asks for it only if your user model has a `name`. |
| `--email` | Set the email address. |
| `--password` | Set the password without a prompt. It then stays in your shell's history. |
| `--verified` | Mark the email address as verified. It fails unless your user model has an `email_verified_at` column. |
| `--role` and others | Set a column that holds one of your enums, such as `role`. The command asks for it if you leave it out. |
| `--is-admin` and others | Turn on a boolean column whose name starts with `is_`. |
| `--force` | Create the user even if no panel lets them in. |
:::

:::php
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
:::

Before it keeps the user, the command asks your panels' [access rules](../users/index.md) whether one of them lets the user in. If none does, it creates nothing and tells you so. You would otherwise have an account that can't log in.

When the user is created, the command prints the address of the first panel that lets them in. If your database has no users table yet, it asks you to run the migrations and stops.

:::rust
The installer writes this command into your application, so you may change it. If you add a role to your user later, add it to the command too, or delete the file and run `halogen:install` again.
:::

## Writing files

The `make:halogen-*` commands write ordinary code for you to change. A few options work on most of them:

:::rust
| Option | Does |
|---|---|
| `--model` | Name the model, when you don't give it as the first argument. |
| `--path` | Give the model's file, such as `src/models/product.rs`, when `src/lib.rs` doesn't lead to it. |
| `--force`, `-F` | Replace a file that exists. Without it, the command stops. |

A command that needs no model, such as the one for a cluster, refuses the first two. Halogen registers most of what it writes for you, and prints any step that is left.

The tests of the admin panel go in `tests/admin/`, and those of another panel in a directory of its own, such as `tests/wholesale/`. Each directory is [one test program](../testing/index.md#running-the-tests), and the command adds the file to its `main.rs`.
:::

:::go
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
:::

:::php
| Option | Does |
|---|---|
| `--panel` | Choose the panel, by its ID. The default is `admin`. |
| `--force`, `-f` | Replace a file that exists. Without it, the command stops. |

The classes go to a directory named after the panel, such as `app/Admin`. The panel finds the resources, the pages and the dashboards there by itself. A command adds an export, an import and a relation manager to the resource of the model, and a component to the asset module in your panel's provider.

If the file is laid out in another way, the command leaves it alone and prints the line to add. For anything else, such as an action, a widget or a plugin, it always prints the line.
:::

### make:halogen-resource

This command writes a [resource](../resources/index.md) for a model, with its :rust[policy and test]:go[access rules and test]:php[policy and test]:

:::rust
```sh
laravel make:halogen-resource Product --view
```
:::

:::go
```sh
laravel make:halogen-resource Product --view
```
:::

:::php
```sh
php artisan make:halogen-resource Product --view
```
:::

The command reads the model and the columns of its table, so run your migrations first. It fills in the fields, the columns, the filters and the relation managers. If the model has no policy, it writes one too:go[, in the `policies` package], and asks whether nobody or everyone in the panel may manage the records.

:::rust
| Option | Does |
|---|---|
| `--record-title-attribute` | Name each record by this column, such as `sku`. |
| `--view` | Give the View page [a permission of its own](../resources/viewing-records.md#letting-someone-read-a-record-they-cant-edit). |
| `--simple` | Create and edit records [in a modal](../resources/listing-records.md#simple-resources) instead of on pages. |
| `--all` | Write a resource for every model that has none. Leave out the model, `--path` and the title column. |
| `--panel` | Write it for another panel, as in `--panel Wholesale`. The default is the admin panel. |
:::

:::go
| Option | Does |
|---|---|
| `--record-title-attribute` | Name each record by this column, such as `sku`. |
| `--view` | Give the View page [a permission of its own](../resources/viewing-records.md#letting-someone-read-a-record-they-cant-edit). |
| `--simple` | Create and edit records [in a modal](../resources/listing-records.md#simple-resources) instead of on pages. |
| `--all` | Write a resource for every model that has none. Leave out the model and the title column. |
:::

:::php
| Option | Does |
|---|---|
| `--record-title-attribute` | Name each record by this column, such as `sku`. |
| `--view` | Give the View page [a permission of its own](../resources/viewing-records.md#letting-someone-read-a-record-they-cant-edit). |
| `--simple` | Create and edit records [in a modal](../resources/listing-records.md#simple-resources) instead of on pages. |
| `--all` | Write a resource for every model in `app/Models` that has none. Leave out the model and the title column. |
:::

:::warning
By default, the policy it writes refuses everyone. If you choose everyone, [say who may do what](../users/policies.md) before you deploy.
:::

If your model belongs to another one, the form and the filters offer its records, for which your panel needs a resource of that model too. Without one, the form has a text field for the key. The command then prints the command that writes the missing resource, and the code to put in place of the field.

### make:halogen-relation-manager

This command writes a [relation manager](../resources/managing-relationships.md). Give it the model and the name of the relationship. Your panel needs a resource of the related model first. Without one, the command stops and tells you how to create it:

:::rust
```sh
laravel make:halogen-relation-manager Customer orders
```

It reads the related model and its table, and fills in the fields, the columns and the filters.

It works with `has_one`, `has_many`, `has_many_through`, `morph_many`, `belongs_to_many`, `morph_to_many` and `morphed_by_many`.

| Option | Does |
|---|---|
| `--panel` | Write it for another panel, as in `--panel Wholesale`. The default is the admin panel. |
:::

:::go
```sh
laravel make:halogen-relation-manager Customer Orders
```

It reads the related model and its table, and fills in the fields, the columns and the filters.

It works with `has_many`, `has_many_through`, `morph_many`, `belongs_to_many`, `morph_to_many` and `morphed_by_many`. The command adds the manager to the resource of the owner.
:::

:::php
```sh
php artisan make:halogen-relation-manager Customer orders
```

It reads the table of the related model and fills in the fields, the columns and the filters. Then it adds the manager to the `relationManagers` of the owner's resource. If that method does more than return a list, the command prints the line to add.
:::

Halogen fills in the owner's key when a record is saved, so the form doesn't need a field for it.

### make:halogen-exporter

This command adds an [export](../resources/exporting.md) of the table's columns:rust[, as a CSV file]:go[, as a CSV file]:php[ to a resource, as a CSV file]:

:::rust
```sh
laravel make:halogen-exporter Order
```
:::

:::go
```sh
laravel make:halogen-exporter Order
```
:::

:::php
```sh
php artisan make:halogen-exporter Order
```
:::

:::rust
| Option | Does |
|---|---|
| `--xlsx` | Write an Excel workbook in the queue, instead of the CSV file. |
:::

:::go
| Option | Does |
|---|---|
| `--xlsx` | Write an Excel workbook in the queue, beside the CSV file. |
:::

:::php
| Option | Does |
|---|---|
| `--xlsx` | Write an Excel workbook in the queue, beside the CSV file. It needs OpenSpout [5.21.0 or later](../resources/exporting.md). |
:::

### make:halogen-importer

This command adds an [import](../resources/importing.md). The rows are saved through your resource's form, so the form needs a field for each column you import:

:::rust
```sh
laravel make:halogen-importer Customer
```
:::

:::go
```sh
laravel make:halogen-importer Customer
```
:::

:::php
```sh
php artisan make:halogen-importer Customer
```
:::

### make:halogen-action [#makehalogen-action]

This command writes an [action](../actions/index.md):rust[ and its test]:go[ and its test]:

:::rust
```sh
laravel make:halogen-action MarkAsShipped --model Order
```
:::

:::go
```sh
laravel make:halogen-action MarkAsShipped --model Order
```
:::

:::php
```sh
php artisan make:halogen-action MarkAsShipped --model=Order --test
```
:::

| Option | Does |
|---|---|
| `--model`:php[, `-m`] | Choose the model whose records it runs on. |
| `--bulk` | Run it on the [selected records](../actions/bulk-actions.md). |
| `--page` | Write an action for the header of a page:rust[, such as `--page Reports`]:go[, such as `--page Reports`]. Leave out `--model` and `--bulk`. |
| `--input` | Ask for values in a [modal](../actions/modals.md#collecting-input) first. |

:::rust
The model needs a resource in your panel. If it has several, or if its resource is in another panel, choose one with `--resource`, as in `--resource DraftResource`.
:::

:php[Add `--test` to write a test that runs the action on a record from the model's factory.] The command prints where to add the action.

:::go
The action asks the `Update` function of the model's policy, such as `policies.UpdateOrder`. If you have none, the command writes one that refuses everyone, for you to change.
:::

### make:halogen-page

This command writes a [page of your own](../panels/custom-pages.md):

:::rust
```sh
laravel make:halogen-page StoreSettings --form
```
:::

:::go
```sh
laravel make:halogen-page StoreSettings --form
```
:::

:::php
```sh
php artisan make:halogen-page StoreSettings --form
```
:::

| Option | Writes |
|---|---|
| No option | A page made of Halogen's components. |
| `--form` | A page with a form to save. |
| `--read-only` | A page that shows values and saves nothing. |
| `--custom` | A page [drawn by your own component](../panels/custom-pages.md#custom-pages). Add `--element` to draw it with a custom element. |
| :rust[`--record Order`]:go[`--record Order`]:php[`--record=Order`] | A page of [one record](../resources/record-pages.md) of the model:rust[. Add `--form` to save it.]:go[, with a form to save.]:php[. Add `--form` to save it.] |
| `--profile` | A [profile page](../users/profile.md) of your own. |
| `--registration` | A [sign-up page](../users/registration.md) of your own. |
| `--tenant-registration` | A page to [open a new store](../users/tenant-domains-and-billing.md#register-a-store). |
| `--tenant-profile` | A page to edit the current store. |

:::rust
The two store pages read the model from the page's name. To name it yourself, add `--model`. If you have more than one panel, choose one with `--panel`, as in `--panel Wholesale`.
:::

:::go
The two store pages read the model from the page's name. To name it yourself, add `--model`.
:::

:::php
The two store pages use the tenant of your panel. If the panel has none yet, name the model with `--model`.
:::

### make:halogen-dashboard

This command writes a [dashboard](../widgets/dashboards.md):

:::rust
```sh
laravel make:halogen-dashboard Sales
```

It writes `src/admin/dashboards/sales.rs` and adds the dashboard to your panel.
:::

:::go
```sh
laravel make:halogen-dashboard Sales
```

It writes `admin/sales_dashboard.go` and adds the dashboard to your panel.
:::

:::php
```sh
php artisan make:halogen-dashboard Sales
```

It writes `app/Admin/Dashboards/SalesDashboard.php`, where your panel finds it.
:::

:::rust
| Option | Does |
|---|---|
| `--home` | Make it the first page of the panel. A panel has one, so the command refuses if there is another. It also writes a widget that counts the records of your first resources. |
| `--panel` | Write it for another panel, as in `--panel Wholesale`. The default is the admin panel. |
| `--force`, `-F` | Replace the file of the same dashboard. |

A home goes to `src/admin/dashboard.rs`, where `make:halogen-widget` adds the widgets you write later.
:::

:::go
| Option | Does |
|---|---|
| `--home` | Make it the first page of the panel. A panel has one, so the command refuses if there is another. It also writes a widget that counts the records of your first resources. |
| `--dir` | Name the package of the panel. The default is `admin`. |
| `--force`, `-F` | Replace the file of the same dashboard. |
:::

:::php
| Option | Does |
|---|---|
| `--home` | Make it the first page of the panel. A panel has one, so the command refuses if there is another. It also writes a widget that counts the records of your first resources. |
| `--panel` | Name the panel by its ID. The default is `admin`. |
| `--force`, `-f` | Replace the file of the same dashboard. |
:::

A panel without a home of your own shows Halogen's.

### make:halogen-widget

This command writes a [widget](../widgets/index.md) for your dashboard:

:::rust
```sh
laravel make:halogen-widget RecentOrders --table --model Order
```

| Option | Does |
|---|---|
| `--stats` | Write a row of figures. This is the default. |
| `--chart` | Write a chart. |
| `--table` | List five records of the model that you name with `--model`: the latest, if the table of its resource sorts by `created_at`. |
| `--model` | Use the records of this model. To count several in a row of figures, repeat it, as in `--model Order --model Customer`. |
| `--resource` | Choose the resource that a table reads, if the model has several. |
| `--without-dashboard` | Don't add the widget to the dashboard. |
| `--panel` | Write it for another panel, as in `--panel Wholesale`. The default is the admin panel. |

If your panel has a home of your own, as in `src/admin/dashboard.rs`, the command adds the widget there. Otherwise, it prints the line for you to add.
:::

:::go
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
:::

:::php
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
:::

If a resource of your panel lists the model, only users who may list its records see the count or the chart. If none does, everyone who opens the page sees it.

Without a model, a widget says "No data yet" until you give it your own figures.

### make:halogen-panel

:rust[This command writes [another panel](../panels/index.md#multiple-panels):]:go[This command writes [another panel](../panels/index.md#multiple-panels):]:php[Halogen for Laravel PHP has no such command. The installer writes [another panel](../panels/index.md#multiple-panels) when you give it a name:]

:::rust
```sh
laravel make:halogen-panel Wholesale
```

It writes `src/wholesale/mod.rs` and adds the panel to `src/app.rs`.
:::

:::go
```sh
laravel make:halogen-panel Wholesale --renderer {renderer}
```

It writes `wholesale/panel.go` and its test.
:::

:::php
```sh
php artisan halogen:install wholesale --renderer={renderer}
```

It writes `app/Providers/WholesalePanelProvider.php` and its test.
:::

### make:halogen-cluster

This command writes a [cluster](../panels/navigation.md#clusters), which groups pages under one item of the menu:

:::rust
```sh
laravel make:halogen-cluster Catalog
```
:::

:::go
```sh
laravel make:halogen-cluster Catalog
```
:::

:::php
```sh
php artisan make:halogen-cluster Catalog
```
:::

### make:halogen-component

This command writes a [component of your own](../customization/custom-components.md), with its code for the server and the browser:

:::rust
```sh
laravel make:halogen-component StockGauge --column
```
:::

:::go
```sh
laravel make:halogen-component StockGauge --column
```
:::

:::php
```sh
php artisan make:halogen-component StockGauge --column
```
:::

:::rust
| Option | Writes |
|---|---|
| No option | A form field. |
| `--column` | A table column. |
| `--entry` | An entry of an infolist. |
| `--element` | A [custom element](../customization/custom-elements.md), which needs no build step. |
| `--widget` | A widget. It needs `--element`. |
| `--hook` | A [render hook](../customization/render-hooks.md). It needs `--element`. |
:::

:::go
| Option | Writes |
|---|---|
| No option | A form field. |
| `--column` | A table column. |
| `--entry` | An entry of an infolist. |
| `--element` | A [custom element](../customization/custom-elements.md), which needs no build step. |
| `--widget` | A widget. It needs `--element`. |
| `--hook` | A [render hook](../customization/render-hooks.md). It needs `--element`. |
:::

:::php
| Option | Writes |
|---|---|
| No option | A form field. |
| `--column` | A table column. |
| `--entry` | An entry of an infolist. |
| `--element` | A [custom element](../customization/custom-elements.md), which needs no build step. |
| `--hook` | A [render hook](../customization/render-hooks.md). It needs `--element`. |
:::

### make:halogen-theme

This command writes `resources/css/halogen/theme.css`, the start of [a theme](../customization/themes.md#compiling-your-own-stylesheet):

:::rust
```sh
laravel make:halogen-theme
```
:::

:::go
```sh
laravel make:halogen-theme
```
:::

:::php
```sh
php artisan make:halogen-theme
```
:::

### make:halogen-plugin

This command writes a [plugin](../plugins/build-a-plugin.md) inside your application:

:::rust
```sh
laravel make:halogen-plugin StockAlerts --element
```
:::

:::go
```sh
laravel make:halogen-plugin StockAlerts --element
```
:::

:::php
```sh
php artisan make:halogen-plugin StockAlerts --element
```
:::

| Option | Does |
|---|---|
| `--element` | Draw its parts with [custom elements](../customization/custom-elements.md). |
| :rust[`--crate`]:go[`--module`]:php[`--package`] | Write [a package](../plugins/publish-a-plugin.md) that you can share. |
| `--migration` | Add a table of its own. |
| `--vendor` | Put your name before the package's, as in :rust[`acme-halogen-stock-alerts`]:go[`acme-halogen-stock-alerts`]:php[`acme/halogen-stock-alerts`]. |
| `--repository` | Give the address of its repository.:go[ You need it, because the module's path comes from it.]:php[ You need it, because the files of the package name it.] |

The last three options are for a package, so they need :rust[`--crate`]:go[`--module`]:php[`--package`].

To use a package that you wrote in your application, [install it](../plugins/index.md#install) like any other.

## Changing the templates [#generators]

If you make the same change after every command, you may change the template it writes from. Copy the templates into your application first:

:::rust
```sh
laravel halogen:stubs
```
:::

:::go
```sh
laravel halogen:stubs
```
:::

:::php
```sh
php artisan vendor:publish --tag=halogen-stubs
```
:::

They go to `stubs/halogen`. Change the ones you want and delete the rest, since a command uses Halogen's own template when yours is missing. Running it again brings back missing files, but keeps the ones you changed. To replace those too, add `--force`.

:::rust
For example, change `policy.rs.stub` to start each policy with your own rules. Keep the words in double braces, such as `{{ model }}`, which the command fills in.
:::

:::go
For example, change `resource.go.stub` to start each resource with your own access rules. Keep the words in double braces, such as `{{.Model}}`, which the command fills in.
:::

:::php
For example, change `resource.stub` to start each resource with your own methods. Keep the words in double braces, such as `{{ model }}`, which the command fills in.
:::

The first part of a name tells you what the template is for:

:::rust
| Name | Written by |
|---|---|
| `panel.*`, `model.*`, `migration.*`, `user-command.*` | `halogen:install` |
| `resource.*`, `policy.*`, `relation-manager.*` | The commands for a resource and a relation manager |
| `action.*`, `page.*`, `dashboard`, `widget.*`, `cluster` | The command of that name |
| `component.*`, `element.*`, `elements`, `extensions.*` | The command for a component |
| `plugin.*`, `plugin/` | The command for a plugin |
:::

:::go
| Name | Written by |
|---|---|
| `panel.*`, `*_migration` | `halogen:install` and the command for a panel |
| `resource.*`, `policy`, `relation_manager`, `exporter`, `importer` | The commands for a resource and its parts. An action writes a `policy` too. |
| `action.*`, `page.*`, `dashboard`, `widget.*`, `cluster` | The command of that name |
| `component.*`, `element.*` | The command for a component |
| `plugin.*`, `plugin/` | The command for a plugin |
:::

:::php
| Name | Written by |
|---|---|
| `panel-provider`, `panel-test`, `phpstan*` | `halogen:install` |
| `resource`, `policy`, `relation-manager` | The commands for a resource and a relation manager |
| `action*`, `page*`, `dashboard`, `widget`, `cluster` | The command of that name |
| `component*`, `element.*`, `elements.js`, `extensions.ts` | The command for a component |
| `plugin*`, `plugin/`, `package/` | The command for a plugin |

A policy that refuses everyone comes from Laravel's own `make:policy`.
:::

Six more come from your panel's renderer. These are `component.field`, `component.column`, `component.entry`, `page.custom`, `theme.css` and `extensions.vite.config`.:php[ Copy the one you want to `stubs/halogen` from `vendor/halogen/halogen/react/stubs`, with `vue` or `svelte` in place of `react` if that is your renderer.]

If you change `extensions.vite.config`, keep these words in double braces: `entry`, `out_dir`, `file_name`, `build_script`, `watch_script` and `external`. The build of [your components](../customization/custom-components.md#building-the-javascript) also needs a directory of its own, with a `manifest.json` in it. A plugin that you share keeps its frontend, with a build of its own, in `ui`.

## Checking the panels [#halogendoctor]

The `halogen:doctor` command compares your panels with your database, and finds missing tables, columns and indexes:

:::rust
```sh
laravel halogen:doctor --strict
```
:::

:::go
```sh
laravel halogen:doctor --strict
```
:::

:::php
```sh
php artisan halogen:doctor --strict
```
:::

:::rust
| Option | Does |
|---|---|
| `--strict` | Exit with `1` when it finds something. |
| `--advisories` | Also [look for known security problems](../production/health-checks.md#advisories) in Halogen and your plugins. |
| `--json` | Print the report [as JSON](../production/health-checks.md#reading-the-report-as-json). |
:::

:::go
| Option | Does |
|---|---|
| `--strict` | Exit with `1` when it finds something. |
| `--advisories` | Also [look for known security problems](../production/health-checks.md#advisories) in Halogen and your plugins. |
| `--json` | Print the report [as JSON](../production/health-checks.md#reading-the-report-as-json). |
:::

:::php
| Option | Does |
|---|---|
| `--strict` | Exit with `1` when it finds something. |
| `--advisories` | Also [look for known security problems](../production/health-checks.md#advisories) in Halogen. |
| `--json` | Print the report [as JSON](../production/health-checks.md#reading-the-report-as-json). |

It also looks at the panel's published assets, the queue and the settings of production. On your own machine, where `APP_ENV` is `local`, it also says what your PHPStan lacks to check your columns, which `--strict` doesn't count. For known security problems in your other packages, use `composer audit`.
:::

You may run it in a test, so that a mistake never reaches production:

::include[../../rust/examples/shop/docs/reference/tests/samples/commands.rs#reference/commands/17]{meta='title="tests/doctor.rs"'}

::include[../../go/examples/shop/docs/reference/commands/tests/doctor_test.go#reference/commands/17]{meta='title="tests/doctor_test.go"'}

::include[../../php/examples/shop/tests/Samples/HealthTest.php#reference/commands/17]{meta='title="tests/Feature/DoctorTest.php"'}

If the command can't read your database, it always fails. The page about [health checks](../production/health-checks.md#fixing-what-it-finds) explains each finding.

## Translating the panel [#halogenlang]

:::rust
The `halogen:lang` command adds Halogen's messages to a language file of your application, so that you can translate the panel:

```sh
laravel halogen:lang es
```

It writes to `lang/es.json`, with the English text as the key. The translation is the [community's](../panels/languages.md#community-languages) if the language has one, and empty otherwise. Messages that you translated already stay as they are. Run it again after an upgrade to get the messages that Halogen added. For English and Vietnamese it does nothing, because Halogen has them.
:::

:::go
The `halogen:lang` command adds Halogen's messages to a language file of your application, so that you can translate the panel:

```sh
laravel halogen:lang es
```

It writes to `lang/es.json`, with the English text as the key. The translation is the [community's](../panels/languages.md#community-languages) if the language has one, and empty otherwise. Messages that you translated already stay as they are. Run it again after an upgrade to get the messages that Halogen added. For English and Vietnamese it does nothing, because Halogen has them.
:::

:::php
The `halogen:lang` command adds Halogen's messages to a language file of your application, so that you can translate the panel:

```sh
php artisan halogen:lang es
```

It writes to `lang/es.json`, with the English text as the key. The translation is the [community's](../panels/languages.md#community-languages) if the language has one, and empty otherwise. Messages that you translated already stay as they are. Run it again after an upgrade to get the messages that Halogen added. For English and Vietnamese it does nothing, because Halogen has them.

`halogen:doctor` lists the labels of your own that a language leaves in English.
:::

[Translating the panel](../panels/languages.md#translations) explains the file.

## Cleaning up [#halogenprune]

The `halogen:prune` command deletes files and rows that aren't needed, such as old exports, uploads that were never saved and the old rows of a plugin:

:::rust
```sh
laravel halogen:prune
```
:::

:::go
```sh
laravel halogen:prune
```
:::

:::php
```sh
php artisan halogen:prune
```
:::

:::rust
Run it every hour from your schedule:
:::

:::go
Each panel already runs it every hour, so your schedule needs only the commands for workflows:
:::

:::php
Run it every hour from your schedule:
:::

::include[../../rust/examples/shop/docs/reference/tests/samples/commands.rs#reference/commands/19]{meta='title="src/schedule.rs"'}

::include[../../go/examples/shop/bootstrap/schedule.go#reference/commands/19]{meta='title="bootstrap/schedule.go"'}

::include[../../php/examples/shop/docs/routes/prune.php#reference/commands/19]{meta='title="routes/console.php"'}

If one part fails, the command goes on with the others and exits with `1` at the end. If it can't delete the record of an import's rows, it keeps the files of old exports and imports until the next run. See [what the cleanup deletes](../production/queues-and-files.md#schedule-halogenprune), and after how long.

## Erasing a user [#halogenforget-user]

The `halogen:forget-user` command erases a user from the tables that your panels keep, by their ID. Run it before you delete them:

:::rust
```sh
laravel halogen:forget-user 7
```
:::

:::go
```sh
laravel halogen:forget-user 7
```
:::

:::php
```sh
php artisan halogen:forget-user 7
```
:::

It prints how many rows it changed in each table. [Personal Data](../production/personal-data.md#removing-a-user) says what it deletes, what it empties and what is left for you.

| Option | Does |
|---|---|
| `--panel` | Name a panel that the user logs in to, by its ID. You need it if your panels have users of several models. |

## Running the panel in production

:::php
Two commands belong to a release:

```sh
php artisan halogen:cache
php artisan halogen:clear
```

`halogen:cache` checks what each panel declares. It caches the resources and pages that the panel discovers, and the files that its pages read. `halogen:clear` removes that cache. You rarely run them yourself, because Laravel's `optimize` and `optimize:clear` run them too. If a panel has a mistake, `halogen:cache` fails with its message.
:::

### halogen:ssr

This command writes the script that Node runs to [draw pages on the server](../production/performance.md#server-rendering). Run it after each frontend build:

:::rust
```sh
laravel halogen:ssr
```
:::

:::go
```sh
laravel halogen:ssr
```
:::

:::php
```sh
php artisan halogen:ssr
```
:::

It writes to `bootstrap/ssr` and keeps :rust[an `app.js`]:go[an `app.js`]:php[a script] of your own. At least one panel must turn on :rust[`ssr`]:go[`SSR`]:php[`ssr`], and all of those must share one renderer.

### Pausing the panel [#halogendown]

:::rust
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
:::

:::go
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
:::

:::php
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
:::

Opening the address lets that browser through for 12 hours. :rust[Your servers need a cache they share, so that all of them see the change.]:go[Your servers need a cache they share, so that all of them see the change.]:php[If you have several servers, set `APP_MAINTENANCE_DRIVER=cache` and `APP_MAINTENANCE_STORE` to a cache they share, so that all of them see the change.] See [releasing a version](../production/deployment.md#pausing-the-panel) for the other steps.

## Describing the API [#halogenopenapi]

The `halogen:openapi` command writes a [description of your HTTP API](../ai-and-api/http-api.md#export-the-api-description), which many tools can read:

:::rust
```sh
laravel halogen:openapi --panel admin --output openapi.json
```
:::

:::go
```sh
laravel halogen:openapi --panel admin --output openapi.json
```
:::

:::php
```sh
php artisan halogen:openapi --panel=admin --output=openapi.json
```
:::

| Option | Does |
|---|---|
| `--panel` | Choose the panel:rust[, if several have an API]:go[, if several have an API]:php[, which is `admin` by default]. |
| `--output` | Write to this file instead of the terminal. |

## Helping a coding agent [#halogenmcp]

The `halogen:mcp` command lets a [coding agent](../getting-started/ai-coding-agents.md#connecting-the-development-server) read your panels and these docs. Your agent starts it for you:

:::rust
```sh
LOG_CHANNEL=stderr cargo run --features halogen/dev-mcp -- halogen:mcp
```
:::

:::go
```sh
LOG_CHANNEL=stderr go run -tags halogen_dev_mcp . halogen:mcp
```
:::

:::php
```sh
LOG_CHANNEL=stderr php artisan halogen:mcp
```

It needs the `laravel/mcp` package in your development dependencies.
:::

It only works when `APP_ENV` is `local` or `testing`. The agent reads the command's output, so the log has to go to `stderr`.
