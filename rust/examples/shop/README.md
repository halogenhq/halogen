# Shop in Rust

Shop is the online store that Halogen's docs build. This is the one on [Laravel Rust](https://laravel.com/rust): the finished panel, and the Rust samples that the docs show.

The same store is in [Go](../../../go/examples/shop/README.md) and [PHP](../../../php/examples/shop/README.md). Start with [the docs](../../../docs/getting-started/index.md) to build it yourself. For a larger application that uses every feature, see [The Forge](../../../examples/forge/README.md).

## Running the shop

You need a PostgreSQL database that the seed may empty. `.env` names it.

```shell
cd rust/examples/shop
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate:fresh --seed --force
cargo run -- serve --port 8080
```

For another database, pick its preset in `.env` and pass its feature to Cargo, as in `cargo run --no-default-features --features sqlite -- serve --port 8080`. `mysql` serves MariaDB too.

Jobs run within the request, since `.env` sets `QUEUE_CONNECTION=sync`. With another connection, [run a queue worker](../../../docs/production/queues-and-files.md). Mail goes to the application's log.

## Logging in

Open `http://localhost:8080/admin`. Both accounts use the password `password`:

| Email | Name | Role |
|---|---|---|
| `admin@example.com` | Olivia Martin | Admin |
| `staff@example.com` | Sam Rivera | Staff |

Both roles read the catalog, manage customers and handle orders. Only an admin changes the catalog, or deletes a customer or an order.

The seed writes the same records in every language: eight categories in two levels, eighteen products, sixty customers and 320 orders, numbered from 10001. Its dates count back from the day you run it, over six months of orders.

## What to look at first

- **Orders.** Pick a status tab, group by day, then ship an order with **Mark as shipped**. An order's items are a related table.
- **Customers.** Import a CSV file. A row whose email is known updates that customer.
- **Products.** Change a product's stock, status or place on the home page in its row, then open its form.
- **The dashboard.** Revenue, orders, customers and the average order, beside the 30 days before.
- **The profile.** Turn on a second factor, or create an access token for an AI client, which can read orders and ship them over MCP.

## Layout

| Path | What it holds |
|---|---|
| `src/admin/mod.rs` | The panel |
| `src/admin` | Its resources, actions, relation managers, pages, widgets, components and Stock alerts, the plugin that the docs build |
| `src/models`, `src/policies` | The records, and what each role may do |
| `src/billing.rs`, `src/events.rs`, `src/stores`, `src/warehouse`, `src/http` | Code that the docs' samples share: a billing provider, broadcast events, a record store, a second panel and a middleware |
| `src/testing.rs` | The tests' set-up |
| `database` | The migrations and the seed |
| `public`, `resources/js/halogen` | Links to the logos and the props' schemas in [`examples/shop`](../../../examples/shop), which every Shop shares |
| `docs`, `tests/compile_fail`, `samples` | The [docs' samples](#samples) |

A few models serve only the docs' samples, such as `Store`, `Coupon`, `Supplier` and `Subscription` for tenants and billing. The panel that you run has no tenants.

## Samples

A page of the docs shows a region of a file here, between `//#region <id>` and `//#endregion <id>`. The samples in Go and PHP have the same ID, and the page includes one for each language:

```md
::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/1]{meta='title="src/admin/widgets/shop_overview.rs"'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/shop_overview.go#widgets/stats/1]{meta='title="admin/widgets/shop_overview.go"'}
```

| Sample | Where it lives |
|---|---|
| Shop's own code, such as a model or the panel | Its file, such as `src/models/customer.rs` |
| Another version of the reader's app | A module of `docs/<crate>/src/<page>.rs` |
| A test, or code that Laravel discovers, such as a listener, a command, a job, an event or a notification | A module of `docs/<crate>/tests/samples/<page>.rs`, which runs on the seeded shop |
| Code that the compiler rejects | A case of `tests/compile_fail/<section>/<page>`, with the error in its `.stderr` |
| Code of an earlier release, for an upgrade guide | `samples`, which nothing compiles |

A sample whose include has a `preview` gets a live preview. `docs/previews` builds its scene and compares it with the frozen one, `conformance/previews/<region>.json`.

Shop is formatted at 90 columns (`rustfmt.toml`), so a sample fits the page.

## Running the tests

Name a PostgreSQL database of your own in `DATABASE_URL`. Its user must be able to create databases, since each test gets a seeded copy.

```shell
cd rust
cargo test -p halogen-shop
cargo test --manifest-path examples/shop/docs/widgets/Cargo.toml
cargo test -p halogen-shop-docs-previews
```

For another database, add `--no-default-features --features mysql` or `--features sqlite` and use its URL.

| Target | What it checks |
|---|---|
| `panel_boots` | The panel's configuration |
| `smoke` | The cases of `conformance/http/smoke`, which every Shop answers, one test for each |
| `samples` | The cases of `conformance/http/samples`, for the samples that need a database |
| `mark_as_shipped`, `customer_view`, `product_view`, `schema_snapshots`, `filter_options`, `related_records`, `related_values` | The tutorial's examples and the features that the docs show |
| `stock_alerts_plugin`, `plugin_crate` | Stock alerts, and the tests of a plugin crate |
| `compile_fail` | The rejected samples. The errors are those of the toolchain that `rust/rust-toolchain.toml` pins. `TRYBUILD=overwrite` writes them again |
| Doctests | The Rust samples of the repository's README and of the `halogen` crate's |
| `samples` of a docs crate | The test samples of its section |
| `halogen-shop-docs-previews` | The scenes of the live previews |

`npm run test:docs`, at the repository's root, checks the pages themselves: their front matter, includes, quoted errors, previews, links and anchors.
