---
title: Add categories, customers and orders
description: Connect categories, customers and orders with relationship selects, related columns, counts and order status tabs.
type: tutorial
related:
  - forms/relationship-select
  - tables/relationship-columns
  - resources/simple-resources
  - tables/tabs
  - tutorial/actions
prerequisites:
  - tutorial/roles
---

Connect the catalog to customers and their orders. Categories gain a parent select and modal forms. The orders list shows customer names, item counts and status tabs, and the sidebar groups the sales resources above the catalog.

![Orders grouped by status tabs, with customer names, item counts and totals](../../../art/orders-light.webp)

## Before you start

Finish [Decide who does what](roles.md), which ends with a catalog that staff can read and admins can change.

## Categories have a parent select and modal forms

Keep the category model and table from [Manage products](products.md), and replace its resource with this simple resource:

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
# use app::*;
use halogen::Icon;
use halogen::form::{Derive, Form, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::admin::Department;
use crate::models::{Category, CategoryPolicy};

/// The catalog's shelves, in a tree. A category is a few fields, so the list creates and
/// edits them in its modal, with no page of their own.
#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    simple, // [!code ++]
    navigation_icon = Icon::FolderTree,
    navigation_group = Department::Catalog,
    navigation_sort = 2,
    record_title_attribute = Category::name
)]
impl CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required().max_length(255),
            TextInput::new(Category::slug)
                .derive_from(Category::name, Derive::Slug)
                .required()
                .max_length(255)
                .unique(),
            Select::tree(
                Category::parent_id,
                Category::name,
                Category::parent_id,
            ) // [!code ++]
                .label("Parent") // [!code ++]
                .ignore_record(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((
            TextColumn::new(Category::name).sortable().searchable(),
            TextColumn::relationship(Category::parent, Category::name)
                .label("Parent")
                .placeholder("Top level"),
            TextColumn::count(Category::products)
                .label("Products")
                .sortable(),
        ))
    }
}
# fn main() {}
```

Open **Categories** and choose **New category**. The form opens over the list at `/admin/categories?create=1`. Each row shows its parent, or “Top level”, and its product count. In an edit modal, **Parent** leaves out the current category and its descendants, and the server refuses a parent that would make a cycle. [Manage records in modals](../resources/simple-resources.md) covers these URLs and saves.

## Customers have a model and a resource

Add `Sales` before `Catalog` in the `Department` enum of `src/admin/mod.rs`. Create the customers migration, then its model and resource:

```rust,standalone_crate {title="database/migrations/0001_01_01_000003_create_customers_table.rs"}
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("customers", |table| {
            table.id();
            table.string("name");
            table.string("email").unique();
            table.string("phone").length(32).nullable();
            table.string("country").length(100);
            table.timestamps();

            // The list's sort by name, and the dashboard's new customers.
            table.index(["name"]);
            table.index(["created_at"]);
        })
        .await
}
# fn main() {}
```

```rust,standalone_crate {title="src/models/customer.rs"}
# use app::*;
use laravel::auth::{Access, policy};
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Order, User};

/// Someone who buys from the shop.
#[model]
pub struct Customer {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    pub country: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub orders: HasMany<Order>,
}

/// The whole team looks after the customers, and only an admin deletes one.
pub struct CustomerPolicy;

#[policy]
impl CustomerPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _customer: &Customer) -> bool {
        true
    }

    pub fn delete(user: &User, _customer: &Customer) -> Access {
        match user.is_admin() {
            true => Access::allow(),
            false => Access::deny("Only an admin deletes a customer."),
        }
    }
}

#[factory(Customer)]
pub struct CustomerFactory;

impl CustomerFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Customer> {
        create!(Customer {
            name: fake.name(),
            email: fake.unique().email(),
            country: "United States",
        })
    }
}
# fn main() {}
```

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::Icon;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::admin::Department;
use crate::models::{Customer, CustomerPolicy};

/// The people who buy from the shop, with how many orders each has placed.
#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    navigation_icon = Icon::Users,
    navigation_group = Department::Sales,
    navigation_sort = 2,
    record_title_attribute = Customer::name
)]
impl CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
            TextInput::new(Customer::phone).tel().max_length(32),
            TextInput::new(Customer::country).required().max_length(100),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            TextColumn::new(Customer::name)
                .description(Customer::email)
                .sortable()
                .searchable(),
            TextColumn::new(Customer::country).sortable(),
            TextColumn::count(Customer::orders)
                .label("Orders")
                .sortable(),
            TextColumn::new(Customer::created_at)
                .label("Customer since")
                .date()
                .sortable(),
        ))
    }
}
# fn main() {}
```

Declare `mod customer;` in `src/models/mod.rs` and export `Customer`, `CustomerFactory` and `CustomerPolicy`. The customer model refers to `Order`, which the next step adds. Once the resources below are registered, open **Customers**: the list shows each customer's email, country and order count.

## Orders connect customers to products

Create the orders and order-items migrations, in that order:

```rust,standalone_crate {title="database/migrations/0001_01_01_000006_create_orders_table.rs"}
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.id();
            table.foreign_id("customer_id").constrained();
            table.string("number").length(20).unique();
            table.string("status").default("pending");
            table.decimal("total", 10, 2);
            table.string("shipping_country").length(100);
            table.text("notes").nullable();
            table.timestamp("placed_at");
            table.timestamp("shipped_at").nullable();
            table.timestamps();

            // The list, newest first on each status's tab, and the dashboard's days.
            table.index(["placed_at"]);
            table.index(["status", "placed_at"]);
        })
        .await
}
# fn main() {}
```

```rust,standalone_crate {title="database/migrations/0001_01_01_000007_create_order_items_table.rs"}
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("order_items", |table| {
            table.id();
            table
                .foreign_id("order_id")
                .constrained()
                .cascade_on_delete();
            table.foreign_id("product_id").constrained();
            table.integer("quantity");
            table.decimal("unit_price", 10, 2);
            table.timestamps();
        })
        .await
}
# fn main() {}
```

Write both models in `src/models/order.rs`:

```rust,standalone_crate {title="src/models/order.rs"}
# use app::*;
use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::models::{Customer, Product, User};

/// Where an order is on its way to the customer. Its label, color and icon are the same
/// in the list's tabs and badges, the form's buttons and the dashboard.
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    laravel::Enum,
    halogen::HasLabel,
    halogen::HasColor,
    halogen::HasIcon,
    halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    /// Placed, and waiting for its payment to clear.
    #[color(Warning)]
    #[icon(Clock)]
    Pending,
    /// Paid, and being packed.
    #[color(Info)]
    #[icon(Package)]
    Processing,
    #[color(Primary)]
    #[icon(Truck)]
    Shipped,
    #[color(Success)]
    #[icon(PackageCheck)]
    Delivered,
    #[color(Danger)]
    #[icon(CircleX)]
    Cancelled,
}

impl OrderStatus {
    /// Whether the order still waits to leave the warehouse.
    pub fn is_open(self) -> bool {
        matches!(self, OrderStatus::Pending | OrderStatus::Processing)
    }
}

/// A customer's order, found by its number in URLs, as in `/admin/orders/10263/edit`.
#[model(route_key = "number")]
pub struct Order {
    pub id: i64,
    pub customer_id: i64,
    pub number: String,
    #[default]
    pub status: OrderStatus,
    /// What the customer paid, shipping included.
    pub total: Decimal,
    /// The country the order ships to.
    pub shipping_country: String,
    pub notes: Option<String>,
    pub placed_at: Timestamp,
    pub shipped_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub customer: BelongsTo<Customer>,
    #[has_many]
    pub items: HasMany<OrderItem>,
}

/// A line of an order: a product, how many of it, and the price the customer paid for
/// each.
#[model]
pub struct OrderItem {
    pub id: i64,
    pub order_id: i64,
    pub product_id: i64,
    pub quantity: i32,
    pub unit_price: Decimal,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub order: BelongsTo<Order>,
    #[belongs_to]
    pub product: BelongsTo<Product>,
}

/// The whole team takes and ships orders, and only an admin deletes one.
pub struct OrderPolicy;

#[policy]
impl OrderPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _order: &Order) -> bool {
        true
    }

    pub fn delete(user: &User, _order: &Order) -> Access {
        match user.is_admin() {
            true => Access::allow(),
            false => Access::deny("Only an admin deletes an order."),
        }
    }
}

#[factory(Order)]
pub struct OrderFactory;

/// A pending order, placed in the last month.
impl OrderFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Order> {
        create!(Order {
            customer: Customer::factory(),
            number: fake.unique().number(10_000..=99_999).to_string(),
            total: fake.decimal(10..=900, 2),
            shipping_country: fake.country(),
            placed_at: fake.past(30.days()),
        })
    }
}
# fn main() {}
```

Keep the product's enum, policy and factory. Replace its model declaration with this one, which adds the `HasMany` and `OrderItem` imports:

```rust,standalone_crate {title="src/models/product.rs"}
# use app::*;
use laravel::db::Json;
use laravel::model::{BelongsTo, HasMany, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

# use crate::models::ProductStatus;
use crate::models::{Category, OrderItem};

/// Something the shop sells, found by its slug in URLs, as in
/// `/admin/products/aria-headphones/edit`.
#[model(route_key = "slug")]
pub struct Product {
    pub id: i64,
    pub category_id: i64,
    pub name: String,
    pub slug: String,
    /// The stock-keeping unit that the warehouse labels the product with.
    pub sku: String,
    /// The store page's description, as HTML.
    pub description: Option<String>,
    pub price: Decimal,
    /// The units on the shelf.
    #[default]
    pub stock: i32,
    #[default]
    pub status: ProductStatus,
    /// Shown on the store's home page.
    #[default]
    pub featured: bool,
    /// The paths of the product's photos on the `public` disk, the first of them its
    /// cover.
    pub images: Option<Json<Vec<String>>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub category: BelongsTo<Category>,
    #[has_many]
    pub order_items: HasMany<OrderItem>,
}
# fn main() {}
```

Declare `mod order;` in `src/models/mod.rs` and export `Order`, `OrderFactory`, `OrderItem`, `OrderPolicy` and `OrderStatus`. Run `cargo check`: the customer, order, item and product relations compile together, and each relation, such as `Order::customer` or `Order::items`, is ready for the resources' selects and columns.

## The database contains customers and sales

Copy Shop's sales seeder, [`database/seeders/sales.rs`](https://github.com/halogenhq/halogen/blob/main/rust/examples/shop/database/seeders/sales.rs), into your application. Declare `mod sales;` and `pub use sales::sales;` in the seeders module, then add its call and the time helper it uses:

```rust,standalone_crate {title="database/seeders/mod.rs"}
# use app::seeders::{catalog, sales, team};
use laravel::db::seeder;
use laravel::time::{Timestamp, ToSpan};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    team().await?;
    catalog().await?;
    sales().await?;

    Ok(())
}

/// The moment that many minutes before the seed runs.
fn ago(minutes: i64) -> Timestamp {
    (laravel::now() - minutes.minutes()).into()
}
# fn main() {}
```

:::warning
`laravel migrate:fresh --seed` drops every table. Use the development database; the seed replaces any records you added in earlier chapters.
:::

Run `laravel migrate:fresh --seed`. The sales seeder creates sixty customers and 320 orders dated across six months, with order items that refer to the catalog's products.

## The orders list separates work by status

Write the orders resource:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{
    ContainerSize, DateTimePicker, Flex, Form, Section, Select, TextInput, Textarea,
    ToggleButtons,
};
use halogen::table::{SortDirection, Tab, Table, TextColumn};
use halogen::{Color, HasColor, HasIcon, HasOptions, Icon};

use crate::admin::Department;
use crate::models::{Customer, Order, OrderPolicy, OrderStatus};

/// The customers' orders, newest first, which the team ships from the list.
#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    navigation_icon = Icon::ShoppingCart,
    navigation_group = Department::Sales,
    navigation_sort = 1,
    record_title_attribute = Order::number
)]
impl OrderResource {
    /// The order beside an aside that keeps where it is on its way in view.
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((Flex::new().from(ContainerSize::Xl3).schema((
            Section::new("Order").columns(2).schema((
                TextInput::new(Order::number)
                    .prefix("#")
                    .required()
                    .max_length(20)
                    .unique(),
                Select::relationship(Order::customer_id, Customer::name)
                    .label("Customer")
                    .searchable()
                    .required(),
                TextInput::new(Order::total)
                    .prefix("$")
                    .required()
                    .min_value(0.0),
                TextInput::new(Order::shipping_country)
                    .required()
                    .max_length(100),
                DateTimePicker::new(Order::placed_at).required(),
                Textarea::new(Order::notes).rows(3).column_span_full(),
            )),
            Section::new("Status").without_grow().schema((
                ToggleButtons::new(Order::status)
                    .options(OrderStatus::options())
                    .colors(OrderStatus::colors())
                    .icons(OrderStatus::icons())
                    .default(OrderStatus::Pending)
                    .columns(1),
                DateTimePicker::new(Order::shipped_at),
            )),
        )),))
    }

    /// The team works through the orders by status, from the tabs, and finds one by its
    /// number or its customer's name.
    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((
                TextColumn::new(Order::number)
                    .label("Order")
                    .prefix("#")
                    .sortable()
                    .searchable(),
                TextColumn::relationship(Order::customer, Customer::name)
                    .label("Customer")
                    .description(Order::shipping_country)
                    .sortable()
                    .searchable(),
                TextColumn::new(Order::status)
                    .badge()
                    .labels(OrderStatus::options())
                    .colors(OrderStatus::colors())
                    .icon_with(|order: &Order| Some(order.status.icon()))
                    .sortable(),
                TextColumn::count(Order::items).label("Items"),
                TextColumn::new(Order::total).money("USD").sortable(),
                TextColumn::new(Order::placed_at)
                    .label("Placed")
                    .date_time()
                    .sortable(),
            ))
            .tabs([
                Tab::new("all"),
                Tab::new("pending")
                    .icon(Icon::Clock)
                    .filter(Order::status, OrderStatus::Pending)
                    .badge_count()
                    .badge_color(Color::Warning),
                Tab::new("processing")
                    .icon(Icon::Package)
                    .filter(Order::status, OrderStatus::Processing)
                    .badge_count()
                    .badge_color(Color::Info),
                Tab::new("shipped")
                    .icon(Icon::Truck)
                    .filter(Order::status, OrderStatus::Shipped),
                Tab::new("delivered")
                    .icon(Icon::PackageCheck)
                    .filter(Order::status, OrderStatus::Delivered),
                Tab::new("cancelled")
                    .icon(Icon::CircleX)
                    .filter(Order::status, OrderStatus::Cancelled),
            ])
            .search_placeholder("Search by order number or customer")
            .default_sort(Order::placed_at, SortDirection::Desc)
    }
}
# fn main() {}
```

Declare and export `CustomerResource` and `OrderResource` in `src/admin/resources/mod.rs`. Replace the panel declaration to add **Sales**, register the resources and hide seconds in date-time inputs:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# use app::admin::{dashboard, resources};
use halogen::form::FormDefaults;
use halogen::{Colors, Icon, NavigationGroup, Panel};
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

/// A group of the sidebar, which each resource joins by value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
pub enum Department {
    Sales,
    Catalog,
}

/// The shop's panel at `/admin`, where the team ships the orders and keeps the catalog.
pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .brand_logo("/logo.svg")
        .dark_mode_brand_logo("/logo-dark.svg")
        .brand_logo_height("1.75rem")
        .favicon("/favicon.svg")
        .colors(Colors::new().primary("#3654d5"))
        .navigation_groups([
            NavigationGroup::new(Department::Sales).icon(Icon::ShoppingCart),
            NavigationGroup::new(Department::Catalog).icon(Icon::Store),
        ])
        // Orders are placed and shipped to the minute.
        .form_defaults(FormDefaults::new().without_seconds())
        .dashboard::<dashboard::ShopDashboard>()
        .resource::<resources::OrderResource>()
        .resource::<resources::CustomerResource>()
        .resource::<resources::ProductResource>()
        .resource::<resources::CategoryResource>()
}
# fn main() {}
```

Reload `/admin` and open **Orders**. The newest orders come first. **Pending** and **Processing** show counts, and choosing a tab puts its identifier in the URL, such as `?tab=pending`. Click **Customer** to sort by customer name, then search for `martin` to find the orders of matching customers.

Open an order's edit form. The customer select searches customer names and accepts only a customer that the registered resource permits. On a wide container, the status buttons sit beside the form. The list's customer names and item counts load through related queries, with no query per row.

## What you built

- Category forms in modals, with a parent select that prevents cycles.
- A customer resource with order counts.
- Order and item models connected to customers and products.
- Seed data for the sales workflow.
- An orders resource with customer search and status tabs under **Sales**.

## Next

[Ship orders with an action](actions.md)
