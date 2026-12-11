# Shop, the app of Halogen's guide

Shop is the admin panel of an online store. Its team takes and ships orders, imports customer lists and keeps a product catalog. The tutorial builds the store, and the samples of the documentation's Rust edition compile against its models and resources. The app follows Laravel for Rust's application layout and lives in `rust/examples/shop`, a member of the Cargo workspace in `rust/`, whose path dependencies supply `halogen` and `halogen-react` from the same commit.

Shop exists in both of Halogen's languages, with one domain and one seed. [Go Shop](../../../go/examples/shop/README.md), in `go/examples/shop`, is the app of Halogen's Go edition, written with Laravel for Go, and the Go edition's documentation samples build against it. It holds the products resource of the Go spike, and grows to this app's panel with Go parity. Both answer the same smoke cases, from `conformance/http/smoke` at the repository's root.

The guide lives in the repository's top-level [`docs/`](../../../docs/rust/getting-started/index.md), as a Rust edition, a Go edition and a shared section. Coding agents read the same text through the site's `llms.txt` index and per-page Markdown. The Forge (`rust/examples/demo`) holds framework feature tests, the HTTP conformance cases, the browser suite's server, benchmarks and the public demo.

## The store

| Model | Purpose |
|---|---|
| `User` | An admin who runs the shop, or a member of staff who ships orders and looks after customers. The account holds its locale, time zone and optional second factors. |
| `Customer` | A buyer with addresses, contact preferences, newsletter choices, a birthday and a discount. A deleted customer stays in the trash for the soft-delete examples. |
| `Category` | A shelf in the catalog's tree, with its position, accent colour, image and page blocks. |
| `Product` | An item with a price, cost, stock, status, photos, manual, sale dates, tags, colours and specifications. |
| `Order` | A buyer's order, found by its number, with its status, delivery preferences, shipment time and a lock version for the concurrent-editing examples. |
| `OrderItem` | A product, its quantity and its unit price within an order. |
| `Tag` | A label that products share. |
| `Store`, `Coupon`, `Supplier`, `Subscription` | The models of the tenancy and billing guides. The running panel has no tenant. |
| `AccessToken`, `OauthClient`, `OauthConsent`, `OauthAuthorizationCode`, `OauthToken`, `OauthIdentity` | Scoped personal tokens for AI clients, and the OAuth server's clients, consents, codes, tokens and identity-provider account links. |
| `Setting` | The stored values of the schema-page examples. |
| `DatabaseNotification`, `ActivityEntry`, `DiscussionMessage`, `CollaborationDraft` | The storage of the notification, history, discussion and collaborative-editing examples. |

## The panel

`src/admin/mod.rs` mounts the panel at `/admin`. **Sales** holds Orders and Customers, with order items under their order. **Catalog** holds Products, Categories and Tags, and categories and tags edit in modals. Orders have status tabs, a row and a bulk **Mark as shipped** action, a View page and an items relation manager. Products have a View page.

Customer imports map name, email, phone and country, resolving existing customers by email. The workflow and imported-row migrations support resumable processing. [Import records](../../../docs/rust/resources/imports.md) explains configuration, and [Test exports and imports](../../../docs/rust/testing/exports-and-imports.md) exercises file requests. Policies allow staff to read the catalog and work with orders and customers; admins maintain the catalog and may delete orders and customers.

The dashboard compares revenue, orders, customers and the average order with the 30 days before. Its charts show weekly revenue and the orders by status. The Stock alerts plugin places a low-stock count at the sidebar's end and offers admins a CSV download.

Users reset their passwords, change their email addresses once the new one is verified, and edit their profiles. They can turn on an authenticator app with recovery codes, email codes or passkeys as a second factor. The bell keeps each user's database notifications. The profile's AI access section creates expiring personal access tokens and revokes tokens and OAuth connections. The panel registers both stores and its OAuth server, and its MCP resource server authenticates each credential and answers `501` to an authenticated call.

## Running the shop

`.env.example` names the app in `APP_NAME` and gives `DB_CONNECTION` and `DATABASE_URL` presets for each engine. Keep the preset that matches your build's driver, and pass its feature to `cargo run`, as in `cargo run --no-default-features --features sqlite -- serve`. PostgreSQL is the default. From the repository's root:

```shell
cd rust/examples/shop
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate:fresh --seed --force
cargo run -- serve --port 8080
```

Open `http://localhost:8080/admin`. Run a queue worker for customer imports as described in [Run queue workers, the scheduler and pruning](../../../docs/rust/deployment/workers.md).

## Logins

The seed gives each role a member of the team. Both use the password `password`:

| Email | Name | Role |
|---|---|---|
| `admin@example.com` | Olivia Martin | Admin |
| `staff@example.com` | Sam Rivera | Staff |

The seed is deterministic: it reads tables in `database/seeders`, with no fake data and no SQL file. It creates eight categories two levels deep, eighteen products, sixty customers and 320 orders. Its dates count back from the day it runs: customers join over the year before, and orders grow more frequent over six months. The last two days' orders are pending, the two days before them processing, the rest of the week's shipped and older orders delivered, with one in seventeen cancelled. Go Shop seeds the same rows for the models it has, so a smoke case finds the same records in either app.

## Tests and compiled samples

Cargo commands run from `rust/`, the Cargo workspace's root, or from any directory below it:

```shell
cd rust
cargo test -p halogen-shop
```

Set `DATABASE_URL` to a PostgreSQL database of your own. `refresh_database` gives each test a copy of the database, so the database's user needs the right to create databases. Choose MySQL or SQLite with `--no-default-features --features mysql` or `--features sqlite` and the matching URL.

The boot test checks the panel's configuration. The smoke cases are HTTP cases in the repository's `conformance/http/smoke`, one file per resource, in the format that every language's runner reads: each walks its resource's pages and writes as the role that the policies let do them, and checks the staff member's denials. `tests/smoke.rs` runs each case as one test through `halogen::testing::HttpCases`, on a database seeded once, acting as the first user with the case's role, and fails when a case file has no test. Go Shop runs the cases of its resources through `halogentest`, on SQLite and PostgreSQL. The shipping-action and schema-snapshot tests check the tutorial's examples. The framework's feature tests belong to The Forge.

`src/docs.rs` attaches the pages of the repository's `docs/rust/` to modules in `src/docs/`, one per section. The library is named `app`, so that doctests resolve Shop's models and resources. Application samples use `rust,standalone_crate` with hidden setup, and test samples `rust,no_run,test_harness`. A sample of an API still to be built uses `rust,ignore` and names its phases in the page's `roadmap` front matter. The Go edition's samples are regions of Go Shop's files instead, which its `go vet` and `go test` check.

```shell
cd rust
cargo test -p halogen-shop --doc
cargo test -p halogen-shop --doc forms::TextInput
cargo test -p halogen --test docs
```

The last command checks the navigation, front matter, links, prose and the samples' attachments, and that the outline, the pages and the sidebars agree, that every Rust page has its Go page or an entry in `docs/go/known-missing.json`, that a Go page's headings are its Rust page's, and that the shared pages hold no Rust or Go. The repository's README and the `halogen` crate's README compile in Shop too.

A sample whose fence asks for a live preview with a `preview` attribute gets a scene. `build.rs` reads the Rust edition's pages and writes a module for each such sample, and `tests/docs_previews.rs` compiles them and writes each scene to `previews/<section>/<page>/<n>.json`, which the docs site's preview frame draws. As with the schema corpus, the test rewrites a stale scene and fails, so a sample's change shows in its committed scene.

## Layout

Paths are relative to `rust/examples/shop`:

- `src/models/` holds the models, value types, policies and factories.
- `src/admin/` holds the panel, resources, actions, relation managers, profile, widgets and plugin.
- `database/migrations/` and `database/seeders/` define the tables and the deterministic data.
- `public/` holds the light and dark logos and a favicon.
- `src/testing.rs` configures the tests.
- `tests/smoke.rs` runs the smoke cases, whose files live in `conformance/http/smoke` at the repository's root.
- `src/docs.rs` and `src/docs/` compile the Rust edition's samples.
- `build.rs`, `tests/docs_previews.rs` and `previews/` make the docs' live previews.
