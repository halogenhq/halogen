# Shop, the app of Halogen's guide

Shop is the admin panel of an online store. Its team takes and ships orders, imports customer lists and keeps a product catalog. The tutorial builds the store, and every Rust sample of the guide is a region of one of its files. The app follows Laravel Rust's application layout and lives in `rust/examples/shop`, a member of the Cargo workspace in `rust/`, whose path dependencies supply `halogen` and `halogen-react` from the same commit.

Shop exists in each of Halogen's languages, with one domain and one seed. [Go Shop](../../../go/examples/shop/README.md) is written with Laravel Go and [PHP Shop](../../../php/examples/shop/README.md) with Laravel, and the guide's samples in each language are regions of its files. They all answer the same smoke cases, from `conformance/http/smoke` at the repository's root.

The [guide](../../../docs/getting-started/index.md) uses one source page for every language. Each rendering includes samples from the corresponding Shop. Coding agents can find the same pages through the site's `llms.txt` index. The Forge (`rust/examples/demo`) holds the framework's feature tests, the HTTP conformance cases, the browser suite's server, the benchmarks and the public demo.

## The store

| Model | Purpose |
|---|---|
| `User` | An admin who runs the shop, or a member of staff who ships orders and looks after customers. The account holds its locale, time zone and optional second factors. |
| `Customer` | A buyer with addresses, contact preferences, newsletter choices, a birthday and a discount. A deleted customer stays in the trash for the soft-delete examples. |
| `Category` | A shelf in the catalog's tree, with its position, accent colour, image and page blocks. |
| `Product` | An item with a price, cost, stock, status, photos, manual, sale dates, tags, colours, specifications and the structured data that search engines read. |
| `Order` | A buyer's order, found by its number, with its status, delivery preferences, shipment time and a lock version for the concurrent-editing examples. |
| `OrderItem` | A product, its quantity and its unit price within an order. |
| `Tag` | A label that products share. |
| `Store`, `Coupon`, `Supplier`, `Subscription` | The models of the tenancy and billing guides. The running panel has no tenant. |
| `AccessToken`, `OauthClient`, `OauthConsent`, `OauthAuthorizationCode`, `OauthToken`, `OauthIdentity` | Scoped personal tokens for AI clients, and the OAuth server's clients, consents, codes, tokens and identity-provider account links. |
| `Setting` | The stored values of the schema-page examples. |
| `DatabaseNotification`, `ActivityEntry`, `DiscussionMessage`, `CollaborationDraft` | The storage of the notification, history, discussion and collaborative-editing examples. |

## The panel

`src/admin/mod.rs` mounts the panel at `/admin`. **Sales** holds Orders and Customers, with order items under their order. **Catalog** holds Products, Categories and Tags, and categories and tags edit in modals.

The orders list has status tabs, groups by status or by day, filters by the placing date or a segment builder and counts its orders. An open order's status turns red two days after it was placed. A row and a selection are marked as shipped with **Mark as shipped**, the list exports as it shows, and an order has a View page and an items relation manager. The order form records who took the order, when the customer is home, how it ships and whether it's wrapped as a gift.

A customer's form writes their discount, newsletters, tags and the addresses they ship to. The customers list finds those who never ordered, and a customer's View page lists their orders. The products list shows each product's photos, price, stock, colours, status and place on the home page, edits the last three in the row, groups by category and filters low stock. A product's form keeps its photos, manual, sale and specifications beside its description, and its structured data in a collapsed section. Products have a View page. A category's form picks its accent colour and its parent.

Customer imports map name, email, phone and country, and find existing customers by email. An import runs its rows as a batch of queued jobs on a workflow, whose tables, with the queue's and the imported rows', make it resumable. [Import records](../../../docs/resources/importing.md) explains the configuration, and [Test exports and imports](../../../docs/testing/resources.md#exports-and-imports) sends the file requests. The policies let staff read the catalog and work with orders and customers; admins keep the catalog and may delete orders and customers.

The dashboard compares revenue, orders, customers and the average order with the 30 days before. Its charts show weekly revenue and the orders by status. The Stock alerts plugin places a low-stock count at the sidebar's end and offers admins a CSV download.

Users reset their passwords, change their email addresses once the new one is verified, and edit their profiles. They can turn on an authenticator app with recovery codes, email codes or passkeys as a second factor. The bell keeps each user's database notifications. The profile's AI access section creates expiring personal access tokens and revokes tokens and OAuth connections. The panel registers both stores, its OAuth server and its MCP server, which authenticates each credential. Over MCP, AI clients read the orders without their notes, ship them and delete one once the user confirms.

Beside the panel, Shop holds the code that one page's sample writes and another's uses: the warehouse's second panel (`src/warehouse`), the components, exports, global search providers and clusters under `src/admin`, the billing provider (`src/billing.rs`), the broadcast events (`src/events.rs`), a record store (`src/stores`), the Server-Timing middleware (`src/http/middleware`) and the reports' policy (`src/policies/report.rs`).

## Running the shop

`.env.example` names the app in `APP_NAME` and gives `DB_CONNECTION` and `DATABASE_URL` presets for each engine. Keep the preset that matches your build's driver, and pass its feature to `cargo run`, as in `cargo run --no-default-features --features sqlite -- serve`. PostgreSQL is the default. From the repository's root:

```shell
cd rust/examples/shop
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate:fresh --seed --force
cargo run -- serve --port 8080
```

Open `http://localhost:8080/admin`. Run a queue worker for customer imports as [Run queue workers, the scheduler and pruning](../../../docs/production/queues-and-files.md) describes.

## Logins

The seed gives each role a member of the team. Both use the password `password`:

| Email | Name | Role |
|---|---|---|
| `admin@example.com` | Olivia Martin | Admin |
| `staff@example.com` | Sam Rivera | Staff |

The seed is deterministic: it reads tables in `database/seeders`, with no fake data and no SQL file. It creates eight categories two levels deep, eighteen products, sixty customers and 320 orders, numbered from 10001. Its dates count back from the day it runs: customers join over the year before, and orders grow more frequent over six months. The last two days' orders are pending, the two days before them processing, the rest of the week's shipped and older orders delivered, with one in seventeen cancelled. Go Shop seeds the same rows for the models it has, so a smoke case finds the same records in either app.

## Samples

A page includes each sample from a region of a Shop file, between `//#region <id>` and `//#endregion <id>` lines, with Fumadocs' include directive. A page that both languages share includes each language's sample by the same ID, and each language's rendering keeps its own:

```md
::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/1]{meta='title="src/admin/widgets/shop_overview.rs"'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/shop_overview.go#widgets/stats/1]{meta='title="admin/widgets/shop_overview.go"'}
```

A region's ID is its page's slug and the sample's number on the page, or a name for a sample written after the numbering. Where a sample lives depends on what it is:

| Sample | Home |
|---|---|
| Shop's own code, such as a model, a migration or the panel | Its file, as `src/models/customer.rs` |
| A variant of the reader's app | A module of `docs/<crate>/src/<page>.rs`, the docs crate of its section |
| A test, or code that Laravel discovers (listeners, commands, jobs, events, notifications) | A module of `docs/<crate>/tests/samples/<page>.rs`, run against the seeded shop |
| Code the compiler rejects | A case of `tests/compile_fail/<section>/<page>/`, with the error in its `.stderr` |
| An API that a phase is still to build, or a historic upgrade guide's | `samples/`, which nothing compiles |

Shop is formatted at 90 columns (`rustfmt.toml`), so a region fits the page's width. A sample whose include has a `preview` gets a live preview: the `docs/previews` crate builds each previewed region's scene and compares it with its frozen scene, `conformance/previews/<region>.json`, which the docs site's preview frame draws and Go Shop compares too.

## Tests

Cargo commands run from `rust/`, the Cargo workspace's root, or from any directory below it:

```shell
cd rust
cargo test -p halogen-shop
cargo test --manifest-path examples/shop/docs/widgets/Cargo.toml
cargo test -p halogen-shop-docs-previews
```

Set `DATABASE_URL` to a PostgreSQL database of your own. `refresh_database` gives each test a copy of the database, seeded once (`src/testing.rs`), so the database's user needs the right to create databases. Choose MySQL or SQLite with `--no-default-features --features mysql` or `--features sqlite` and the matching URL.

| Target | What it checks |
|---|---|
| `panel_boots` | The panel's configuration, as its boot checks it |
| `smoke` | Each smoke case of `conformance/http/smoke` as a test of its own, through `halogen::testing::HttpCases`, acting as the first user with the case's role, and that every case file has its test |
| `samples` | Each case of `conformance/http/samples`, the guide's samples that need a database |
| `mark_as_shipped`, `customer_view`, `product_view`, `schema_snapshots`, `filter_options`, `related_records`, `related_values` | The tutorial's examples and the panel's features that the guide shows |
| `stock_alerts_plugin`, `plugin_crate` | The Stock alerts plugin and a plugin crate's tests |
| `compile_fail` | The rejected samples, with trybuild, whose errors come from the toolchain that `rust/rust-toolchain.toml` pins; `TRYBUILD=overwrite` blesses them |
| doctests | The repository's README and the `halogen` crate's README |
| Each docs crate's `samples` | The test samples of its section |
| `halogen-shop-docs-previews` | The preview scenes, one target for each previewed section |

`npm run test:docs`, at the repository's root, checks the pages themselves: their sidebars and front matter, each language's rendering, every include and region of each Shop, the quoted errors, the previews, and the links and anchors. The framework's feature tests belong to The Forge. Go Shop runs the smoke cases of its resources through `halogentest` on SQLite and PostgreSQL, and `go vet` and `go test` check the guide's Go samples.

## Layout

Paths are relative to `rust/examples/shop`:

- `src/models/` holds the models, value types, policies and factories.
- `src/admin/` holds the panel, resources, actions, relation managers, pages, widgets, components and the plugin.
- `database/migrations/` and `database/seeders/` define the tables and the deterministic data.
- `public/` links to the light and dark logos and the favicon in [`examples/shop/public`](../../../examples/shop/public), and `resources/js/halogen` to the props' schemas in [`examples/shop/schemas`](../../../examples/shop/schemas), which every Shop shares.
- `src/testing.rs` configures the tests.
- `docs/`, `tests/compile_fail/` and `samples/` hold the guide's Rust samples, and `docs/previews` compares the live previews with their scenes.
