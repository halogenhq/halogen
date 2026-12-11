---
title: Show an order
description: Add a read-only order infolist and an items relation manager, with an item resource and policy.
type: tutorial
related:
  - resources/view-page
  - resources/relation-managers
  - infolists/text-entry
  - tutorial/dashboard
prerequisites:
  - tutorial/actions
---

Add an order View page that presents its customer, status, totals and shipment details. An items relation manager shows each product and its quantity without requiring a separate sidebar workflow.

![Shop's orders list, where each row offers the order's View action.](../../../art/orders-light.webp)

## Before you start

Finish [Ship orders with an action](actions.md). Keep the shipping actions and the current OrderResource form and table.

## An infolist presents the order

Add this infolist hook inside the resource, retaining its existing form, table and action declarations:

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


The entries format values as read-only content. The customer entry uses the typed relation, while the status entry shares enum labels and colours with the list. [Infolists](../infolists/index.md) explains the distinction from an editable form.

## The list links to the View page

Use this complete record-action hook beside the infolist:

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


Open an order's **View** action. Its number, customer, status and dates appear as entries. This resource uses the update policy for viewing; both Shop roles are allowed by that policy.

## Items have a policy and resource

Replace the item model declaration and add its policy and factory, keeping the order and status declarations in their file:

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


Export `OrderItemPolicy` and `OrderItemFactory` alongside `OrderItem`. Write its resource:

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


Declare and export `OrderItemResource`. Its resource supplies related-product choices and item capabilities while staying outside ordinary sidebar navigation. The order relation determines its parent context.

Run `cargo check` after the declarations and exports are present. The item policy allows the team to maintain lines, independently of the admin-only deletion rule for whole orders.

## The record page includes its lines

Declare `pub mod relation_managers;` in the admin module. In `src/admin/relation_managers/mod.rs`, declare `mod items;` and export `ItemsRelationManager` with `pub use items::ItemsRelationManager;`. Write the manager:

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


Use the complete relation-manager hook inside OrderResource:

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


Retain the panel module declarations and register the item resource with the rest of the store:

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


On View, **Items** shows products, quantities and unit prices. On Edit, the manager permits line creation, changes and deletion. A created line belongs to the current order without asking the user to choose another order.

The manager doesn't recalculate the stored order total. This tutorial records the total independently; if you change lines, adjust the order's total explicitly. A production pricing workflow should define its calculation and transactional invariants in application code.

## What you built

- A read-only order infolist.
- A View action on order rows.
- An item policy, factory and resource.
- A scoped items manager on the record pages.

## Next

[Build the shop's dashboard](dashboard.md)
