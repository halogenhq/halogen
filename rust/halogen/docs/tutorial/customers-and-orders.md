# Customers and Orders

Give the team a list of orders to work through and a page for each order.

## Introduction

In the [last chapter](catalog.md) you gave Shop its catalog. In this one you add what Sam works with all day: the customers, their orders and what to pack for each one.

![The orders list of Shop, with customers, items, totals and a tab for each status.](../../art/orders-light.webp)

## Customers

### Creating the model

Create a migration for the customers:

```sh
laravel make:migration create_customers_table
```

Each customer needs a unique email. The phone number is optional:

```rs title="database/migrations/0001_01_01_000003_create_customers_table.rs"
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
```

Then add the model, its policy and its factory. Both roles may edit a customer, and only an admin may delete one:

```rs title="src/models/customer.rs"
use laravel::auth::{Access, policy};
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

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
        if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin deletes a customer.")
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
```

Declare `mod customer;` in `src/models/mod.rs` and export its three types. Then run the migration:

```sh
laravel migrate
```

### Creating the resource

The list shows the email under the name, which helps when two customers have the same name:

```rs title="src/admin/resources/customers.rs"
use halogen::Icon;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::admin::Department;
use crate::models::{Customer, CustomerPolicy};

/// The people who buy from the shop and their contact details.
#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    navigation_icon = Icon::Users,
    navigation_group = Department::Sales,
    navigation_sort = 2,
    record_title_attribute = Customer::name
)]
impl halogen::ResourceHooks for CustomerResource {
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
            TextColumn::new(Customer::created_at)
                .label("Customer since")
                .date()
                .sortable(),
        ))
    }
}
```

Declare `mod customers;` in `src/admin/resources/mod.rs` and export `CustomerResource`. Then add a **Sales** group to the panel and register the resource:

```rs title="src/admin/mod.rs"
use halogen::form::FormDefaults;
use halogen::{Icon, NavigationGroup, Panel};
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

/// A group of the sidebar, which each resource joins by value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
pub enum Department {
    Sales,
    Catalog,
}

/// The shop's panel at `/admin`, where the team ships the orders and keeps the
/// catalog.
pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .brand_logo("/logo.svg")
        .dark_mode_brand_logo("/logo-dark.svg")
        .brand_logo_height("1.75rem")
        .favicon("/favicon.svg")
        .navigation_groups([
            NavigationGroup::new(Department::Sales).icon(Icon::ShoppingCart),
            NavigationGroup::new(Department::Catalog).icon(Icon::Store),
        ])
        // Orders are placed and shipped to the minute.
        .form_defaults(FormDefaults::new().without_seconds())
        .dashboard::<dashboard::ShopDashboard>()
        .resource::<resources::CustomerResource>()
        .resource::<resources::ProductResource>()
        .resource::<resources::CategoryResource>()
}
```

The panel also turns off the seconds in every date and time field. You will use one for the orders.

Sign in as Sam, open **Customers** and add one. Try to add another with the same email, and the form tells you that it is taken.

## Orders

An order belongs to a customer and has a line for each product they bought. Each line keeps the price that the customer paid, so a later price change doesn't touch old orders.

### Creating the tables

Create both migrations, the orders first:

```sh
laravel make:migration create_orders_table
laravel make:migration create_order_items_table
```

This is the orders table:

```rs title="database/migrations/0001_01_01_000006_create_orders_table.rs"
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
```

And this one holds the lines:

```rs title="database/migrations/0001_01_01_000007_create_order_items_table.rs"
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("order_items", |table| {
            table.id();
            table.foreign_id("order_id").constrained().cascade_on_delete();
            table.foreign_id("product_id").constrained();
            table.integer("quantity");
            table.decimal("unit_price", 10, 2);
            table.timestamps();
        })
        .await
}
```

### Writing the models

An order goes through five statuses. It is open while it is pending or processing, and you will use `is_open` in the next chapter to decide what may ship:

```rs title="src/models/order.rs"
use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::models::{Customer, Product, User};

/// Where an order is on its way to the customer. Its label, color and icon are the
/// same in the list's tabs and badges, the form's buttons and the dashboard.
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
        if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin deletes an order.")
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
```

Declare `mod order;` in `src/models/mod.rs` and export `Order`, `OrderItem`, `OrderStatus`, `OrderPolicy` and `OrderFactory`.

The customer needs to know its orders, so that the list can count them. Replace the customer file with this one, which adds the relationship:

```rs title="src/models/customer.rs"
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
        if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin deletes a customer.")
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
```

Do the same for the product. Replace only the struct, and keep the enum, the policy and the factory in the file. Import `HasMany` from `laravel::model` and `OrderItem` from `crate::models`:

```rs title="src/models/product.rs"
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
```

### Filling the store with sales

Copy [sales.rs](https://github.com/halogenhq/halogen/blob/main/rust/examples/shop/database/seeders/sales.rs) to `database/seeders/`. It creates 60 customers and 320 orders. Add `mod sales;` and `pub use sales::sales;` to the seeders module, and replace the default seeder. The `ago` function goes beside it:

```rs title="database/seeders/mod.rs"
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
```

Create everything again. This drops every table, so check that `DATABASE_URL` still points to your tutorial database. The customers you added by hand are deleted too:

```sh
laravel migrate:fresh --seed
```

### Creating the order resource

Sam works through the orders by status, so the list has a [tab](../tables/tabs-and-saved-views.md) for each one. The first tabs also count how many orders wait:

```rs title="src/admin/resources/orders.rs" preview="An orders list with a tab for each status, customers with the country the order ships to, items, totals and dates."
use halogen::form::{
    ContainerSize, DateTimePicker, Flex, Form, Section, Select, TextInput, Textarea,
    ToggleButtons,
};
use halogen::table::{SortDirection, Tab, Table, TextColumn};
use halogen::{Color, Icon};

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
impl halogen::ResourceHooks for OrderResource {
    /// The order beside an aside that keeps where it is on its way in view.
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([Flex::new().from(ContainerSize::Xl3).schema((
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
                    .enum_options()
                    .enum_colors()
                    .enum_icons()
                    .default(OrderStatus::Pending)
                    .columns(1),
                DateTimePicker::new(Order::shipped_at),
            )),
        ))])
    }

    /// The team works through the orders by status, from the tabs, and finds one by
    /// its number or its customer's name.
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
                    .enum_labels()
                    .enum_colors()
                    .enum_icons()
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
```

In the form, a [relationship select](../forms/relationship-select.md) finds a customer by name and saves its ID. In the list, **Items** counts the lines of an order and not the units. One line with three pairs of headphones counts as one.

Next, show how many orders each customer has placed:

```rs title="src/admin/resources/customers.rs" preview="A customer list with the country, a count of the orders and the date each customer joined."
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
impl halogen::ResourceHooks for CustomerResource {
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
```

Declare `mod orders;` in `src/admin/resources/mod.rs`, export `OrderResource` and register it in the panel:

```rs title="src/admin/mod.rs"
use halogen::form::FormDefaults;
use halogen::{Icon, NavigationGroup, Panel};
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

/// A group of the sidebar, which each resource joins by value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
pub enum Department {
    Sales,
    Catalog,
}

/// The shop's panel at `/admin`, where the team ships the orders and keeps the
/// catalog.
pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .brand_logo("/logo.svg")
        .dark_mode_brand_logo("/logo-dark.svg")
        .brand_logo_height("1.75rem")
        .favicon("/favicon.svg")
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
```

Open **Orders** and choose **Pending**. The tab is part of the address, so Sam may bookmark it. Go back to **All** and search for `10320`, or for the name of a customer.

## The order page

So far, the list only offers Edit. Sam mostly reads an order, so in this section you add a page that shows the order and what to pack.

### Showing the order

Every order already has a View page, which shows its form without letting anyone type. Whoever may edit an order may open it, unless you add a `view` rule to the policy. An [infolist](../infolists/index.md) lets you choose what the page shows instead:

```rs title="src/admin/resources/orders.rs" preview="An order page with the number, customer, total and notes, with a pending status that is not shipped."
/// The View page reads the order as the form lays it out, beside where it is on
/// its way, with what the customer ordered under it.
fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components([Flex::new().from(ContainerSize::Xl3).schema((
        Section::new("Order").columns(2).schema((
            TextEntry::new(Order::number).prefix("#"),
            TextEntry::relationship(Order::customer, Customer::name)
                .label("Customer"),
            TextEntry::new(Order::total).money("USD"),
            TextEntry::new(Order::shipping_country),
            TextEntry::new(Order::placed_at).label("Placed").date_time(),
            TextEntry::new(Order::notes)
                .placeholder("No notes")
                .column_span_full(),
        )),
        Section::new("Status").without_grow().schema((
            TextEntry::new(Order::status)
                .badge()
                .enum_labels()
                .enum_colors(),
            TextEntry::new(Order::shipped_at)
                .label("Shipped")
                .since()
                .placeholder("Not shipped"),
        )),
    ))])
}
```

Add the method to `OrderResource`, and import `Infolist` and `TextEntry` from `halogen::entries`.

Then add **View** to the menu of each row:

```rs title="src/admin/resources/orders.rs"
fn record_actions(actions: Actions<Self>) -> Actions<Self> {
    actions.group(
        ActionGroup::new()
            .add::<ViewAction>()
            .add::<EditAction>()
            .add::<DeleteAction>(),
    )
}
```

Import `Actions`, `ActionGroup`, `ViewAction`, `EditAction` and `DeleteAction` from `halogen::action`.

### Showing the items

The items of an order are records too, so they need a policy and a resource. Sam may remove a line even though he can't delete the order:

```rs title="src/models/order.rs"
use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::{Order, Product, User};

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

/// The whole team keeps an order's lines, as it keeps the order.
pub struct OrderItemPolicy;

#[policy]
impl OrderItemPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _item: &OrderItem) -> bool {
        true
    }

    pub fn delete(_user: &User, _item: &OrderItem) -> bool {
        true
    }
}

#[factory(OrderItem)]
pub struct OrderItemFactory;

/// One unit of a product, at its price, on a pending order.
impl OrderItemFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<OrderItem> {
        create!(OrderItem {
            order: Order::factory(),
            product: Product::factory(),
            quantity: 1,
            unit_price: fake.decimal(5..=500, 2),
        })
    }
}
```

The model is already in the file, so add only the policy and the factory. Export both from `src/models/mod.rs`.

Nobody looks for an item outside its order, so `navigation = false` keeps this resource out of the sidebar:

```rs title="src/admin/resources/order_items.rs"
use halogen::form::{Form, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderItem, OrderItemPolicy, Product};

/// The orders' lines, which the team reads and changes on each order's pages, through its
/// items manager. The sidebar has no item for them, since a line means little apart from
/// its order.
#[halogen::resource(model = OrderItem, policy = OrderItemPolicy, navigation = false)]
impl halogen::ResourceHooks for OrderItemResource {
    fn form(form: Form<OrderItem>) -> Form<OrderItem> {
        form.components((
            Select::relationship(OrderItem::order_id, Order::number)
                .label("Order")
                .searchable()
                .required(),
            Select::relationship(OrderItem::product_id, Product::name)
                .label("Product")
                .searchable()
                .required(),
            TextInput::new(OrderItem::quantity)
                .required()
                .min_value(1)
                .default(1),
            TextInput::new(OrderItem::unit_price)
                .prefix("$")
                .required()
                .min_value(0.0),
        ))
    }

    fn table(table: Table<OrderItem>) -> Table<OrderItem> {
        table.columns((
            TextColumn::relationship(OrderItem::order, Order::number)
                .label("Order")
                .prefix("#"),
            TextColumn::relationship(OrderItem::product, Product::name).label("Product"),
            TextColumn::new(OrderItem::quantity).numeric(0),
            TextColumn::new(OrderItem::unit_price).money("USD"),
        ))
    }
}
```

A [relation manager](../resources/managing-relationships.md) shows the items of one order under its page:

```rs title="src/admin/relation_managers/items.rs"
use halogen::Icon;
use halogen::form::{Form, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderItem, Product};

/// What a customer ordered, under the order: the team reads the lines on the order's View
/// page, and adds, changes or removes one on its edit page when the customer calls.
#[halogen::relation_manager(relationship = Order::items, title = "Items", icon = Icon::Package)]
impl halogen::RelationManagerHooks for ItemsRelationManager {
    fn form(form: Form<OrderItem>) -> Form<OrderItem> {
        form.components((
            Select::relationship(OrderItem::product_id, Product::name)
                .label("Product")
                .searchable()
                .required(),
            TextInput::new(OrderItem::quantity)
                .required()
                .min_value(1)
                .default(1),
            TextInput::new(OrderItem::unit_price)
                .prefix("$")
                .required()
                .min_value(0.0),
        ))
    }

    fn table(table: Table<OrderItem>) -> Table<OrderItem> {
        table.columns((
            TextColumn::relationship(OrderItem::product, Product::name).label("Product"),
            TextColumn::new(OrderItem::quantity).numeric(0),
            TextColumn::new(OrderItem::unit_price).money("USD"),
        ))
    }
}
```

Declare `mod items;` and `pub use items::ItemsRelationManager;` in `src/admin/relation_managers/mod.rs`. Add `pub mod relation_managers;` to `src/admin/mod.rs`. In `src/admin/resources/mod.rs`, declare `mod order_items;` and export `OrderItemResource`.

Then add the `relation_managers` method to your order resource. This sample leaves out the rest of the resource, so keep your own form, table and infolist:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{Form, TextInput};
use halogen::relation_manager::RelationManagers;
use halogen::table::{Table, TextColumn};

use crate::admin::relation_managers::ItemsRelationManager;
use crate::models::{Order, OrderPolicy};

#[halogen::resource(model = Order, policy = OrderPolicy, record_title_attribute = Order::number)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::number).required()])
    }
    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number)])
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<ItemsRelationManager>()
    }
}
```

Finally, register the items in the panel:

```rs title="src/admin/mod.rs"
use halogen::form::FormDefaults;
use halogen::{Icon, NavigationGroup, Panel};
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

/// A group of the sidebar, which each resource joins by value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
pub enum Department {
    Sales,
    Catalog,
}

/// The shop's panel at `/admin`, where the team ships the orders and keeps the
/// catalog.
pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .brand_logo("/logo.svg")
        .dark_mode_brand_logo("/logo-dark.svg")
        .brand_logo_height("1.75rem")
        .favicon("/favicon.svg")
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
        .resource::<resources::OrderItemResource>()
}
```

Open a pending order. You see **Not shipped** beside it and its lines under **Items**.

### Keeping the total up to date

Shop stores the total of an order in its own column. When Sam adds a line, the total has to follow. First, write a function that adds up the items:

```rs title="src/admin/relation_managers/items.rs"
pub async fn update_total(item: &OrderItem) -> laravel::Result<()> {
    let mut order = Order::find_or_fail(item.order_id).await?;
    let total = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .get()
        .await?
        .iter()
        .fold(Decimal::from(0), |total, item| {
            total + &item.unit_price * Decimal::from(item.quantity)
        });
    order.update().total(total).await?;

    Ok(())
}
```

Import `Decimal` from `laravel::numeric` for the sum, and `User` from `crate::models` for the next step.

Then call it from the [hooks](../resources/lifecycle-hooks.md) of the relation manager. They run after an item is stored or deleted, so the sum includes the change:

```rs title="src/admin/relation_managers/items.rs"
async fn after_create(
    item: &OrderItem,
    _input: &(),
    _user: &User,
) -> laravel::Result<()> {
    update_total(item).await
}

async fn after_save(
    item: &OrderItem,
    _input: &(),
    _user: &User,
) -> laravel::Result<()> {
    update_total(item).await
}

async fn after_delete(item: &OrderItem, _user: &User) -> laravel::Result<()> {
    update_total(item).await
}
```

The items also have [a resource of their own](#showing-the-items). It isn't in the sidebar, but its pages answer at `/admin/order-items`, and it runs its own hooks. Export `update_total` from `src/admin/relation_managers/mod.rs`, and add the same three hooks to `OrderItemResource`.

An item that moves to another order would leave the first one with an old total. An item never moves in Shop, so disable the order on the Edit page:

```rs title="src/admin/resources/order_items.rs"
Select::relationship(OrderItem::order_id, Order::number)
    .label("Order")
    .searchable()
    .required()
    .disabled_on(Operation::Edit),
```

Choose **Edit** on an order, add a line and open the order again. The total includes it.

Your team can still type another total in the form. To prevent this, [disable the field on the Edit page](../forms/fields.md#preventing-changes).

## Next steps

Sam can find every order and see what to pack. Next, give him [a button to ship them](actions-and-dashboard.md).
