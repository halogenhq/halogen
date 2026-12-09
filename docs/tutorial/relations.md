---
title: Add categories, customers and orders
description: Nest Shop's categories in a tree edited in a modal, add customers and their orders, and list the orders by status with their customer.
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

This chapter connects Shop's records. Categories nest under each other and are edited in a modal over their list. Customers arrive, and with them their orders and each order's lines. The orders' list shows each order's customer and how many items it holds, and its tabs split the orders by status, with the pending and processing ones counted. At the end the sidebar has two groups: Sales, with Orders and Customers, and Catalog.

![Shop's orders list: tabs for each status with counts on Pending and Processing, the customer's name over the shipping country, a status badge, the items' count, the total and the time placed](../../art/orders-light.webp)

## Before you start

You finished [Decide who does what](roles.md): the catalog has its products and a plain list of categories, and only an admin changes them.

## Categories nest in a tree

The categories' table has a `parent_id` since [Manage products](products.md), and the seed filed Headphones and Speakers under Audio. A category is two fields and a parent, which needs no page of its own, so the resource becomes `simple`: its list creates and edits categories in a modal. Replace the categories' resource:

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

Open **Categories**. Each row shows its parent, or "Top level", and how many products it holds. **New category** opens the form in a modal, and the address bar reads `/admin/categories?create=1`, so a reload or a shared link opens it again. The **Parent** select shows the categories as a tree. On a category's edit modal, `ignore_record()` leaves out the category itself and every category under it, so Audio can't move under Headphones, and the server refuses such a move however it's sent. The `/admin/categories/create` page answers `404`: a simple resource has none. [Manage records in modals](../resources/simple-resources.md) covers the modal's URLs and saves.

## Customers have a place

A customer buys from the shop, and their orders ship to their country. Create the table:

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

The whole team looks after the customers, and only an admin deletes one:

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

halogen::columns!(Customer);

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

The customers' resource shows each email under its name and counts each customer's orders with `TextColumn::count`, which the list reads in the same query as the customers:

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

## Orders belong to their customer

An order belongs to a customer and holds lines, each a product, a quantity and the price paid for each. Create the two tables, orders first:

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

An order's status is an enum with a color and an icon for each state, which the list's badges and tabs share. Both models go in one file, since a line means nothing without its order:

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

halogen::columns!(Order);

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

halogen::columns!(OrderItem);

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

A product also has the order lines that sold it. Replace the `Product` struct with the following. Keep its enum, policy, factory and `halogen::columns!(Product)` call. Add `HasMany` and `OrderItem` to the existing imports:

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

Export the models from `src/models/mod.rs`: `pub use customer::{Customer, CustomerFactory, CustomerPolicy};` and `pub use order::{Order, OrderFactory, OrderItem, OrderPolicy, OrderStatus};`, each with its `mod` line.

## The shop has six months of sales

Copy Shop's [`database/seeders/sales.rs`](https://github.com/halogenhq/halogen/blob/main/examples/shop/database/seeders/sales.rs): sixty customers who joined over the last year, and 320 orders over the last six months, the newest ones pending and processing. It dates every row at a fixed distance from the moment it runs, through a helper in the seeders' module. Declare it with `mod sales;` and `pub use sales::sales;`, then call it and add the helper:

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

Rebuild the development database with `laravel migrate:fresh --seed`. The seed prints `team`, `catalog`, `sales` and `database`.

:::warning
`migrate:fresh` drops every table. Products, categories and other records you added in earlier chapters are replaced by the seed data.
:::

## The orders list works by status

The orders' resource is where the team spends its day. Its form puts the order beside an aside that keeps the status in view. Its list shows each order's customer through the `customer` relation, with the shipping country under the name, counts the order's items, and splits the orders into a tab per status:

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
                    .icon_using(|order: &Order| Some(order.status.icon()))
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

`Select::relationship(Order::customer_id, Customer::name)` picks the customer by name, searching on the server as the user types. It offers only the customers that the customers' resource lets the user see, and the save refuses a key that isn't among them. `TextColumn::relationship(Order::customer, Customer::name)` reads the name through the relation, and it sorts and searches by it. A tab's `filter` takes the status as a value of `OrderStatus`, so a typo in a status doesn't compile.

Export both resources from `src/admin/resources/mod.rs`. Then give the panel its Sales group and the two resources. Orders are placed and shipped to the minute, so the panel's date pickers leave out the seconds:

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

Reload `/admin`. The sidebar opens with **Sales**, holding Orders and Customers, above **Catalog**:

- **Orders** lists the newest order first. The **Pending** and **Processing** tabs carry their counts, and each tab keeps its place in the URL, as `?tab=pending`. Search `martin` to find Chloé Martin's orders. PostgreSQL, MySQL and MariaDB also find Lucía Martínez's orders because their search ignores accents; SQLite keeps the accented `í` distinct.
- Click **Customer** to sort the orders by their customer's name, through the relation.
- An order's edit page, such as `/admin/orders/10263/edit` for the seed's order 10263, puts the status buttons in an aside beside the order on a wide screen. The **Customer** select searches as you type.
- **Customers** shows how many orders each customer placed.

The tab counts, the items' counts and the customers' names each come from the list's own queries, never one query per row.

## What you built

- A tree of categories, edited in a modal, whose parent select can't put a category under itself.
- Customers, with a count of their orders.
- Orders and their lines, with a customer picked by name and a status enum shared by the badges, the buttons and the tabs.
- Six months of seeded sales.
- A Sales group in the sidebar, and date pickers to the minute across the panel.

## Next

[Ship orders with an action](actions.md) adds the button that the team presses most: Mark as shipped.
