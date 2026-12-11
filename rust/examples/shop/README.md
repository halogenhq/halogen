# Shop, the app of Halogen's guide

Shop is an online store's admin panel. Its team takes and ships orders, imports customer lists and keeps a product catalog. The tutorial builds the store, and the Rust edition's documentation samples compile against its models and resources. The app follows Laravel for Rust's application layout and lives in `rust/examples/shop`, a member of the Cargo workspace in `rust/`, whose path dependencies supply `halogen` and `halogen-react` from the same commit.

Shop exists in both of Halogen's languages, with one domain and one seed. Go Shop, in [`go/examples/shop`](../../../go/examples/shop), is the Laravel for Go edition's app, which the Go edition's samples build against; it holds the products resource of the Go spike, and grows to this app's panel with Go parity. Both answer the same smoke cases, from `conformance/http/smoke` at the repository's root.

The guide lives in the repository's top-level [`docs/`](../../../docs/rust/getting-started/index.md), as a Rust edition, a Go edition and a shared section. Coding agents read the same text through the site's `llms.txt` index and per-page Markdown. The Forge (`rust/examples/demo`) holds framework feature tests, the HTTP conformance cases, the browser suite's server, benchmarks and the public demo.

## The store

| Model | Purpose |
|---|---|
| `User` | An admin who runs the shop or a member of staff who ships orders and looks after customers. Locale, time zone and optional second factors belong to the account. |
| `Customer` | A buyer with addresses, contact preferences, newsletter choices, a birthday and a discount. Deleted customers remain available to trash examples. |
| `Category` | A shelf in the catalog's tree, with ordering, accent, image and page blocks. |
| `Product` | An item with price, cost, stock, status, photos, manual, sale dates, tags, colors and specifications. |
| `Order` | A buyer's order, found by number, with status, delivery preferences, shipment time and a lock version for concurrent editing examples. |
| `OrderItem` | A product, quantity and unit price within an order. |
| `Tag` | A label shared by products. |
| `Store`, `Coupon`, `Supplier`, `Subscription` | Models used by tenancy and billing guides. The running panel has no tenant configured. |
| `AccessToken`, `OAuthClient`, `OAuthConsent`, `OAuthAuthorizationCode`, `OAuthToken`, `OAuthIdentity` | Scoped AI credentials, client consent and identity-provider account links. |
| `Setting` | Stored values used by schema-page examples. |
| `DatabaseNotification`, `ActivityEntry`, `DiscussionMessage`, `CollaborationDraft` | Storage contracts for notification, history, discussion and collaborative-editing examples. |

## The panel

`src/admin/mod.rs` mounts the panel at `/admin`. **Sales** holds Orders and Customers; order items appear under their order. **Catalog** holds Products, Categories and Tags. Categories and tags edit in modals. Orders have status tabs, row and bulk **Mark as shipped** actions, a View page and an items relation manager. Products have a View page.

Customer imports map name, email, phone and country, resolving existing customers by email. The workflow and imported-row migrations support resumable processing. [Import records](../../../docs/rust/resources/imports.md) explains configuration, and [Test exports and imports](../../../docs/rust/testing/exports-and-imports.md) exercises file requests. Policies allow staff to read the catalog and work with orders and customers; admins maintain the catalog and may delete orders and customers.

The dashboard compares revenue, orders, customers and average order with the preceding 30 days. Its charts show weekly revenue and orders by status. The Stock alerts plugin places a low-stock count at the sidebar's end and offers admins a CSV download.

Users can reset passwords, change verified email addresses and edit profiles. They can enable authenticator apps with recovery codes, email codes or passkeys as a second factor. The database notification bell keeps each user's notifications. The profile's AI access section creates expiring personal access tokens and revokes tokens or OAuth connections. The panel registers both stores and its OAuth server. The MCP resource server authenticates credentials and answers `501` to authenticated calls.

## Running the shop

`.env.example` names the app in `APP_NAME` and provides `DB_CONNECTION` and `DATABASE_URL` presets for each engine. Keep the preset matching your build's driver. Pass its feature to `cargo run`, as in `cargo run --no-default-features --features sqlite -- serve`. PostgreSQL is the default. From the repository's root:

```shell
cd rust/examples/shop
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate:fresh --seed --force
cargo run -- serve --port 8080
```

Open `http://localhost:8080/admin`. Run a queue worker for customer imports as described in [Run queue workers, the scheduler and pruning](../../../docs/rust/deployment/workers.md).

## Logins

The seed gives each role a team member. Both use password `password`:

| Email | Name | Role |
|---|---|---|
| `admin@example.com` | Olivia Martin | Admin |
| `staff@example.com` | Sam Rivera | Staff |

The deterministic seed uses tables in `database/seeders`, without fake data or SQL files. It creates eight categories two levels deep, eighteen products, sixty customers and 320 orders. Dates are fixed distances from execution: customers join over the preceding year and orders grow more frequent over six months. The last two days' orders are pending, the two days before them processing, the rest of the week's shipped and older orders delivered, with one in seventeen cancelled. Go Shop seeds the same rows for the models it has, so a smoke case finds the same records in either app.

## Tests and compiled samples

Cargo commands run from `rust/`, the Cargo workspace's root, or from any directory below it:

```shell
cd rust
cargo test -p halogen-shop
```

Set `DATABASE_URL` for your own PostgreSQL database. `refresh_database` gives each test a database copy; the database user needs permission to create databases. Choose MySQL or SQLite with `--no-default-features --features mysql` or `--features sqlite` and the corresponding URL.

The boot test checks panel configuration. The smoke cases are HTTP cases in the repository's `conformance/http/smoke`, one file per resource, in the format that every language's runner reads: each walks its resource's pages and writes as the role that the policies let do them, and checks the staff member's denials. `tests/smoke.rs` runs each case as one test, through `halogen::testing::HttpCases`, on a database seeded once, acting as the first user with the case's role, and fails when a case file has no test. Go Shop runs the cases for its resources through `halogentest`, on SQLite and PostgreSQL. Shipping-action and schema-snapshot tests verify tutorial examples. Framework feature tests belong to The Forge.

`src/docs.rs` attaches the pages of the repository's `docs/rust/` to modules in `src/docs/`, one per section. The library is named `app`, letting doctests resolve Shop's models and resources. Application samples use `rust,standalone_crate` with hidden setup; test samples use `rust,no_run,test_harness`. Unbuilt API samples use `rust,ignore`, with their owning phases in `roadmap` front matter. The Go edition's samples are files of Go Shop instead, which `go build` and `go vet` check.

```shell
cd rust
cargo test -p halogen-shop --doc
cargo test -p halogen-shop --doc forms::TextInput
cargo test -p halogen --test docs
```

The last command checks navigation, front matter, links, prose and sample attachments. The repository's README and the `halogen` crate's compile in Shop too.

A sample that asks for a live preview with a `preview` attribute in its fence gets a scene. `build.rs` reads the docs' pages and writes a module for each such sample, and `tests/docs_previews.rs` compiles them and writes each scene to `previews/<section>/<page>/<n>.json`, which the docs site's preview frame draws. As the schema corpus does, the test rewrites a stale scene and fails, so a sample's change shows in the committed scene.

## Layout

Paths are relative to `rust/examples/shop`:

- `src/models/` holds models, value types, policies and factories.
- `src/admin/` holds the panel, resources, actions, relation managers, profile, widgets and plugin.
- `database/migrations/` and `database/seeders/` define schema and deterministic data.
- `public/` holds light and dark logos and a favicon.
- `src/testing.rs` configures tests.
- `tests/smoke.rs` runs the smoke cases, whose files live in `conformance/http/smoke` at the repository's root.
- `src/docs.rs` and `src/docs/` compile documentation samples.
- `build.rs`, `tests/docs_previews.rs` and `previews/` make the docs' live previews.
