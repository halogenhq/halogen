# Shop, the docs' app

Shop (`examples/shop`, crate `halogen-shop`, library `app`) is a small online store's admin panel, and every sample of the docs names its things. This file lists what it holds, so a sample never invents a model, a column or a variant, and the rule for extending it when a page needs more. Read the code when a detail matters: it is short.

In a doctest, a hidden `# use app::*;` makes `crate::models::Product`, `crate::admin::Department` and `crate::policies::AdminPolicy` resolve as they do in Shop's own files. A test sample imports from `app::`, as `tests/smoke.rs` does.

## The panel

`app::admin::panel()` (`src/admin/mod.rs`) returns the `Panel<User>` mounted at `/admin`:

- entry: `Panel::new(AdminPolicy::view_panel)`, which lets every user of the team in;
- renderer: `.renderer::<React>()` from `halogen_react`;
- brand: `brand_logo("/logo.svg")`, `dark_mode_brand_logo("/logo-dark.svg")`, `brand_logo_height("1.75rem")`, `favicon("/favicon.svg")`, `colors(Colors::new().primary("#3654d5"))`;
- navigation: `enum Department { Sales, Catalog }` (derives `halogen::HasLabel`), each a `NavigationGroup` with `Icon::ShoppingCart` and `Icon::Store`;
- `form_defaults(FormDefaults::new().without_seconds())`: orders are placed and shipped to the minute;
- `dashboard::<ShopDashboard>()`, then the resources `OrderResource`, `CustomerResource`, `ProductResource`, `CategoryResource`.

## Models

Each model lives in `src/models/<model>.rs` with its enums, its policy and its factory, and `src/models/mod.rs` re-exports them. Every model has `id: i64`, `created_at: Timestamp` and `updated_at: Timestamp`, and calls `halogen::columns!(Model)`, so its columns are `Model::name` and so on.

### `User`

A member of the team, who logs in. `#[model]`, `#[derive(Authenticatable)]`.

| Column | Type | Notes |
|---|---|---|
| `name` | `String` | |
| `email` | `String` | unique |
| `email_verified_at` | `Option<Timestamp>` | |
| `password` | `PasswordHash` | `#[serde(skip)]` |
| `remember_token` | `Option<RememberToken>` | `#[serde(skip)]` |
| `role` | `Role` | |

`user.is_admin()` is `role == Role::Admin`. `User::factory()` makes an admin; `.staff()` makes one of the staff.

`enum Role { Admin, Staff }` derives `laravel::Enum`, `halogen::HasLabel`, `halogen::HasOptions`. An admin runs the whole shop; the staff ship the orders, look after the customers, and read the catalog.

### `Category`

A shelf of the catalog, in a tree: Audio, with Headphones and Speakers under it.

| Column | Type | Notes |
|---|---|---|
| `parent_id` | `Option<i64>` | foreign key to `categories`, nulled when the parent goes; indexed |
| `name` | `String` | |
| `slug` | `String` | unique |

Relations: `parent: BelongsTo<Option<Category>>` (foreign key `parent_id`), `products: HasMany<Product>`.

### `Product`

Something the shop sells. `#[model(route_key = "slug")]`, so its URLs read `/admin/products/aria-headphones/edit`.

| Column | Type | Notes |
|---|---|---|
| `category_id` | `i64` | foreign key |
| `name` | `String` | indexed |
| `slug` | `String` | unique |
| `sku` | `String` | unique, at most 32 characters |
| `description` | `Option<String>` | HTML, from the rich editor |
| `price` | `Decimal` | `decimal(10, 2)` |
| `stock` | `i32` | `#[default]`, 0 |
| `status` | `ProductStatus` | `#[default]`, `Draft` |
| `featured` | `bool` | `#[default]`, false; shown on the store's home page |
| `images` | `Option<Json<Vec<String>>>` | paths on the `public` disk, the first the cover |

Relations: `category: BelongsTo<Category>`, `order_items: HasMany<OrderItem>`.

`enum ProductStatus` derives `laravel::Enum`, `HasLabel`, `HasColor`, `HasIcon`, `HasOptions`:

| Variant | Color | Icon |
|---|---|---|
| `Draft` | `Gray` | `Pencil` |
| `Active` | `Success` | `CircleCheck` |
| `Archived` | `Warning` | `Archive` |

### `Customer`

Someone who buys from the shop.

| Column | Type | Notes |
|---|---|---|
| `name` | `String` | indexed |
| `email` | `String` | unique |
| `phone` | `Option<String>` | at most 32 characters |
| `country` | `String` | at most 100 characters; where their orders ship |

Relations: `orders: HasMany<Order>`. `created_at` is indexed ("Customer since").

### `Order`

A customer's order. `#[model(route_key = "number")]`, so its URLs read `/admin/orders/10263/edit`.

| Column | Type | Notes |
|---|---|---|
| `customer_id` | `i64` | foreign key |
| `number` | `String` | unique, at most 20 characters |
| `status` | `OrderStatus` | `#[default]`, `Pending` |
| `total` | `Decimal` | shipping included |
| `shipping_country` | `String` | at most 100 characters |
| `notes` | `Option<String>` | |
| `placed_at` | `Timestamp` | indexed, and with `status` |
| `shipped_at` | `Option<Timestamp>` | |

Relations: `customer: BelongsTo<Customer>`, `items: HasMany<OrderItem>`.

`enum OrderStatus` derives the same traits as `ProductStatus`; `status.is_open()` holds for `Pending` and `Processing`:

| Variant | Color | Icon |
|---|---|---|
| `Pending` | `Warning` | `Clock` |
| `Processing` | `Info` | `Package` |
| `Shipped` | `Primary` | `Truck` |
| `Delivered` | `Success` | `PackageCheck` |
| `Cancelled` | `Danger` | `CircleX` |

### `OrderItem`

A line of an order, in `src/models/order.rs`. No factory and no resource.

| Column | Type | Notes |
|---|---|---|
| `order_id` | `i64` | foreign key, deleted with its order |
| `product_id` | `i64` | foreign key |
| `quantity` | `i32` | |
| `unit_price` | `Decimal` | the price paid for each |

Relations: `order: BelongsTo<Order>`, `product: BelongsTo<Product>`.

## Policies

| Policy | Abilities |
|---|---|
| `AdminPolicy` (`src/policies/admin.rs`) | `view_panel(&User) -> bool`: everyone |
| `CategoryPolicy`, `ProductPolicy` | `view_any`: everyone; `create`, `update`, `delete` return `Access`, denied to the staff with "Only an admin changes the catalog." |
| `CustomerPolicy` | `view_any`, `create`, `update`: everyone; `delete`: admins, else "Only an admin deletes a customer." |
| `OrderPolicy` | `view_any`, `create`, `update`: everyone; `delete`: admins, else "Only an admin deletes an order."; `ship(&User, &Order) -> Access`: open orders, else "Only a pending or processing order ships." |

## Resources

In `src/admin/resources/`, re-exported from its `mod.rs`.

| Resource | Model | Navigation | What it shows |
|---|---|---|---|
| `OrderResource` | `Order` | Sales, 1st, `Icon::ShoppingCart` | Form: a `Flex` from `ContainerSize::Xl3` of an "Order" section (number with a `#` prefix, `Select::relationship(Order::customer_id, Customer::name)`, total with a `$` prefix, shipping country, `DateTimePicker` for `placed_at`, notes in a `Textarea`) beside a "Status" aside (`ToggleButtons` of `OrderStatus`, `shipped_at`). Table: number, the customer's name with the country as description, the status as a badge with its color and icon, the items' count, the total as money in USD, the placed time; tabs All, Pending and Processing (counted), Shipped, Delivered, Cancelled; newest first. Row actions: `MarkAsShipped`, then Edit and Delete in an `ActionGroup`. Bulk: `MarkSelectedAsShipped`, `DeleteBulkAction`. |
| `CustomerResource` | `Customer` | Sales, 2nd, `Icon::Users` | Form: name, email (`email()`, unique), phone (`tel()`), country. Table: name with the email as description, country, the orders' count, "Customer since". |
| `ProductResource` | `Product` | Catalog, 1st, `Icon::Package` | Form: a wide column of "Details" (name, slug derived from the name, `RichEditor` description), "Pricing & inventory" (price with a `Money` mask, SKU, stock in units) and "Media" (`FileUpload` of images on the `public` disk, reorderable, at most 8), beside an aside of "Status" (`ToggleButtons` of `ProductStatus`, `Toggle` for featured) and "Organization" (`Select::tree` of categories). Table: name with the SKU, the category's name, price, stock, status badge. Filters: `SelectFilter` of status, `SelectFilter::relationship` of category. |
| `CategoryResource` | `Category` | Catalog, 2nd, `Icon::FolderTree` | `simple`: the list creates and edits in a modal. Form: name, slug derived from it, parent through `Select::tree(...).ignore_record()`. Table: name, parent ("Top level" when none), the products' count. |

Every resource sets `record_title_attribute` (the number for an order, the name for the others). None has a View page, a relation manager, soft deletes, an export or an import yet: a page that teaches one adds it under the rule below.

## Actions

`src/admin/actions/mark_as_shipped.rs`:

- `MarkAsShipped`, an `Action<OrderResource>` with `type Input = ()`, `Icon::Truck` and an optimistic `RowPatch` that sets the status to `Shipped`. It authorizes with `OrderPolicy::ship`, then sets `status` and `shipped_at` and returns `ActionResult::success("Order #… shipped.")`.
- `MarkSelectedAsShipped`, a `BulkAction<OrderResource>` labelled "Mark as shipped", which ships each selected open order, skips the others, and deselects the records after it runs.

## Dashboard and widgets

`ShopDashboard` (`src/admin/dashboard.rs`) is the home page (`PanelPage` with `SLUG = ""`, `Dashboard` with `type Filters = ()`). Its widgets, in `src/admin/widgets/`:

- `ShopOverview`, a `StatsOverviewWidget`, loaded eagerly: the last 30 days' revenue, new orders, new customers and average order against the 30 days before, each with its daily `Trend`; cancelled orders count for none.
- `RevenuePerWeek`, a `ChartWidget`: the revenue of each of the last 16 weeks.
- `OrdersByStatus`, a `ChartWidget`: the last 30 days' orders, one slice per status.

## Data and tests

- Migrations in `database/migrations/`, run by name order: `0001_01_01_000000_create_users_table` (with `sessions`), `000001_create_cache_table`, `000002_create_unaccent_extension` (Postgres only), `000003_create_customers_table`, `000004_create_categories_table`, `000005_create_products_table`, `000006_create_orders_table`, `000007_create_order_items_table`.
- The seed (`database/seeders/`, `database()` calls `team()`, `catalog()`, `sales()`) is deterministic, with no fake data: two users, 8 categories two levels deep, 18 products, 60 customers and 320 orders over six months.
- Logins, password `password`: `admin@example.com` (Olivia Martin, `Role::Admin`) and `staff@example.com` (Sam Rivera, `Role::Staff`).
- `src/testing.rs`: `app::testing::create()` and `configure()`, the application for tests, with `refresh_database()`.
- `tests/panel_boots.rs` runs `halogen::testing::assert_panel_boots(&app::admin::panel())`; `tests/smoke.rs` runs `assert_resource_smoke` for each resource with an admin and a member of the staff.

## Extending Shop

A page whose samples need what Shop doesn't hold extends Shop, in the page's lane and commit. First check whether the sample can do without it: each sample is a crate of its own, so a sample can declare its own resource, action, widget or page over Shop's models without touching Shop. Extend Shop for data (a model, a column, an enum) that samples need, and for a resource, page or widget only when the tutorial reaches it or a preview or screenshot is taken from it.

What you add belongs to a small online store: reviews, coupons, suppliers, shipments, refunds, tags. Never The Forge's domain, and never a model that exists only to show a feature.

### A new model

Add it in files of its own:

1. `src/models/<model>.rs`: the model with `halogen::columns!`, its enums, its policy and its factory, written like the others.
2. `database/migrations/2026_12_10_<NNNNNN>_create_<table>_table.rs`, with a timestamp in your lane's range (below).
3. Its lines in `src/models/mod.rs`: `mod <model>;` and its `pub use`.
4. If the panel shows it: `src/admin/resources/<plural>.rs`, its lines in `src/admin/resources/mod.rs`, one `.resource::<…>()` line at the end of `panel()`'s resources in `src/admin/mod.rs`, and its smoke test at the end of `tests/smoke.rs`.

### A new column

Add a migration in your lane's range that alters the table (`tx.schema().alter("products", |table| …)`), and the field in the model's struct, after its other columns and before its relations. Make the column nullable or give it a default, so the seed, the factories and the other lanes' code keep working unchanged.

### Migration timestamps per lane

Lane L*n* names its migrations `2026_12_10_<n×1000 … n×1000+999>`, zero-padded to six digits: L1 uses `001000`–`001999`, L3 `003000`–`003999`, L12 `012000`–`012999`. Lanes never collide, and every lane's migrations run after Shop's own. A migration may depend only on Shop's tables and your own lane's, since another lane's may not be there.

### Keep Shop working

- `cargo run -- migrate:fresh --seed` still works: a new table needs no seed, and if it gets one, it is a new file in `database/seeders/`, deterministic like the others, called from `database()` with one line.
- `cargo test -p halogen-shop` passes (the panel boots, the smoke tests run), and `cargo clippy -p halogen-shop --all-targets -- -D warnings` is clean.
- Shop's `README.md` describes its domain. Don't patch it from a lane: report what you added, and the integration rewrites the README once for every lane, along with this file.
