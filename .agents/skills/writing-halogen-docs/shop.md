# Shop, the store in the guide

Use Shop for the tutorial, documentation samples, live previews and screenshots. The tutorial builds one workflow in the store. `getting-started/example-apps` compares it with the finished app. Keep framework feature tests and the magazine domain in The Forge.

Paths here start at `rust/examples/shop/` unless stated otherwise. The Cargo package is `halogen-shop` and its library is `app`. Go Shop lives in the separate module `go/examples/shop/`. The stores share a domain, seed order and smoke cases.

## Panel and access

`src/app.rs` registers `admin::panel()` from `src/admin/mod.rs`. The panel at `/admin` uses `Panel<User>` and `halogen_react::React`. It has light and dark logos, primary colour `#3654d5` and forms that omit seconds. `AdminPolicy::view_panel` admits the whole team.

| Where | Resource | What to use in a sample |
|---|---|---|
| Sales | `OrderResource` | Search by number or customer, choose a status tab, group by status or day, filter by placing date or the segment builder, count the orders, ship orders, export the list or open the View infolist and items manager. AI clients read orders without their notes, ship them and delete one once the user confirms. An open order placed more than two days ago shows a red status. The form records who took the order, its delivery window, method and gift wrap. |
| Under an order | `OrderItemResource` | Edit a line through `ItemsRelationManager`. Order items have no sidebar entry. |
| Sales | `CustomerResource` | Edit contact details, a discount, newsletters, tags and addresses, find customers without orders, view orders or import name, email, phone and country. Email identifies an existing customer. |
| Catalog | `ProductResource` | Edit price, a sale, stock, photos, a manual, specifications and structured data. The list shows photos, colours and stock, edits stock, status and the featured flag in the row, groups by category and filters low stock. Read the View infolist. |
| Catalog | `CategoryResource` | Pick a colour and a parent from a tree in the list modal. |
| Catalog | `TagResource` | Edit the name and slug in a list modal. |

Both roles read the catalog, work with customers and orders, and maintain order items. Only admins change the catalog, see product cost or delete orders and customers. `User::factory()` creates an admin. Choose `.staff()` for the other role.

The panel offers password resets. `ProfilePage` edits the member's name and requests email changes with the current password and verification at the replacement address. Members can use an authenticator app with recovery codes, email codes or passkeys. `DatabaseNotification` backs the bell.

The profile includes `AiAccess`. The panel registers `AccessToken`, the `OauthClient` store and MCP with OAuth at `/admin/mcp`. Resources use the default read exposure. The panel doesn't register the HTTP API or a tenant. The tenancy examples declare their own panels.

`StockAlerts` shows admins a low-stock count at the end of the sidebar. Its CSV at `/admin/stock-alerts/low-stock` lists active products below `STOCK_ALERTS_THRESHOLD`, default 10, fewest units first. Staff receive a 403.

## Models and columns

Start at `src/models/mod.rs` for exports. Each model lives in the snake_case file for its name under `src/models/`, except `OrderItem`, which shares `order.rs`. Bind fields to typed columns and relationships, such as `Product::name` and `Order::customer`. Read the model for its policy, factory and attributes.

In the tables, a trailing `?` on a type means `Option<T>`. Each named group uses the type that follows it. The store models in the first two tables all have `id: i64`, `created_at: Timestamp` and `updated_at: Timestamp` in addition to the columns shown.

### Sales and catalog

| Model | Stored columns | Relations |
|---|---|---|
| `Order` | `customer_id: i64`, `number: String`, `status: OrderStatus`, `total: Decimal`, `shipping_country: String`, `notes: String?`, `placed_at: Timestamp`, `shipped_at: Timestamp?`, `lock_version: i64`, `shipping_method: ShippingMethod`, `gift_wrap: bool`, `deliver_after: civil::Time?`, `user_id: i64?` | Belongs to `customer` and optional `user`. Has many `items`. |
| `OrderItem` | `order_id, product_id: i64`, `quantity: i32`, `unit_price: Decimal` | Belongs to `order` and `product`. |
| `Customer` | `name, email, country: String`, `phone, region: String?`, `deleted_at: Timestamp?`, `birthday: civil::Date?`, `discount: i32`, `newsletters: Json<Vec<Newsletter>>?`, `tags: Json<Vec<String>>?`, `addresses: Json<Vec<Address>>?`, `contact_channels: Json<Vec<ContactChannel>>?` | Has many `orders`. |
| `Product` | `category_id: i64`, `name, slug, sku: String`, `description: String?`, `price: Decimal`, `stock: i32`, `status: ProductStatus`, `featured: bool`, `images, colors: Json<Vec<String>>?`, `sale_price, cost: Decimal?`, `sale_starts_at, sale_ends_at, deleted_at: Timestamp?`, `manual, manual_name, keywords, structured_data: String?`, `stock_levels: Json<[i32; 2]>?`, `specifications: Json<BTreeMap<String, String>>?` | Belongs to `category`, has many `order_items` and shares `tags` through `product_tag`. |
| `Category` | `parent_id: i64?`, `name, slug: String`, `color, image: String?`, `page: Json<Vec<PageBlock>>?`, `position: i32` | Belongs to an optional `parent` and has many `products`. |
| `Tag` | `name, slug: String` | Shares `products` through `product_tag`. |

Orders use `number` as their route key and products use `slug`. A customer's tags are JSON strings. A product's tags are related records.

### Team, settings and tenancy

| Model | Stored columns | Relations |
|---|---|---|
| `User` | `name, email: String`, `email_verified_at: Timestamp?`, `password: PasswordHash`, `remember_token: RememberToken?`, `role: Role`, `locale, timezone: String?`, `app_authentication_secret: Encrypted<String>?`, `app_authentication_last_step: i64?`, `app_authentication_recovery_codes: Encrypted<Vec<String>>?`, `has_email_authentication: bool`, `passkeys: Json<Vec<Passkey>>?` | The member who signs in |
| `Setting` | `store_name, support_email: String`, `free_shipping_threshold: Decimal?` | Schema page values |
| `Store` | `name, slug: String`, `logo: String?` | Many `users` through `store_user` |
| `Coupon` | `store_id: i64`, `code: String`, `percent_off: i32` | Belongs to `store` |
| `Subscription` | `store_id: i64`, `ends_at: Timestamp` | Belongs to `store` |
| `Supplier` | `name, email: String` | Many `stores` through `store_supplier` |

### Notifications, collaboration and client access

Each model below has `id: Ulid` and `created_at: Timestamp`. The table includes `updated_at` wherever the model stores it.

| Model | Other stored columns |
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
| `Department` in `src/admin/mod.rs` | `Sales`, `Catalog` |
| `ProductStatus` | `Draft`, `Active`, `Archived` |
| `OrderStatus` | `Pending`, `Processing`, `Shipped`, `Delivered`, `Cancelled`. The first two satisfy `is_open()`. |
| `ShippingMethod` | `Standard`, `Express`, `Pickup` |
| `Newsletter` | `NewArrivals`, `Offers`, `BackInStock` |
| `ContactChannel` | `Email`, `Sms`, `Phone` |
| `Address` | `label`, `street`, `city`, optional `postal_code`, `country` and the `primary` flag |
| `PageBlock` | `Banner(BannerBlock)` with heading, optional subheading and image, `Text(TextBlock)` with content, `Product(ProductBlock)` with a product ID and optional note |

## Actions and dashboard

`src/admin/actions/mark_as_shipped.rs` defines `MarkAsShipped` and `MarkSelectedAsShipped`. Both check `OrderPolicy::ship`, patch the status optimistically and write `Shipped` and `shipped_at`. The row action returns a success toast. The bulk action skips closed orders and clears the selection on completion. `UseCustomerCountry` fills the order form's shipping country from the selected customer. Saving the form persists it.

`ShopDashboard` in `src/admin/dashboard.rs` opens at the panel root. Its widgets live in `src/admin/widgets/`.

- `ShopOverview` loads eagerly. Daily trends compare the last 30 days of revenue, order count, customer signups and average order value with the preceding 30 days.
- `RevenuePerWeek` plots 16 weeks. Both revenue widgets exclude cancelled orders from their order figures.
- `OrdersByStatus` counts each status over 30 days, including cancellations.

## Modules that pages share

When one sample defines a type or function and another imports it, use its application path. A module can compile without being registered on the running panel.

| Source | What other samples can import |
|---|---|
| `src/admin/components/` | `StockStepper`, `StockLevel`, `StockLevelEntry`, `LEVELS`, `LoginHelp`, `OrdersToShip`, `PriceNote`, `ProductSales` and their props |
| `src/admin/exports/` | `JsonLines`, one JSON object per line |
| `src/admin/search/` | `Handbook`, a global search provider for the team's handbook |
| `src/admin/clusters/` | `CatalogCluster` |
| `src/admin/pages/` | `RegisterStorePage` and `EditStoreProfilePage` for tenant panels |
| `src/http/middleware/` | `add_server_timing`, which reports request duration in milliseconds |
| `src/billing.rs` | `Subscriptions`, the store's billing portal and subscription check |
| `src/events.rs` | `OrderPlaced`, broadcast on the private `storefront.orders` channel |
| `src/stores/` | `ProductPhoto` and `ProductPhotos`, a record store over the public disk's `products/` folder |
| `src/warehouse/` | `Warehouse`, its policy and a second panel at `/warehouse` for orders and customers |
| `src/policies/report.rs` | `ReportPolicy::view_revenue`, an admin-only ability |

## Seed and tests

`database/seeders/mod.rs` calls `team`, `catalog` and `sales` in order. Both accounts sign in at `/admin/login` with `password`.

| Role | Name | Email |
|---|---|---|
| Admin | Olivia Martin | `admin@example.com` |
| Staff | Sam Rivera | `staff@example.com` |

The seed creates eight categories, eighteen products, sixty customers and 320 orders with one to three lines each. The rows and their order are fixed. Times are relative to the seed run. Orders span 180 days and have numbers 10001 through 10320. `OrderFactory` chooses unique numbers from 20000 through 99999 so a test order never takes a seeded number. The studio headphones, `AUD-1003`, are the one active product under ten units, so they show in the Stock alerts download and count.

Every application test starts on this seed, so a test that counts rows searches for the records it creates or compares the counts before and after. `src/testing.rs` builds an isolated app with `refresh_database()` and `seed_once(crate::seeders::database)`. Its `create_with(panel)` builds the same app around another panel, for a test of a declaration that the running panel doesn't register. Use a factory for extra records. Pure assertions, page checks and preview construction need no seeded app. Preview records come from `Sample` in `docs/previews/tests/common/mod.rs`.

`tests/panel_boots.rs` checks registration. `tests/smoke.rs` runs every `conformance/http/smoke` case as the first seeded user with the named role. The other store tests cover shipping, per-role schema snapshots, customer and product View pages and the Stock alerts plugin, and the pages include them by region. `tests/plugin_crate.rs` runs a plugin crate's test on `halogen::testing::plugin_app` and names nothing of `app`, whose authentication pages a plugin's application would refuse.

## Where samples live

Follow [the include and preview rules](SKILL.md#include-samples-from-shop), and find a page's docs crate under `docs/` in [the sample homes](SKILL.md#rust-sample-homes). Keep the same region ID in both editions. Use separate marker lines and keep the trailing comma with a list element.

| Sample | Home in Rust Shop |
|---|---|
| Application code | The actual file, including migrations, models, resources, widgets, shared modules and test setup |
| Alternative declaration | A descriptive public module in `docs/<group>/src/<page>.rs`, declared in the docs crate's `src/lib.rs` |
| Test or discovered variant | `docs/<group>/tests/samples/<page>.rs`, declared in the docs crate's `tests/samples/main.rs` |
| Deliberate compiler error | `tests/compile_fail/<section>/<page>/<name>.rs` beside its `.stderr` |
| Unbuilt API | `samples/roadmap/<section>/<page>.rs` with an unfinished phase on the page |
| Historic upgrade | `samples/upgrade/0-2.rs`. The newest guide, `upgrade/0-3`, uses compiled files and trybuild. |

Go Shop keeps real code in place, variants in `docs/<section>/<page>/<dir>/` and tests in `_test.go` files, the tests that no page includes in `tests/samples`. Its `tests/scenes` compares each previewed sample with the corresponding part of Rust Shop's scene. Both stores run the shared smoke cases. Check `go/examples/shop/README.md` and the registered resources for differences. For example, Go Shop registers a Store settings page and leaves out passkeys, client tokens and MCP.

## Extend Shop for a page

Use a variant over existing data when only the declaration differs. Add data when a store task calls for it. Register a resource, widget or page in the running panel when the tutorial, a test or an illustration needs it. Keep the change with the page.

### Add a model

1. Define the `#[model]` struct in `src/models/<model>.rs` with the needed relations, enums, policy and factory. Declare and export it from `src/models/mod.rs`.
2. Create its table in `database/migrations/`. Follow the schema API in the coupons migration for a tenant key and a per-store unique constraint.
3. If the panel uses the model, declare `src/admin/resources/<plural>.rs`, export it from `resources/mod.rs` and register it in `src/admin/mod.rs`. Add the shared smoke case and its entry in `tests/smoke.rs`.
4. If the store needs seeded records, write a deterministic seeder in `database/seeders/` and call it from `database()`. Extend preview data separately when a visible option needs it.

### Add a column

Alter the table with `tx.schema().alter(...)` in a migration. Make the column nullable or supply a default so existing rows, factories and seeders remain valid. Put the field after the stored columns and before relations. Index the lookups the panel uses, as the order and category indexes in `2026_12_10_019000_index_the_order_lookups.rs` do.

### Reserve migration numbers

Use `2026_12_10_<NNNNNN>_<operation>.rs`. For lane L*n*, choose a free six-digit number from `n × 1000` through `n × 1000 + 999`, so L1 takes `001000` through `001999`. Depend only on base tables and the lane's own migrations. Mirror changes to shared tables, migration names and seed order in Go Shop in the same change.

### Verification

Use a disposable Shop database. From `rust/examples/shop/`, `cargo run -- migrate:fresh --seed` recreates the tables and loads the store. PostgreSQL is the default. Match the feature and URL when selecting MySQL or SQLite.

From `rust/` run `cargo fmt --all -- --check`, then `cargo clippy --all-targets -- -D warnings` and `cargo test` with `-p halogen-shop` and each docs crate whose samples changed, such as `-p halogen-shop-docs-forms-fields`, adding `-p halogen-shop-docs-previews` for a preview. Keep Shop's 90-column width, which its docs crates share. Review the [page, preview and diagnostic checks](SKILL.md#check-the-pages). From `go/examples/shop/` run `go vet ./...` and `go test ./...` for Go changes.

Rewrite affected READMEs and this inventory whole. If a writer is integrating several lanes, send the combined facts through the lane handoff.
