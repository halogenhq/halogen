# Shop in Go

Shop is the online store that Halogen's docs build. This is the one on [Laravel Go](https://laravel.com/go): the finished panel, and the Go samples that the docs show. It is a module of its own that uses the Halogen of this repository.

The same store is in [Rust](../../../rust/examples/shop/README.md) and [PHP](../../../php/examples/shop/README.md). Start with [the docs](../../../docs/getting-started/index.md) to build it yourself. For a larger application that uses every feature, see [The Forge](../../../examples/forge/README.md).

## Running the shop

The seed empties the database that `DATABASE_URL` names. It can be SQLite, PostgreSQL, MySQL or MariaDB, set in the environment or in `.env`.

```sh
cd go/examples/shop
export DATABASE_URL=sqlite:storage/database.sqlite
laravel migrate:fresh --seed
laravel serve
```

- `laravel queue:work` sends the mail, and runs customer imports and exports above 50,000 orders. Mail goes to the application's log.
- `laravel schedule:work` deletes abandoned uploads, and the files of exports and imports after a week. `laravel halogen:prune` does it once.
- `laravel halogen:doctor` checks the models, indexes, policies and settings. With `--strict`, a finding fails the command.
- On PostgreSQL, the migrations install `unaccent`, for searches that ignore accents.

## Logging in

Open `/admin` on the address that `laravel serve` prints. Both accounts use the password `password`:

| Email | Name | Role |
|---|---|---|
| `admin@example.com` | Olivia Martin | Admin |
| `staff@example.com` | Sam Rivera | Staff |

Both roles read the catalog, manage customers and handle orders. Only an admin changes the catalog, or deletes a customer or an order.

The seed writes the same records in every language: eight categories in two levels, eighteen products, sixty customers and 320 orders, numbered from 10001. Its dates count back from the day you run it, over six months of orders.

## What to look at first

- **Orders.** Pick a status tab, build a segment or group by day, then ship an order with **Mark as shipped**. Save the list as a view. Olivia can share hers with Sam.
- **Customers.** Import a CSV file. A row whose email is known updates that customer, and a blank phone keeps the number on file.
- **Products.** Change a product's stock, status or place on the home page in its row. Only admins see its cost.
- **Categories.** Drag them into the store's order. The menu opens with a top-level category, so the list refuses an order that puts a subcategory first (`admin/category_menu.go`).
- **The dashboard.** Revenue, orders, customers and the average order, beside the 30 days before.
- **Store → Settings.** Both roles read the settings. Only Olivia can save them.
- **Stock alerts.** The plugin that the docs build tells admins, at the end of the sidebar, which products run low. A product runs low below its own reorder point, or below 10 units. `STOCK_ALERTS_THRESHOLD` sets another number, and the application doesn't start with `0`.
- **The profile.** Turn on a second factor, or create an access token for an AI client.

You can't delete a product or a customer that an order still uses.

## Layout

| Path | What it holds |
|---|---|
| `bootstrap` | The application, its database drivers and its schedule |
| `admin/panel.go` | The panel |
| `admin` | Its resources, actions, pages, dashboard and widgets |
| `admin/plugins` | Stock alerts. It keeps the reorder points in a table of its own, `stock_alert_reorder_points` |
| `models`, `policies` | The records, and what each role may do |
| `database` | The migrations, the factories and the seed |
| `public` | Links to the logos in [`examples/shop/public`](../../../examples/shop/public), which every Shop shares |
| `docs/<section>/<page>` | The docs' samples that aren't part of the shop |
| `tests` | The tests that aren't beside their code |

A page of the docs shows a region of a file here, between `//#region <id>` and `//#endregion <id>`. The samples in Rust and PHP have the same ID.

## Running the tests

```sh
export DATABASE_URL='sqlite::memory:'
go vet ./...
go test ./...
```

With a server's `DATABASE_URL`, each test gets a database of its own on that server. Queued work runs at once.

- `tests/smoke` answers the cases of `conformance/http/smoke`, which every Shop answers.
- `tests/samplecases` answers those of `conformance/http/samples`, for the samples that need a database.
- `tests/scenes` compares the live previews with their scenes in `conformance/previews`.
- `tests/samples` runs what the docs say of their samples, one file for each page.
- The tests in `admin` cover the lists, the settings and the second factors, and those in `admin/plugins` cover Stock alerts.
