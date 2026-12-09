# Shop, the app of Halogen's guide

Shop is an online store's admin panel. Its team takes and ships orders, looks after customers and keeps a catalog of products in categories. The tutorial builds the store, and the documentation's examples compile against its models. The app uses Laravel for Rust's application layout and path dependencies on `halogen` and `halogen-react` from the same commit.

The guide lives in top-level [`docs/`](../../docs/getting-started/index.md). Coding agents read the same text through the site's `llms.txt` index and per-page Markdown. The Forge (`examples/demo`) holds the framework's feature tests, browser scenarios, benchmarks and public demo.

## The store

| Model | Purpose |
|---|---|
| `User` | An admin who runs the shop or a member of staff who ships orders and looks after customers. Locale, time zone and optional second factors belong to the account. |
| `Customer` | A buyer, with addresses, contact preferences, newsletter choices, a birthday and a discount. Deleted customers remain available to the trash examples. |
| `Category` | A shelf in the catalog's tree, with its ordering, accent, image and page blocks. |
| `Product` | An item with price, cost, stock, status, photos, manual, sale dates, tags, colors and specifications. |
| `Order` | A buyer's order, found by number, with status, delivery preferences, shipment time and a lock version for concurrent editing examples. |
| `OrderItem` | A product, quantity and unit price within an order. |
| `Tag` | A label shared by products. |
| `Store`, `Coupon`, `Supplier`, `Subscription` | The models that the tenancy and billing guides use. The running panel has no tenant configured. |
| `AccessToken`, `OAuthClient`, `OAuthConsent`, `OAuthAuthorizationCode`, `OAuthToken`, `OAuthIdentity` | Scoped AI credentials, client consent and identity-provider account links. |
| `Setting` | Stored values used by schema-page examples. |
| `DatabaseNotification`, `ActivityEntry`, `DiscussionMessage`, `CollaborationDraft` | Storage contracts used by notification, history, discussion and collaborative-editing examples. |

## The panel

`src/admin/mod.rs` mounts the panel at `/admin`. **Sales** holds Orders and Customers. Order items appear under their order rather than in the sidebar. **Catalog** holds Products, Categories and Tags. Categories and tags edit in modals. Orders have status tabs, row and bulk **Mark as shipped** actions, a View page and an items relation manager. Products have a View page. Policies allow staff to read the catalog and work with orders and customers; admins keep the catalog and may delete orders and customers.

The dashboard compares revenue, orders, customers and average order with the preceding 30 days. Its charts show weekly revenue and orders by status. The Stock alerts plugin places the low-stock count at the end of the sidebar and offers admins a CSV download.

Users can reset passwords, change verified email addresses and edit profiles. They can enable authenticator apps with recovery codes, email codes or passkeys as a second factor. The database notification bell keeps each user's notifications. The profile's AI access section creates expiring personal access tokens and revokes tokens or OAuth connections. The panel registers both stores and its OAuth server. The MCP resource server authenticates credentials and answers `501` to an authenticated call.

## Running the shop

`.env.example` names the app in `APP_NAME` and holds a preset `DB_CONNECTION` and `DATABASE_URL` for each database engine. Keep the preset of the driver that you build with, and pass that driver's feature to `cargo run`, as in `cargo run --no-default-features --features sqlite -- serve`. PostgreSQL, the default, needs no flag:

```shell
cd examples/shop
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate:fresh --seed --force
cargo run -- serve --port 8080
```

Then open `http://localhost:8080/admin`.

## Logins

The seed gives each role one member of the team, who both log in with the password `password`:

| Email | Name | Role |
|---|---|---|
| `admin@example.com` | Olivia Martin | Admin |
| `staff@example.com` | Sam Rivera | Staff |

The seed is deterministic, with no fake data and no SQL file. Each run writes the same rows from the tables in `database/seeders`, and dates them at fixed distances from the moment it runs: eight categories two levels deep, eighteen products, sixty customers who joined over the last year and a few more each month, and 320 orders over the last six months, more of them each week. The last two days' orders are pending, the two days before them processing, the rest of the week's shipped and the older ones delivered, with one in seventeen cancelled. It runs in well under a second.

## Tests and compiled samples

```shell
cargo test -p halogen-shop
```

Set `DATABASE_URL` for your own PostgreSQL database. `refresh_database` gives each test a database copy; the database user needs permission to create databases. Select MySQL or SQLite with `--no-default-features --features mysql` or `--features sqlite` and the corresponding URL.

The boot test checks panel configuration. Smoke tests walk each registered resource and its policy denials. The tutorial's shipping-action and schema-snapshot tests verify the examples it teaches. Framework feature tests belong to The Forge.

`src/docs.rs` attaches every documentation page to a module in `src/docs/`. The library is named `app`, so doctests resolve Shop's models and resources. Application samples use `rust,standalone_crate` with hidden setup; test samples use `rust,no_run,test_harness`. An unbuilt API's sample uses `rust,ignore` and its page names the owning phase in `roadmap` front matter.

```shell
cargo test -p halogen-shop --doc
cargo test -p halogen-shop --doc forms::TextInput
cargo test -p halogen --test docs
```

The last command checks the documentation's navigation, front matter, links, prose and sample attachments. The READMEs compile in Shop too.

## Layout

- `src/models/` holds models, value types, policies and factories.
- `src/admin/` holds the panel, resources, actions, relation managers, profile, widgets and plugin.
- `database/migrations/` and `database/seeders/` define the schema and deterministic data.
- `public/` holds light and dark logos and a favicon.
- `src/testing.rs` configures the tests.
- `src/docs.rs` and `src/docs/` compile the documentation's samples.
