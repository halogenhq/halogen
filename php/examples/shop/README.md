# Shop in PHP

Shop is the online store that Halogen's docs build. This is the one on [Laravel](https://laravel.com): the finished panel, and the PHP samples that the docs show.

The same store is in [Rust](../../../rust/examples/shop/README.md) and [Go](../../../go/examples/shop/README.md). Start with [the docs](../../../docs/getting-started/index.md) to build it yourself. For a larger application that uses every feature, see [The Forge](../../../examples/forge/README.md).

## Running the shop

The seed empties the database, which is SQLite unless `.env` names another.

```sh
cd php/examples/shop
composer install
cp .env.example .env
php artisan key:generate
touch database/database.sqlite
php artisan migrate:fresh --seed
php artisan serve --port=8072
```

`php artisan queue:work` runs the queued work. Mail goes to the application's log.

## Logging in

Open `http://localhost:8072/admin`. Both accounts use the password `password`:

| Email | Name | Role |
|---|---|---|
| `admin@example.com` | Olivia Martin | Admin |
| `staff@example.com` | Sam Rivera | Staff |

Both roles read the catalog, manage customers and handle orders. Only an admin changes the catalog, or deletes a customer or an order.

The seed writes the same records in every language: eight categories in two levels, eighteen products, sixty customers and 320 orders, numbered from 10001. Its dates count back from the day you run it, over six months of orders.

## What to look at first

- **Orders.** Pick a status tab, then ship an order with **Mark as shipped**.
- **Products.** Change a product's stock in its row, then open its form.
- **The dashboard.** Revenue, orders, customers and the average order, beside the 30 days before.
- **Stock alerts.** The plugin that the docs build tells admins, at the end of the sidebar, which products run low.

## Layout

| Path | What it holds |
|---|---|
| `app/Providers/AdminPanelProvider.php` | The panel |
| `app/Admin` | Its resources, actions, relation managers, widgets, dashboard and Stock alerts |
| `app`, `config`, `database` | The rest of the store |
| `docs` | The docs' samples that aren't part of the shop |
| `tests` | The tests |

## Samples

A page of the docs shows a region of a file here, between `// #region <id>` and `// #endregion <id>`. The samples in Rust and Go have the same ID.

| Path | What it holds |
|---|---|
| `docs/actions`, `docs/customization`, `docs/forms`, `docs/infolists`, `docs/panels`, `docs/resources`, `docs/tables`, `docs/widgets` | One file for each page. It returns the form, the table, the infolist, the actions, the notifications or the widgets of each sample |
| `docs/app` | The samples that are whole classes, such as a panel, a resource, an action or a policy |
| `docs/themes/soft`, `docs/solid` | A theme and a renderer, laid out as packages |
| `docs/announcements`, `docs/maintenance-banner`, `docs/tag-manager` | Plugins, laid out as packages |
| `docs/admin`, `docs/jobs`, `docs/mail`, `docs/models`, `docs/notifications`, `docs/routes`, `docs/services`, `docs/database` | What only the samples use, in the namespaces of the reader's application: actions, jobs, mail, models, notifications, scheduled tasks, services, tables and factories. `docs/database/samples` holds the reader's own migrations and `docs/database/tutorial` the tutorial's |

## Running the tests

```sh
vendor/bin/pint --test
vendor/bin/phpstan analyse
php artisan test --parallel
```

Each test starts from the seed, on SQLite in memory. `--parallel` starts a process for each core, with a database of its own, which `pest --parallel` doesn't give Shop. `vendor/bin/pest` runs one file.

- `ConformanceTest` answers the cases of `conformance/http/smoke`, which every Shop answers, and `conformance/http/samples`. A case listed in `known-missing.json` that passes fails the run.
- `SamplesTest`, `ActionSamplesTest` and `WidgetSamplesTest` compare the samples with their scenes in `conformance/previews`.
- `DocsTest` boots the samples that are classes. The other tests check what a page says of them, such as `RelationSamplesTest` for relation managers.
- `TutorialTest` boots the panel that each chapter of the tutorial leaves, and compares its pages with the previews.
- `tests/Samples` holds the tests that the docs show.
- `ShopTest` holds the store's own rules.
