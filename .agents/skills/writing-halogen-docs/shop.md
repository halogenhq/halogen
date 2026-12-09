# Shop, the docs' app

Shop (`examples/shop`, crate `halogen-shop`, library `app`) is the store used throughout Halogen's documentation. Read its source for the exact declarations. A sample of application code starts with hidden `# use app::*;`, so `crate::models::Product` resolves. A test imports from `app::`.

## The panel

`app::admin::panel()` mounts a `Panel<User>` at `/admin`, drawn by `halogen_react::React`. `AdminPolicy::view_panel` admits both team roles. `Department::{Sales, Catalog}` groups navigation. The brand has light and dark logos and primary color `#3654d5`. Form defaults hide seconds.

The panel registers `OrderResource`, `CustomerResource`, `ProductResource`, `CategoryResource`, `OrderItemResource` and `TagResource`. Categories and tags are simple resources. Orders have a View page with an infolist and an items relation manager. Products have a View page. The orders list carries status tabs and row and bulk shipping actions.

The profile uses `ProfilePage` with `AiAccess`. The panel registers `access_tokens::<AccessToken>()` and `oauth_store::<OAuthClient>()` and enables `Mcp::new().oauth()`. Authenticated MCP calls answer `501`. Password reset and email-change verification are enabled. Multi-factor authentication is optional, with authenticator apps and recovery codes, email codes and passkeys. `DatabaseNotification` backs the bell. `StockAlerts` embeds a custom element at the sidebar's end and an authenticated CSV download of products that run low.

The panel has no tenant configured. The tenancy guides declare panels over `Store`, `Coupon`, `Supplier` and `Subscription` using the models below. Activity, discussion and collaborative-draft storage models support those guides' samples.

## Models and columns

The tables list stored fields. Model sources also declare their relations, policies and factories. `halogen::columns!` exposes typed columns for the catalog, sales and tenancy models. The notification, activity, discussion and collaboration macros implement their storage contracts. `AccessToken` keeps scoped personal tokens. `OAuthClient`, `OAuthConsent`, `OAuthAuthorizationCode`, `OAuthToken` and `OAuthIdentity` keep clients, grants and verified identity-provider links through `#[halogen::oauth_store]`.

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

- `Role::{Admin, Staff}`: admins keep the catalog and delete orders and customers; staff read the catalog, take orders and look after customers. `User::factory()` creates an admin; `.staff()` creates staff.
- `ProductStatus::{Draft, Active, Archived}`: gray/pencil, success/circle check and warning/archive respectively.
- `OrderStatus::{Pending, Processing, Shipped, Delivered, Cancelled}`: `is_open()` accepts pending and processing orders.
- `ShippingMethod::{Standard, Express, Pickup}` describes delivery choices.
- `Newsletter::{NewArrivals, Offers, BackInStock}` describes opted-in email lists.
- `ContactChannel::{Email, Sms, Phone}` describes contact preferences.
- `Address` holds `label`, `street`, `city`, optional `postal_code`, `country` and `primary` for the customer's JSON list.
- `PageBlock` holds `TextBlock`, `ProductBlock` and `BannerBlock` for a category's page.

## Actions, widgets and tests

`MarkAsShipped` authorizes through `OrderPolicy::ship`, writes status and shipment time and returns a success toast. `MarkSelectedAsShipped` does the same for each open order in a selection. `UseCustomerCountry` fills the shipping country from the selected customer.

`ShopDashboard` is the home page. `ShopOverview` compares the last 30 days' revenue, orders, customers and average order with the preceding period. `RevenuePerWeek` charts 16 weeks; `OrdersByStatus` charts 30 days. Cancelled orders do not contribute to revenue.

The deterministic seed creates Olivia Martin (`admin@example.com`, Admin), Sam Rivera (`staff@example.com`, Staff), eight categories, eighteen products, sixty customers and 320 orders. Both passwords are `password`.

`app::testing::create()` and `configure()` use `refresh_database()`. `panel_boots.rs` checks boot; `smoke.rs` walks each resource; `mark_as_shipped.rs` and `schema_snapshots.rs` are the tutorial's focused action and schema assertions. `src/docs.rs` and its section modules compile the documentation and the READMEs.

## Extending Shop

A page whose samples need what Shop doesn't hold extends Shop, in the page's lane and commit. First check whether the sample can do without it: each sample is a crate of its own, so a sample can declare its own resource, action, widget or page over Shop's models without touching Shop. Extend Shop for data (a model, a column, an enum) that samples need, and for a resource, page or widget only when the tutorial reaches it or a preview or screenshot is taken from it.

What you add belongs to a small online store: reviews, coupons, suppliers, shipments, refunds, tags. Never The Forge's domain, and never a model that exists only to show a feature.

### Add a model

Add it in files of its own:

1. `src/models/<model>.rs`: the model with `halogen::columns!`, its enums, its policy and its factory, written like the others.
2. `database/migrations/2026_12_10_<NNNNNN>_create_<table>_table.rs`, with a timestamp in your lane's range (below).
3. Its lines in `src/models/mod.rs`: `mod <model>;` and its `pub use`.
4. If the panel shows it: `src/admin/resources/<plural>.rs`, its lines in `src/admin/resources/mod.rs`, one `.resource::<…>()` line at the end of `panel()`'s resources in `src/admin/mod.rs`, and its smoke test at the end of `tests/smoke.rs`.

### Add a column

Add a migration in your lane's range that alters the table (`tx.schema().alter("products", |table| …)`), and the field in the model's struct, after its other columns and before its relations. Make the column nullable or give it a default, so the seed and the factories keep working.

### Migration timestamps per lane

Lane L*n* names its migrations `2026_12_10_<n×1000 … n×1000+999>`, zero-padded to six digits: L1 uses `001000`–`001999`, L3 `003000`–`003999`, L12 `012000`–`012999`. Lanes never collide, and every lane's migrations run after Shop's own. A migration may depend only on Shop's tables and your own lane's, since another lane's may not be there.

### Keep Shop working

- `cargo run -- migrate:fresh --seed` still works: a new table needs no seed, and if it gets one, it is a file of its own in `database/seeders/`, deterministic like the others, called from `database()` with one line.
- `cargo test -p halogen-shop` passes (the panel boots, the smoke tests run), and `cargo clippy -p halogen-shop --all-targets -- -D warnings` is clean.
- Shop's `README.md` describes its domain. Don't patch it from a lane: report what you added, and the integration rewrites the README once for every lane, along with this file.
