# Shop, the store in the guide

Shop is the app behind the tutorial, the samples, the live previews and the screenshots. The tutorial builds one workflow of it, and `getting-started/example-apps` compares the result with the finished store. Framework feature tests and the magazine belong to The Forge.

Paths start at `rust/examples/shop/` unless they say otherwise. The package is `halogen-shop` and its library is `app`. Go Shop is the module in `go/examples/shop/`. Both stores have one domain, one seed and the same smoke cases.

## Panel and access

`src/admin/mod.rs` declares the panel, `Panel<User>` with `halogen_react::React`, and `src/app.rs` registers it at `/admin`. It has light and dark logos, Halogen's own colours and pickers without seconds.

| Where | Resource | What a sample can show |
|---|---|---|
| Sales | `OrderResource` | Search by number or customer. Status tabs, groups by status or by day placed, a date filter and the segment builder. A red status on an open order placed more than two days ago. Shipping one order or a selection, an export of the list, the View infolist and the items' relation manager. A form with the delivery time, the shipping method and the gift wrap. AI access without the notes, with shipping and delete. |
| Under an order | `OrderItemResource` | `ItemsRelationManager`, which edits an order's lines. It has no sidebar entry. |
| Sales | `CustomerResource` | Contact details, a discount, newsletters, tags and addresses. A filter for those who never ordered, a View page with the customer's orders, and an import that matches a customer by email. |
| Catalog | `ProductResource` | A sectioned form with price, sale, stock, the Stock alerts plugin's reorder point, photos, a manual, specifications and structured data. A list that edits the stock, the status and the featured flag in the row, shows photos and colours, groups by category and filters by status, category or low stock. A View page whose cost and reorder point only admins see. |
| Catalog | `CategoryResource` | A simple resource: a colour and a parent from a tree, edited in the list's modal |
| Catalog | `TagResource` | A simple resource: a name and a slug |

The whole team enters the panel (`AdminPolicy::view_panel`), reads the catalog, works with customers and orders and edits an order's items. Only an admin changes the catalog, sees a product's cost, or deletes an order or a customer. `User::factory()` creates an admin, and `.staff()` one of the staff.

- **Accounts:** password resets, email changes verified at the new address, and second factors from an authenticator app with recovery codes, email codes or passkeys. `ProfilePage` edits the name and the email, and holds `AiAccess`.
- **AI clients:** `AccessToken`, the `OauthClient` store and the MCP server at `/admin/mcp`. A resource that declares no `ai` hook has the default read access.
- **The bell:** `DatabaseNotification`.
- **`StockAlerts`:** shows admins a low-stock count at the sidebar's end, with a CSV at `/admin/stock-alerts/low-stock` that answers staff 403. A product runs low below its own reorder point, or below `STOCK_ALERTS_THRESHOLD`, 10 by default, when it has none. The plugin keeps the points in its `stock_alert_reorder_points` table, which the product form's field writes through the related value `ReorderPoints`.

The panel has no HTTP API and no tenant. The tenancy pages declare panels of their own.

## Models and columns

`src/models/mod.rs` exports every model. Each has the snake_case file of its name, except `OrderItem`, which shares `order.rs`, and holds its policy and factory. Read the file before you write a sample over it.

A trailing `?` means `Option<T>`, and names that share a type stand before it. Every model in the first two tables also has `id: i64`, `created_at: Timestamp` and `updated_at: Timestamp`.

### Sales and catalog

| Model | Columns | Relations |
|---|---|---|
| `Order`, by `number` | `customer_id: i64`, `number: String`, `status: OrderStatus`, `total: Decimal`, `shipping_country: String`, `notes: String?`, `placed_at: Timestamp`, `shipped_at: Timestamp?`, `lock_version: i64`, `shipping_method: ShippingMethod`, `gift_wrap: bool`, `deliver_after: civil::Time?`, `user_id: i64?` | Belongs to `customer` and an optional `user`, has many `items` |
| `OrderItem` | `order_id, product_id: i64`, `quantity: i32`, `unit_price: Decimal` | Belongs to `order` and `product` |
| `Customer` | `name, email, country: String`, `phone, region: String?`, `deleted_at: Timestamp?`, `birthday: civil::Date?`, `discount: i32`, `newsletters: Json<Vec<Newsletter>>?`, `tags: Json<Vec<String>>?`, `addresses: Json<Vec<Address>>?`, `contact_channels: Json<Vec<ContactChannel>>?` | Has many `orders` |
| `Product`, by `slug` | `category_id: i64`, `name, slug, sku: String`, `description: String?`, `price: Decimal`, `stock: i32`, `status: ProductStatus`, `featured: bool`, `images, colors: Json<Vec<String>>?`, `sale_price, cost: Decimal?`, `sale_starts_at, sale_ends_at, deleted_at: Timestamp?`, `manual, manual_name, keywords, structured_data: String?`, `stock_levels: Json<[i32; 2]>?`, `specifications: Json<BTreeMap<String, String>>?` | Belongs to `category`, has many `order_items`, shares `tags` through `product_tag` |
| `Category` | `parent_id: i64?`, `name, slug: String`, `color, image: String?`, `page: Json<Vec<PageBlock>>?`, `position: i32` | Belongs to an optional `parent`, has many `products` |
| `Tag` | `name, slug: String` | Shares `products` through `product_tag` |

`Order` and `Product` name their route key in the first column. A customer's tags are JSON strings, and a product's are records. A product's reorder point is no column: the Stock alerts plugin keeps it in `stock_alert_reorder_points`, and Go's `Product` carries it in `ReorderBelow`, tagged `db:"-"`.

### Team, settings and tenancy

| Model | Columns | Relations |
|---|---|---|
| `User` | `name, email: String`, `email_verified_at: Timestamp?`, `password: PasswordHash`, `remember_token: RememberToken?`, `role: Role`, `locale, timezone: String?`, `app_authentication_secret: Encrypted<String>?`, `app_authentication_last_step: i64?`, `app_authentication_recovery_codes: Encrypted<Vec<String>>?`, `has_email_authentication: bool`, `passkeys: Json<Vec<Passkey>>?` | None |
| `Setting` | `store_name, support_email: String`, `free_shipping_threshold: Decimal?`, `support_hours: Json<Vec<(String, String)>>` | None. The schema pages' values. |
| `Store`, by `slug` | `name, slug: String`, `logo: String?` | Shares `users` through `store_user` |
| `Coupon` | `store_id: i64`, `code: String`, `percent_off: i32` | Belongs to `store` |
| `Subscription` | `store_id: i64`, `ends_at: Timestamp` | Belongs to `store` |
| `Supplier` | `name, email: String` | Shares `stores` through `store_supplier` |

### Notifications, collaboration and client access

Each has `id: Ulid` and `created_at: Timestamp`.

| Model | Other columns |
|---|---|
| `DatabaseNotification` | `user_id: i64`, `data: Json<Notification>`, `read_at: Timestamp?` |
| `ActivityEntry` | `user_id: i64?`, `panel, event: String`, `resource, record_key, batch, tenant: String?`, `origin: Json<Origin>?`, `changes: Json<Vec<FieldChange>>` |
| `DiscussionMessage` | `user_id: i64?`, `panel, context_type, context_key, body: String`, `parent_id: Ulid?`, `mentions: Json<Vec<Value>>`, `edited_at, deleted_at: Timestamp?` |
| `CollaborationDraft` | `panel, resource, record_key, field: String`, `state: Vec<u8>`, `version: i64`, `updated_at: Timestamp` |
| `AccessToken` | `user_id: i64`, `name, token_hash: String`, `scopes: Json<Grant>`, `expires_at: Timestamp`, `last_used_at, revoked_at: Timestamp?` |
| `OauthClient` | `client_id, name: String`, `client_uri, logo_uri: String?`, `redirect_uris: Json<Vec<String>>`, `is_registered: bool`, `updated_at: Timestamp` |
| `OauthConsent` | `user_id: i64`, `oauth_client_id: Ulid`, `scopes: Json<Grant>`, `issuer: String?`, `updated_at: Timestamp` |
| `OauthAuthorizationCode` | `user_id: i64`, `oauth_client_id: Ulid`, `code_hash, redirect_uri, code_challenge, resource: String`, `scopes: Json<Grant>`, `expires_at: Timestamp` |
| `OauthToken` | `user_id: i64`, `oauth_client_id: Ulid`, `token_hash, resource: String`, `refresh_token_hash: String?`, `scopes: Json<Grant>`, `expires_at: Timestamp`, `refresh_expires_at, revoked_at: Timestamp?` |
| `OauthIdentity` | `user_id: i64`, `issuer, subject: String`, `tenant: String?` |

## Enums and value types

| Type | Values |
|---|---|
| `Role` | `Admin`, `Staff` |
| `Department`, in `src/admin/mod.rs` | `Sales`, `Catalog`: the sidebar's groups |
| `ProductStatus` | `Draft`, `Active`, `Archived` |
| `OrderStatus` | `Pending`, `Processing`, `Shipped`, `Delivered`, `Cancelled`. `is_open()` holds for the first two. |
| `ShippingMethod` | `Standard`, `Express`, `Pickup` |
| `Newsletter` | `NewArrivals`, `Offers`, `BackInStock` |
| `ContactChannel` | `Email`, `Sms`, `Phone` |
| `Address` | `label`, `street`, `city`, optional `postal_code`, `country`, `primary` |
| `PageBlock` | `Banner(BannerBlock)`: `heading`, optional `subheading` and `image`. `Text(TextBlock)`: `content`. `Product(ProductBlock)`: `product_id`, optional `note`. |

## Actions and dashboard

| Type | What it does |
|---|---|
| `MarkAsShipped` | A row action that `OrderPolicy::ship` allows on an open order. It patches the status optimistically, writes `Shipped` and `shipped_at`, and toasts the order's number. |
| `MarkSelectedAsShipped` | Its bulk form, which skips the orders that aren't open and clears the selection |
| `UseCustomerCountry` | A form action that fills the order's shipping country from its customer. Saving the form writes it. |
| `ShopOverview` | Revenue, orders, new customers and the average order over the last 30 days, each with its trend and against the 30 days before. Cancelled orders don't count. |
| `RevenuePerWeek` | A chart of the last 16 weeks' revenue, without cancelled orders |
| `OrdersByStatus` | A chart of the orders placed in the last 30 days, by status |

The actions are in `src/admin/actions/`, the widgets in `src/admin/widgets/`, and `ShopDashboard`, in `src/admin/dashboard.rs`, places them at the panel's root.

## Modules that pages share

When one page's sample defines a type and another page's uses it, the definition is Shop's and both name it by its path in the app. It compiles without the panel registering it.

| Source | What it gives |
|---|---|
| `src/admin/components/` | `StockStepper`, `StockLevel`, `StockLevelEntry`, `LEVELS`, `LoginHelp`, `OrdersToShip`, `PriceNote`, `ProductSales` and their props |
| `src/admin/exports/` | `JsonLines`, an export format with one JSON object per line |
| `src/admin/search/` | `Handbook`, a global search provider over the team's handbook |
| `src/admin/clusters/` | `CatalogCluster` |
| `src/admin/pages/` | `RegisterStorePage` and `EditStoreProfilePage`, for tenant panels |
| `src/http/middleware/` | `add_server_timing`, which reports a request's duration in milliseconds |
| `src/billing.rs` | `Subscriptions`, the stores' billing portal and subscription check |
| `src/events.rs` | `OrderPlaced`, broadcast on the private channel `storefront.orders` |
| `src/stores/` | `ProductPhoto` and `ProductPhotos`, a record store over the public disk's `products/` folder |
| `src/warehouse/` | `Warehouse`, its policy and a second panel at `/warehouse` |
| `src/policies/report.rs` | `ReportPolicy::view_revenue`, which admins hold |

## Seed and tests

The seed is fixed rows in `database/seeders/`, `team`, `catalog` and `sales` in that order, with times at fixed distances from the moment it runs. Both accounts sign in at `/admin/login` with `password`.

| Role | Name | Email |
|---|---|---|
| Admin | Olivia Martin | `admin@example.com` |
| Staff | Sam Rivera | `staff@example.com` |

| Records | What to know |
|---|---|
| 8 categories | Two levels deep |
| 18 products | The studio headphones, `AUD-1003`, are the one active product under ten units, so the low-stock filter and the Stock alerts show them |
| 60 customers | They joined over the 400 days before the seed |
| 320 orders | Numbers 10001 to 10320 over 180 days, denser towards today, with one to three lines each. The last two days' are pending, the two before processing, the rest of the week's shipped and older ones delivered, with one in seventeen cancelled. |

`OrderFactory` takes unique numbers from 20000 to 99999, so a test's order never takes a seeded one.

`src/testing.rs` builds the app that a `#[laravel::test]` runs on, with a database of its own on this seed. `create_with(panel)` serves another panel instead, for a declaration that Shop's panel doesn't register. Use a factory for extra records, and search for them or compare counts, since every list already has rows.

| Target in `tests/` | What it covers |
|---|---|
| `panel_boots` | The panel's boot checks |
| `smoke` | Every case in `conformance/http/smoke`, each a test of its own, as the first seeded user with the case's role |
| `samples` | Every case in `conformance/http/samples`, the docs' samples that need a database, such as the reorder point's, which Go Shop's `tests/samplecases` answers too |
| `mark_as_shipped`, `customer_view`, `product_view`, `schema_snapshots`, `stock_alerts_plugin` | Shipping, the View pages, the order schema that each role receives, and the plugin. Pages include them by region. |
| `plugin_crate` | A plugin crate's test on `halogen::testing::plugin_app` |
| `compile_fail` | The samples that the compiler rejects |

The docs' samples have crates of their own under `docs/`: [the sample homes](SKILL.md#rust-sample-homes) list them, and `docs/previews` compares the previewed ones with `conformance/previews`. `npm run test:docs`, at the repository's root, checks [the pages](SKILL.md#check-the-pages) against both Shops.

## Go Shop

Real code stays in place, variants are in `docs/<section>/<page>/<dir>/`, and [the Go page rules](SKILL.md#write-a-go-page) say where a test goes. `tests/smoke` runs the same smoke cases as Rust Shop, and `tests/scenes` holds the Go samples to the same frozen scenes. A change to a shared table, its seed or its order goes in both stores in one change.

Where the two differ, `go/examples/shop/README.md` has the whole list:

- Go Shop registers a Store cluster with a settings page, saved views on its lists, and category ordering by drag.
- It leaves out the verified email change on the profile.
- Its `Customer` has no region, its tags list counts no products, and its product form creates no tag.

## Extend Shop for a page

Write a variant over the existing data when only the declaration differs. Add data when a task of the store calls for it, and register a resource, widget or page in the panel when the tutorial, a test or an illustration needs it. The change lands with its page.

### Add a model

1. Declare the `#[model]` in `src/models/<model>.rs` with its relations, enums, policy and factory, and export it from `src/models/mod.rs`.
2. Create its table in `database/migrations/`. The coupons migration shows a tenant key with a constraint unique to the store.
3. If the panel uses it, declare `src/admin/resources/<plural>.rs`, export it from `resources/mod.rs`, register it in `src/admin/mod.rs` and write its case in `conformance/http/smoke/`, which both stores answer.
4. If the store needs records, add fixed rows to `database/seeders/`.
5. If a preview shows it, write its record into the frozen scene.

### Add a column

Alter the table with `tx.schema().alter(...)` in a migration. Make the column nullable or give it a default, so that existing rows, factories and seeders stay valid. The field goes after the stored columns and before the relations. Index a lookup that the panel makes, as `2026_12_10_019000_index_the_order_lookups.rs` does.

### Number a migration

A migration is `<date>_<six digits>_<operation>.rs`. Lanes that work side by side take a range each, so that their names never meet: lane L*n* numbers from `n × 1000` to `n × 1000 + 999`. Depend only on the base tables and your own lane's migrations.

### Verification

Use a database of your own. From `rust/examples/shop/`, `cargo run -- migrate:fresh --seed` recreates the tables and loads the store on PostgreSQL. For another engine, pass its feature with `--no-default-features` and set the matching `DATABASE_URL`.

From `rust/`, for `-p halogen-shop` and each docs crate whose samples changed, such as `-p halogen-shop-docs-forms-fields`:

```sh
cargo fmt --all -- --check
cargo clippy -p halogen-shop -p halogen-shop-docs-forms-fields --all-targets -- -D warnings
cargo test -p halogen-shop -p halogen-shop-docs-forms-fields
cargo test -p halogen-shop-docs-previews
```

The last is for a preview. From `go/examples/shop/`, run `go vet ./...` and `go test ./...` for a Go change. Where `AGENTS.md` leaves builds and suites to CI, run the formatters and let the pull request run the rest.

A change to what this page lists rewrites it, and the READMEs of the store that changed.
