# PHP Shop

Shop is the store that Halogen's docs build. This directory is its PHP application, on [Laravel](https://laravel.com). Its team, catalog, customers and orders are those of [Rust Shop](../../../rust/examples/shop/README.md) and [Go Shop](../../../go/examples/shop/README.md), so you can try an example in any language with the same records.

[P78](../../../roadmap/phases/p78-php.md) builds the PHP implementation in waves. Shop has the panel at `/admin` with the lists and forms of six resources.

## Run the store

Run the commands in `php/examples/shop`. The seed empties the database.

```sh
composer install
cp .env.example .env
php artisan key:generate
touch database/database.sqlite
php artisan migrate:fresh --seed
php artisan serve --port=8072
```

Sign in at `http://localhost:8072/admin/login`. Both accounts use the password `password`.

| Team member | Email | Role |
|---|---|---|
| Olivia Martin | `admin@example.com` | Admin |
| Sam Rivera | `staff@example.com` | Staff |

Both roles can read the catalog, manage customers and handle orders. Only an admin changes the catalog, or deletes a customer or an order.

## The docs' samples

A page of `docs/` shows a region of a PHP file, between `// #region <id>` and `// #endregion <id>`. The ID is that of the Rust sample on the same page.

| Path | What it holds |
|---|---|
| `app`, `config` | Shop itself. A few pages show its own files |
| `docs/actions`, `docs/customization`, `docs/forms`, `docs/infolists`, `docs/panels`, `docs/resources`, `docs/tables`, `docs/widgets` | One file for each page. It returns the form, the table, the infolist, the actions, the notifications or the widgets of each sample |
| `docs/app` | The samples that are whole classes, such as a panel, a resource, an action or a policy |
| `docs/plugins` | The Stock alerts and Low stock plugins of the docs |
| `docs/themes/soft`, `docs/svelte` | A theme and a renderer, each as a package would hold it |
| `docs/models`, `docs/mail`, `docs/notifications`, `docs/routes`, `docs/database` | The models, the mail, the notifications, the scheduled tasks, the tables and the factories that only the samples use, with the reader's own migrations in `docs/database/samples` and the tutorial's in `docs/database/tutorial` |

## Run the tests

```sh
vendor/bin/pint --test
vendor/bin/phpstan analyse
vendor/bin/pest
```

The tests start each time from the seed, on SQLite in memory.

- `ConformanceTest` answers the cases of `conformance/http/smoke` and `conformance/http/samples`. `known-missing.json` lists those that PHP doesn't answer yet, each with its task of P78. A listed case that passes fails the run.
- `SamplesTest` compares each field, column and entry of the docs with its scene in `conformance/previews`, and `ActionSamplesTest` each action.
- `DocsTest` boots the samples that are classes. The other tests run what a page says of them, such as `RelationSamplesTest` for relation managers.
- `TutorialTest` boots the panel that each chapter of the tutorial leaves, and compares its pages with the previews.
- `tests/Samples` holds the tests that the docs show.
- `ShopTest` holds the store's own rules.
