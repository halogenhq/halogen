---
title: Show an order
description: Give Shop's orders a View page that reads each order through an infolist, with the order's items in a relation manager under it.
type: tutorial
related:
  - resources/view-page
  - infolists/index
  - resources/relation-managers
  - infolists/text-entry
  - tutorial/dashboard
prerequisites:
  - tutorial/actions
---

Give each order a View page with its customer, total, status badge and shipping time. Put its items in a table underneath. The team opens the page from the row's menu and chooses **Edit** when something must change.

## Before you start

You finished [Ship orders with an action](actions.md): each open order's row has Mark as shipped, and Edit and Delete in its menu.

## The order reads as a page

Every resource has a View page, at the record's URL without `/edit`, such as `/admin/orders/10263`. Without more code it shows the form's fields read-only. An `infolist` lays the page out with entries instead, each showing a value the way a reader wants it. Add one to the orders' resource:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::form::{Form, TextInput};
# use halogen::table::{Table, TextColumn};
use halogen::entries::{Infolist, TextEntry};
use halogen::form::{ContainerSize, Flex, Section};
use halogen::{HasColor, HasOptions};

use crate::models::{Customer, Order, OrderStatus};
# use crate::models::OrderPolicy;
# #[halogen::resource(model = Order, policy = OrderPolicy, record_title_attribute = Order::number)]
# impl OrderResource {
#     fn form(form: Form<Order>) -> Form<Order> {
#         form.components((TextInput::new(Order::number).required(),))
#     }
#     fn table(table: Table<Order>) -> Table<Order> {
#         table.columns((TextColumn::new(Order::number),))
#     }

    /// The View page reads the order as the form lays it out, beside where it is on its
    /// way, with what the customer ordered under it.
    fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components((Flex::new().from(ContainerSize::Xl3).schema((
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
                    .labels(OrderStatus::options())
                    .colors(OrderStatus::colors()),
                TextEntry::new(Order::shipped_at)
                    .label("Shipped")
                    .since()
                    .placeholder("Not shipped"),
            )),
        )),))
    }
# }
# fn main() {}
```

The layout components are the form's: `Flex`, `Section` and `column_span_full` work in an infolist as they do in a form, so the View page reads with the same shape as the edit page. Each entry takes a typed column, like a field:

- `TextEntry::relationship(Order::customer, Customer::name)` loads the order's customer with the record, through the customers' resource, so a user sees a name only where that resource lets them.
- `money("USD")` formats the total, and `date_time()` and `since()` format the times in the panel's time zone, the second as "3 hours ago".
- `badge()` with the status's labels and colors draws the same badge as the list.
- `placeholder` fills an entry whose value is empty, so a pending order reads "Not shipped".

The page receives the values its entries show, together with the record's key and title. Other order attributes stay on the server.

The row's menu gets View, ahead of Edit, so the team reaches the page from the list:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::form::{Form, TextInput};
# use halogen::table::{Table, TextColumn};
# use crate::models::{Order, OrderPolicy};
use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, ViewAction};

use crate::admin::actions::MarkAsShipped;
# mod admin {
#     pub mod actions {
#         use halogen::{Action, ActionDefinition, ActionResult};
#         use laravel::auth::Access;
#         use crate::OrderResource;
#         use crate::models::{Order, OrderPolicy, User};
#         #[derive(Action)]
#         pub struct MarkAsShipped;
#         impl Action<OrderResource> for MarkAsShipped {
#             type Input = ();
#             fn definition(
#                 definition: ActionDefinition<Order, ()>,
#             ) -> ActionDefinition<Order, ()> {
#                 definition
#             }
#             async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
#                 Ok(OrderPolicy::ship(user, order))
#             }
#             async fn handle(
#                 _order: &mut Order,
#                 _user: &User,
#                 _input: (),
#             ) -> laravel::Result<ActionResult> {
#                 Ok(ActionResult::success("Shipped."))
#             }
#         }
#     }
# }
# #[halogen::resource(model = Order, policy = OrderPolicy, record_title_attribute = Order::number)]
# impl OrderResource {
#     fn form(form: Form<Order>) -> Form<Order> {
#         form.components((TextInput::new(Order::number).required(),))
#     }
#     fn table(table: Table<Order>) -> Table<Order> {
#         table.columns((TextColumn::new(Order::number),))
#     }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<MarkAsShipped>().group(
            ActionGroup::new()
                .add::<ViewAction>() // [!code ++]
                .add::<EditAction>()
                .add::<DeleteAction>(),
        )
    }
# }
# fn main() {}
```

Open an order's menu on the list and choose **View**. The page's heading reads "View 10263", with Orders and the order in its breadcrumbs, and **Edit** in its header. The order's details fill the wide column, and the status badge and the shipping time sit in the aside. The edit page's header links back with **View**.

The orders' policy has no `view` method, so `update` decides who opens the View page; Shop's whole team may. A resource whose readers outnumber its editors sets `view = true` and adds a `view` method to its policy, as [Add a View page](../resources/view-page.md) shows.

## An order's lines have a resource

An order's items are records of their own, in `order_items`. A table of them under the order reads through a resource of the items' model, which decides what each user may see and change of them, as the customers' resource does for the customer select. The items need no place in the sidebar: a line means little apart from its order.

The whole team keeps an order's lines, as it keeps the order. In `src/models/order.rs`, keep the order model, enum, policy and factory. Keep the existing `OrderItem` model too, then add its policy and factory below it. Its imports are already in the file. The smoke tests in [Test the shop](tests.md) use the factory:

```rust,standalone_crate {title="src/models/order.rs"}
# use app::*;
use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

# use crate::models::Order;
use crate::models::{Product, User};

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

/// The whole team keeps an order's lines, as it keeps the order. // [!code ++]
pub struct OrderItemPolicy; // [!code ++]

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
# fn main() {}
```

Export both with the order's models: `pub use order::{Order, OrderFactory, OrderItem, OrderItemFactory, OrderItemPolicy, OrderPolicy, OrderStatus};`. Then write the items' resource, with `navigation = false` to keep it out of the sidebar:

```rust,standalone_crate {title="src/admin/resources/order_items.rs"}
# use app::*;
use halogen::form::{Form, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderItem, OrderItemPolicy, Product};

/// The orders' lines, which the team reads and changes on each order's pages, through its
/// items manager. The sidebar has no item for them, since a line means little apart from
/// its order.
#[halogen::resource(model = OrderItem, policy = OrderItemPolicy, navigation = false)]
impl OrderItemResource {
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
# fn main() {}
```

Export it from `src/admin/resources/mod.rs`, with `mod order_items;` and `pub use order_items::OrderItemResource;`.

## The order shows its items

A relation manager shows a record's related records in a table under the record's View and edit pages. It reads the relation, here `Order::items`, and has a form and a table of its own, over the related model. Create a module for the panel's managers, declared with `pub mod relation_managers;` in `src/admin/mod.rs`, and write the items':

```rust,standalone_crate {title="src/admin/relation_managers/items.rs"}
# use app::*;
use halogen::Icon;
use halogen::form::{Form, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderItem, Product};

/// What a customer ordered, under the order: the team reads the lines on the order's View
/// page, and adds, changes or removes one on its edit page when the customer calls.
#[halogen::relation_manager(
    relationship = Order::items,
    label = "Items",
    icon = Icon::Package
)]
impl ItemsRelationManager {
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
# fn main() {}
```

The manager's form has no order field: a line created there belongs to the order whose page it's on. Export it from `src/admin/relation_managers/mod.rs` with `mod items;` and `pub use items::ItemsRelationManager;`, and give it to the orders' resource:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::form::{Form, TextInput};
# use halogen::table::{Table, TextColumn};
# use crate::models::{Order, OrderPolicy};
use halogen::relation_manager::RelationManagers;

use crate::admin::relation_managers::ItemsRelationManager;
# #[halogen::resource(model = Order, policy = OrderPolicy, record_title_attribute = Order::number)]
# impl OrderResource {
#     fn form(form: Form<Order>) -> Form<Order> {
#         form.components((TextInput::new(Order::number).required(),))
#     }
#     fn table(table: Table<Order>) -> Table<Order> {
#         table.columns((TextColumn::new(Order::number),))
#     }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<ItemsRelationManager>()
    }
# }
# fn main() {}
```

Last, register the items' resource at the end of the panel's resources:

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
        .resource::<resources::OrderItemResource>()
}
# fn main() {}
```

The panel refuses to boot with a manager whose related model has no resource in it, naming the manager, so the order of these steps never leaves a manager reading records unchecked.

Open an order's View page again. Under the order, an **Items** table lists each product with its quantity and unit price. On the View page the table only reads: its header has no button, and each row offers View alone, which opens the line in a modal. Choose **Edit** in the header, and the same table sits under the form with **New** in its header and Edit and Delete on each row. Add a line: the product select searches the catalog as you type, and the line joins the table without leaving the page.

Changing a line doesn't recalculate the order's `total`: this form keeps it as a separate value. When you change quantities or prices, update the total on the order's edit form too.

The sidebar has no item for the items' resource. It answers at `/admin/order-items` all the same, under its policy, for whoever types the address.

## What you built

- An infolist that reads each order on its View page, in the form's layout, with its customer, its money, its status badge and its shipping time.
- View in each order row's menu.
- A policy, a factory and a resource for the orders' lines, out of the sidebar.
- A relation manager that lists an order's items under it: read-only on the View page, editable on the edit page.

## Next

[Build the shop's dashboard](dashboard.md) fills the home page with the month's numbers.
