---
title: Show an order
description: Display order details in an infolist and show its items through a relation manager on View and edit pages.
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

Give the team a page for reading an order's details and the items the customer bought. The row menu opens the View page; its header leads to the edit form, where the same items table allows changes.

## Before you start

Finish [Ship orders with an action](actions.md), ending with shipping actions on rows and selections.

## The View page displays order details

Add the following imports and `infolist` function to `OrderResource`:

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

Open `/admin/orders/10263`. The infolist shows the customer, dollar total, shipping country, placement time and notes beside a status badge and shipment time. A pending order reads “Not shipped”. Only the entries' projected values reach the page; it doesn't receive the complete model.

The orders resource uses `update` to authorize this page, so both team roles can open it. [Add a View page](../resources/view-page.md) covers a separate `view` policy for readers who cannot edit.

## The row menu opens the View page

Replace `record_actions` in the orders resource and add its `ViewAction` import:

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

Open **Orders**, choose a row's menu and press **View**. The heading identifies the order, and **Edit** opens its form. The edit page's **View** button returns to the details.

## Order items have their own resource

In `src/models/order.rs`, retain the order declarations. Keep the existing item model and add its policy and factory as shown below:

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

Export `OrderItemFactory` and `OrderItemPolicy` beside the other order types in `src/models/mod.rs`. The factory supplies the items used in [Test the shop](tests.md). Write the resource:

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

Declare `mod order_items;` and export `OrderItemResource` in `src/admin/resources/mod.rs`. Its `navigation = false` keeps it out of the sidebar. After registration in the next step, `/admin/order-items` still answers under its policy.

## The order displays and edits its items

Declare `pub mod relation_managers;` in `src/admin/mod.rs`, then write the items manager:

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

Declare `mod items;` and export `ItemsRelationManager` in `src/admin/relation_managers/mod.rs`. Add the manager to the orders resource:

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

Register the item resource in the panel:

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

Open an order's View page. The **Items** table lists products, quantities and unit prices. It offers read-only item views in modals. Choose **Edit** in the order header: the manager allows item creation, editing and deletion there. Add a line and check that it appears under this order without selecting an order in the item form.

The manager doesn't recalculate `Order::total`. If you change quantities or prices, adjust the total on the order's form too.

## What you built

- An order infolist with customer details, status and shipment time.
- A **View** action in the row menu.
- An item policy, factory and resource outside the sidebar.
- A relation manager that reads items on View and manages them on edit.

## Next

[Build the shop's dashboard](dashboard.md)
