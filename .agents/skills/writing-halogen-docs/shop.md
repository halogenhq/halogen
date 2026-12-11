# Shop, the docs' app

Shop is the small online store that the docs are written against. The Rust edition's Shop is `rust/examples/shop`, package `halogen-shop`, with library name `app`, a member of the Cargo workspace in `rust/`: the tutorial builds it, the Rust edition's samples compile against it, and the previews and the website's screenshots come from its panel. The Go edition's Shop, `go/examples/shop`, has the same domain, models and seed (D59), and the Go edition's samples are regions of its files. This inventory describes the Rust app; read the app's source for exact declarations. Rust application samples start with hidden `# use app::*;` so paths such as `crate::models::Product` resolve; test samples import from `app::`.

## Panel and access

`app::admin::panel()` returns a `Panel<User>` mounted at `/admin` and rendered by `halogen_react::React`. `AdminPolicy::view_panel` admits both team roles. `Department::{Sales, Catalog}` groups the navigation. The brand has light and dark logos, primary color `#3654d5` and form defaults that hide seconds.

The panel registers `OrderResource`, `CustomerResource`, `ProductResource`, `CategoryResource`, `OrderItemResource` and `TagResource`. Categories and tags are simple resources that edit in modals. Order items sit under their order. Orders have status tabs, row and bulk shipping actions, a View page with an infolist and an items relation manager. Products also have a View page.

`ProfilePage` includes `AiAccess`. The panel registers `access_tokens::<AccessToken>()`, `oauth_store::<OAuthClient>()` and `Mcp::new().oauth()`. The MCP resource server authenticates credentials and responds `501` to authenticated calls. Password resets and email-change verification are enabled. Users can enable authenticator apps with recovery codes, email codes or passkeys as a second factor. `DatabaseNotification` supplies the bell. `StockAlerts` places a custom element at the sidebar's end and provides an authenticated low-stock CSV download for admins.

The running panel has no tenant configured. The tenancy guides declare panels using `Store`, `Coupon`, `Supplier` and `Subscription`. Activity, discussion and collaborative-draft storage models support the corresponding guide samples.

## Models and columns

The inventory lists each model's stored fields and their Rust types, with source paths relative to `rust/examples/shop`. Model sources also define relations, policies and factories where applicable. Every model is a plain `#[model]` struct: Halogen implements its column traits for every Laravel for Rust model, so `Product::name` or `Order::customer` binds to a builder with no line beside the struct. Storage macros supply the notification, activity, discussion and collaboration contracts. `AccessToken` stores scoped personal tokens; `OAuthClient` implements `#[halogen::oauth_store]`, with the companion models holding grants, tokens and identity-provider links.

### `AccessToken`

Source: `src/models/access_token.rs`.

| Column | Type |
|---|---|
| `id` | `Ulid` |
| `user_id` | `i64` |
| `name` | `String` |
| `token_hash` | `String` |
| `scopes` | `Json<Grant>` |
| `expires_at` | `Timestamp` |
| `last_used_at` | `Option<Timestamp>` |
| `revoked_at` | `Option<Timestamp>` |
| `created_at` | `Timestamp` |

### `ActivityEntry`

Source: `src/models/activity_entry.rs`.

| Column | Type |
|---|---|
| `id` | `Ulid` |
| `user_id` | `Option<i64>` |
| `panel` | `String` |
| `resource` | `Option<String>` |
| `record_key` | `Option<String>` |
| `event` | `String` |
| `batch` | `Option<String>` |
| `tenant` | `Option<String>` |
| `changes` | `Json<Vec<FieldChange>>` |
| `created_at` | `Timestamp` |

### `Category`

Source: `src/models/category.rs`.

| Column | Type |
|---|---|
| `id` | `i64` |
| `parent_id` | `Option<i64>` |
| `name` | `String` |
| `slug` | `String` |
| `created_at` | `Timestamp` |
| `updated_at` | `Timestamp` |
| `color` | `Option<String>` |
| `image` | `Option<String>` |
| `page` | `Option<Json<Vec<PageBlock>>>` |
| `position` | `i32` |

Relations: `parent: BelongsTo<Option<Category>>`, `products: HasMany<Product>`.

### `CollaborationDraft`

Source: `src/models/collaboration_draft.rs`.

| Column | Type |
|---|---|
| `id` | `Ulid` |
| `panel` | `String` |
| `resource` | `String` |
| `record_key` | `String` |
| `field` | `String` |
| `state` | `Vec<u8>` |
| `version` | `i64` |
| `created_at` | `Timestamp` |
| `updated_at` | `Timestamp` |

### `Coupon`

Source: `src/models/coupon.rs`.

| Column | Type |
|---|---|
| `id` | `i64` |
| `store_id` | `i64` |
| `code` | `String` |
| `percent_off` | `i32` |
| `created_at` | `Timestamp` |
| `updated_at` | `Timestamp` |

Relations: `store: BelongsTo<Store>`.

### `Customer`

Source: `src/models/customer.rs`.

| Column | Type |
|---|---|
| `id` | `i64` |
| `name` | `String` |
| `email` | `String` |
| `phone` | `Option<String>` |
| `country` | `String` |
| `region` | `Option<String>` |
| `created_at` | `Timestamp` |
| `updated_at` | `Timestamp` |
| `deleted_at` | `Option<Timestamp>` |
| `birthday` | `Option<civil::Date>` |
| `newsletters` | `Option<Json<Vec<Newsletter>>>` |
| `discount` | `i32` |
| `tags` | `Option<Json<Vec<String>>>` |
| `addresses` | `Option<Json<Vec<Address>>>` |
| `contact_channels` | `Option<Json<Vec<ContactChannel>>>` |

Relations: `orders: HasMany<Order>`.

### `DatabaseNotification`

Source: `src/models/database_notification.rs`.

| Column | Type |
|---|---|
| `id` | `Ulid` |
| `user_id` | `i64` |
| `data` | `Json<Notification>` |
| `read_at` | `Option<Timestamp>` |
| `created_at` | `Timestamp` |

### `DiscussionMessage`

Source: `src/models/discussion_message.rs`.

| Column | Type |
|---|---|
| `id` | `Ulid` |
| `user_id` | `Option<i64>` |
| `panel` | `String` |
| `context_type` | `String` |
| `context_key` | `String` |
| `parent_id` | `Option<Ulid>` |
| `body` | `String` |
| `mentions` | `Json<Vec<Value>>` |
| `edited_at` | `Option<Timestamp>` |
| `deleted_at` | `Option<Timestamp>` |
| `created_at` | `Timestamp` |

### `OAuthAuthorizationCode`

Source: `src/models/oauth_authorization_code.rs`.

| Column | Type |
|---|---|
| `id` | `Ulid` |
| `user_id` | `i64` |
| `oauth_client_id` | `Ulid` |
| `code_hash` | `String` |
| `redirect_uri` | `String` |
| `code_challenge` | `String` |
| `scopes` | `Json<Grant>` |
| `resource` | `String` |
| `expires_at` | `Timestamp` |
| `created_at` | `Timestamp` |

### `OAuthClient`

Source: `src/models/oauth_client.rs`.

| Column | Type |
|---|---|
| `id` | `Ulid` |
| `client_id` | `String` |
| `name` | `String` |
| `client_uri` | `Option<String>` |
| `logo_uri` | `Option<String>` |
| `redirect_uris` | `Json<Vec<String>>` |
| `is_registered` | `bool` |
| `created_at` | `Timestamp` |
| `updated_at` | `Timestamp` |

### `OAuthConsent`

Source: `src/models/oauth_consent.rs`.

| Column | Type |
|---|---|
| `id` | `Ulid` |
| `user_id` | `i64` |
| `oauth_client_id` | `Ulid` |
| `scopes` | `Json<Grant>` |
| `issuer` | `Option<String>` |
| `created_at` | `Timestamp` |
| `updated_at` | `Timestamp` |

### `OAuthIdentity`

Source: `src/models/oauth_identity.rs`.

| Column | Type |
|---|---|
| `id` | `Ulid` |
| `user_id` | `i64` |
| `issuer` | `String` |
| `tenant` | `Option<String>` |
| `subject` | `String` |
| `created_at` | `Timestamp` |

### `OAuthToken`

Source: `src/models/oauth_token.rs`.

| Column | Type |
|---|---|
| `id` | `Ulid` |
| `user_id` | `i64` |
| `oauth_client_id` | `Ulid` |
| `token_hash` | `String` |
| `refresh_token_hash` | `Option<String>` |
| `scopes` | `Json<Grant>` |
| `resource` | `String` |
| `expires_at` | `Timestamp` |
| `refresh_expires_at` | `Option<Timestamp>` |
| `revoked_at` | `Option<Timestamp>` |
| `created_at` | `Timestamp` |

### `Order`

Source: `src/models/order.rs`.

| Column | Type |
|---|---|
| `id` | `i64` |
| `customer_id` | `i64` |
| `number` | `String` |
| `status` | `OrderStatus` |
| `total` | `Decimal` |
| `shipping_country` | `String` |
| `notes` | `Option<String>` |
| `placed_at` | `Timestamp` |
| `shipped_at` | `Option<Timestamp>` |
| `created_at` | `Timestamp` |
| `updated_at` | `Timestamp` |
| `lock_version` | `i64` |
| `shipping_method` | `ShippingMethod` |
| `gift_wrap` | `bool` |
| `deliver_after` | `Option<civil::Time>` |
| `user_id` | `Option<i64>` |

Relations: `customer: BelongsTo<Customer>`, `items: HasMany<OrderItem>`, `user: BelongsTo<Option<User>>`.

### `OrderItem`

Source: `src/models/order.rs`.

| Column | Type |
|---|---|
| `id` | `i64` |
| `order_id` | `i64` |
| `product_id` | `i64` |
| `quantity` | `i32` |
| `unit_price` | `Decimal` |
| `created_at` | `Timestamp` |
| `updated_at` | `Timestamp` |

Relations: `order: BelongsTo<Order>`, `product: BelongsTo<Product>`.

### `Product`

Source: `src/models/product.rs`.

| Column | Type |
|---|---|
| `id` | `i64` |
| `category_id` | `i64` |
| `name` | `String` |
| `slug` | `String` |
| `sku` | `String` |
| `description` | `Option<String>` |
| `price` | `Decimal` |
| `stock` | `i32` |
| `status` | `ProductStatus` |
| `featured` | `bool` |
| `images` | `Option<Json<Vec<String>>>` |
| `created_at` | `Timestamp` |
| `updated_at` | `Timestamp` |
| `sale_price` | `Option<Decimal>` |
| `sale_starts_at` | `Option<Timestamp>` |
| `sale_ends_at` | `Option<Timestamp>` |
| `manual` | `Option<String>` |
| `manual_name` | `Option<String>` |
| `stock_levels` | `Option<Json<[i32; 2]>>` |
| `cost` | `Option<Decimal>` |
| `keywords` | `Option<String>` |
| `specifications` | `Option<Json<BTreeMap<String, String>>>` |
| `structured_data` | `Option<String>` |
| `deleted_at` | `Option<Timestamp>` |
| `colors` | `Option<Json<Vec<String>>>` |

Relations: `category: BelongsTo<Category>`, `order_items: HasMany<OrderItem>`, `tags: BelongsToMany<Tag>`.

### `Setting`

Source: `src/models/setting.rs`.

| Column | Type |
|---|---|
| `id` | `i64` |
| `store_name` | `String` |
| `support_email` | `String` |
| `free_shipping_threshold` | `Option<Decimal>` |
| `created_at` | `Timestamp` |
| `updated_at` | `Timestamp` |

### `Store`

Source: `src/models/store.rs`.

| Column | Type |
|---|---|
| `id` | `i64` |
| `name` | `String` |
| `slug` | `String` |
| `logo` | `Option<String>` |
| `created_at` | `Timestamp` |
| `updated_at` | `Timestamp` |

Relations: `users: BelongsToMany<User>`.

### `Subscription`

Source: `src/models/subscription.rs`.

| Column | Type |
|---|---|
| `id` | `i64` |
| `store_id` | `i64` |
| `ends_at` | `Timestamp` |
| `created_at` | `Timestamp` |
| `updated_at` | `Timestamp` |

Relations: `store: BelongsTo<Store>`.

### `Supplier`

Source: `src/models/supplier.rs`.

| Column | Type |
|---|---|
| `id` | `i64` |
| `name` | `String` |
| `email` | `String` |
| `created_at` | `Timestamp` |
| `updated_at` | `Timestamp` |

Relations: `stores: BelongsToMany<Store>`.

### `Tag`

Source: `src/models/tag.rs`.

| Column | Type |
|---|---|
| `id` | `i64` |
| `name` | `String` |
| `slug` | `String` |
| `created_at` | `Timestamp` |
| `updated_at` | `Timestamp` |

Relations: `products: BelongsToMany<Product>`.

### `User`

Source: `src/models/user.rs`.

| Column | Type |
|---|---|
| `id` | `i64` |
| `name` | `String` |
| `email` | `String` |
| `email_verified_at` | `Option<Timestamp>` |
| `password` | `PasswordHash` |
| `remember_token` | `Option<RememberToken>` |
| `role` | `Role` |
| `locale` | `Option<String>` |
| `timezone` | `Option<String>` |
| `app_authentication_secret` | `Option<Encrypted<String>>` |
| `app_authentication_last_step` | `Option<i64>` |
| `app_authentication_recovery_codes` | `Option<Encrypted<Vec<String>>>` |
| `has_email_authentication` | `bool` |
| `passkeys` | `Option<Json<Vec<Passkey>>>` |
| `created_at` | `Timestamp` |
| `updated_at` | `Timestamp` |

## Enums and value types

- `Role::{Admin, Staff}` controls policy behaviour. Admins maintain the catalog and may delete orders and customers; staff read the catalog, take orders and look after customers. `User::factory()` creates an admin; `.staff()` creates staff.
- `ProductStatus::{Draft, Active, Archived}` pairs gray with a pencil, success with a circle check, and warning with an archive icon.
- `OrderStatus::{Pending, Processing, Shipped, Delivered, Cancelled}` identifies an order's stage. `is_open()` accepts pending and processing orders.
- `ShippingMethod::{Standard, Express, Pickup}` supplies delivery choices.
- `Newsletter::{NewArrivals, Offers, BackInStock}` supplies email subscription choices.
- `ContactChannel::{Email, Sms, Phone}` supplies contact preferences.
- `Address` contains `label`, `street`, `city`, optional `postal_code`, `country` and `primary` for a customer's JSON address list.
- `PageBlock::{Banner, Text, Product}` wraps `BannerBlock`, `TextBlock` and `ProductBlock` for category pages.

## Actions and dashboard

`MarkAsShipped` authorizes through `OrderPolicy::ship`, updates the status and shipment time, and returns a success toast. Its optimistic row patch displays the shipped status while the request runs. `MarkSelectedAsShipped` ships each authorized open order in a selection and skips denied records. `UseCustomerCountry` fills the order's shipping country from the selected customer.

`ShopDashboard` is the home page. `ShopOverview` compares revenue, orders, customers and average order over the last 30 days with the preceding period, with daily trends. `RevenuePerWeek` charts 16 weeks, and `OrdersByStatus` charts 30 days. Revenue excludes cancelled orders.

## Seed and tests

The deterministic seed creates Olivia Martin (`admin@example.com`, Admin) and Sam Rivera (`staff@example.com`, Staff), both with password `password`. It creates eight categories, eighteen products, sixty customers and 320 orders.

`app::testing::create()` and `configure()` use `refresh_database()`. `panel_boots.rs` checks boot, and `smoke.rs` runs Shop's smoke cases from `conformance/http/smoke`, which every language's Shop passes, walking the resources and policy denials. `mark_as_shipped.rs` and `schema_snapshots.rs` hold the tutorial's focused assertions, and `customer_view.rs` and `product_view.rs` the View pages' record loading and field visibility. `stock_alerts_plugin.rs` checks plugin conformance and the download's access and contents. `docs_previews.rs` writes and checks the previews' scenes. `src/docs.rs` and the modules under `src/docs/`, one per section of the Rust edition, compile the Rust edition's pages and the READMEs, which they read from the repository's root. Framework feature tests belong to The Forge.

## Extending Shop

Add what a page needs in its lane and change. First decide whether the sample can declare its own resource, action, widget or page over existing Shop models: each sample is a separate crate, so those declarations don't require extending the running app. Extend Shop for missing data, such as a model, column or enum. Add a resource, page or widget to the app when the tutorial reaches it or a preview or screenshot uses it.

Keep additions within a small online store: reviews, coupons, suppliers, shipments, refunds and tags. Don't introduce The Forge's domain or a model whose only purpose is demonstrating a feature. An addition to Shop is an addition to Go Shop once it exists, with the same table, columns and seed, so both editions' samples read the same records. Documentation affected by the addition, including this inventory and Shop's README, follows [SKILL.md](SKILL.md)'s whole-file rewrite workflow. Reviewers report findings for the writer to fold in.

### Adding a model

Use the existing models as the pattern, with paths relative to `rust/examples/shop`:

1. Create `src/models/<model>.rs` with the `#[model]` struct, its enums, policy and factory as needed. The struct needs nothing else for Halogen's builders to take its columns and relations.
2. Create `database/migrations/2026_12_10_<NNNNNN>_create_<table>_table.rs` within the lane's timestamp range.
3. Declare the module and its public exports in `src/models/mod.rs`.
4. If the panel displays it, create `src/admin/resources/<plural>.rs`, export it from the resources module, register it in `src/admin/mod.rs` and add its smoke coverage in `tests/smoke.rs`.

### Adding a column

Create an altering migration in the lane's range, using the schema API, such as `tx.schema().alter("products", |table| …)`. Put the model field after the other stored columns and before relations. Make it nullable or give it a default so factories and seeders stay valid.

### Migration ranges

Lane L*n* uses `2026_12_10_<n×1000 … n×1000+999>`, padded to six digits. L1 uses `001000`–`001999`, L3 uses `003000`–`003999`, and L12 uses `012000`–`012999`. These ranges follow Shop's base migrations and keep lanes from colliding. Depend only on Shop's base tables and the lane's own additions, since other lanes may be absent.

### Verification and handoff

- Keep `cargo run -- migrate:fresh --seed` working, run in `rust/examples/shop`. A table need not be seeded; if it needs data, use its own deterministic file in `database/seeders/` and call it from `database()`.
- Run `cargo test -p halogen-shop` and `cargo clippy -p halogen-shop --all-targets -- -D warnings` in `rust/`; the panel must boot and the smoke tests must pass.
- In a multi-lane docs effort, report additions for the integrating writer, who rewrites Shop's README and this inventory whole with the combined facts. Don't make lane-specific README patches. In work without that integration handoff, rewrite the affected documentation in the same change.
