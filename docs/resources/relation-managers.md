---
title: Manage related records
description: Show a record's related records in a table on its edit and View pages, and create, attach, detach and edit them in modals there.
type: how-to
related:
  - resources/record-pages
  - resources/nested-resources
  - actions/built-in-actions
  - testing/resources
prerequisites:
  - resources
filament: RelationManager
roadmap: [P9]
---

Work on a record's related records from the record itself: a customer's orders under the customer, or the products a supplier ships under the supplier.

Before you start: the related model has a resource in the panel, since the manager reads and writes through it. Shop's orders have `OrderResource`.

## Generate a manager

```shell
laravel make:halogen-relation-manager Customer orders --generate
```

```text
Created src/admin/relation_managers/orders.rs.
Added OrdersRelationManager to CustomerResource in src/admin/resources/customers.rs.
```

The command reads the `orders` relation of `Customer`, writes `OrdersRelationManager` with a form and a table of `Order` chosen from its columns, as [Create a resource](create-a-resource.md#read-what-it-wrote) describes, and lists it in `CustomerResource`'s `relation_managers`. It takes a `#[has_many]`, `#[has_one]` or `#[belongs_to_many]` relation, and the flags every generator shares.

## Declare the manager

A manager is an `impl` block under `#[halogen::relation_manager]`, with a form and a table of the related model. The resource lists it in `relation_managers`:

```rust,standalone_crate {title="src/admin/relation_managers/orders.rs"}
# use app::*;
use halogen::form::{DateTimePicker, Form, TextInput};
use halogen::relation_manager::RelationManagers;
use halogen::table::{Table, TextColumn};
use halogen::{HasColor, HasOptions, Icon};

use crate::models::{Customer, CustomerPolicy, Order, OrderStatus};

#[halogen::relation_manager(
    relationship = Customer::orders,
    record_title_attribute = Order::number,
    icon = Icon::ShoppingCart
)]
impl OrdersRelationManager {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number).prefix("#").required().max_length(20).unique(),
            TextInput::new(Order::total).prefix("$").required().min_value(0.0),
            TextInput::new(Order::shipping_country).required().max_length(100),
            DateTimePicker::new(Order::placed_at).required(),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            TextColumn::new(Order::number).prefix("#").searchable(),
            TextColumn::new(Order::status)
                .badge()
                .labels(OrderStatus::options())
                .colors(OrderStatus::colors()),
            TextColumn::new(Order::total).money("USD"),
            TextColumn::new(Order::placed_at).date_time().sortable(),
        ))
    }
}

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::name).required().max_length(255),))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name).searchable(),))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<OrdersRelationManager>()
    }
}
# fn main() {}
```

The customer's edit page shows the Orders table under the form, with **New order** above it, and **Edit** and **Delete** on each row. An order created there belongs to the customer: the manager writes `customer_id` itself, whatever the form sends, so the form has no customer field.

`managers.add` compiles only with a manager of the resource's own model. The manager reads through `OrderResource`, so:

- the table lists the customer's orders within that resource's [scope](scoping.md) and policy, and the related policy's `view_any` decides whether the manager shows at all;
- each edit asks `OrderPolicy::update` and each delete `OrderPolicy::delete`;
- in a panel with tenants, the manager lists, offers and creates the tenant's records alone.

The panel fails to boot when the related model has no resource in it.

## Know what each page allows

On the edit page, which the owner's `update` authorizes, a manager writes. On the View page it only shows its records: each row keeps **View** alone, and the header and toolbar are empty. The managers sit in the record's column, edge to edge with the form above them, so a form's [`max_width`](create-and-edit-pages.md#narrow-a-short-form) narrows them too.

## Choose the manager's actions

Three functions list a manager's actions, each typed by the manager:

| Function | Takes | Without it |
|---|---|---|
| `header_actions(actions: HeaderActions<Self>)` | `CreateAction`, `AttachAction`, `AssociateAction` | **New** and the related model's label, as **New order** |
| `record_actions(actions: Actions<Self>)` | `EditAction`, `ViewAction`, `DeleteAction`, `DetachAction`, `DissociateAction`, and your own [actions](../actions/write-an-action.md) | **Edit** and **Delete** |
| `toolbar_actions(actions: BulkActions<Self>)` | `DeleteBulkAction`, `DetachBulkAction`, `DissociateBulkAction`, and your own [bulk actions](../actions/bulk-actions.md) | None |

## Attach and detach records

A `#[belongs_to_many]` relation links existing records through a join table. A supplier ships many products, and a product comes from several suppliers, so the shop keeps its suppliers in a model linked to `Product` through the `product_supplier` table:

```rust,standalone_crate {title="src/models/supplier.rs"}
# use app::*;
use laravel::model::{BelongsToMany, model};
use laravel::time::Timestamp;

use crate::models::Product;

/// A company the shop buys stock from.
#[model]
pub struct Supplier {
    pub id: i64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub products: BelongsToMany<Product>,
}

halogen::columns!(Supplier);
# fn main() {}
```

A supplier's page attaches the products it ships and detaches the ones it stops:

```rust,standalone_crate {title="src/admin/relation_managers/products.rs"}
# use app::*;
# use laravel::auth::policy;
# use laravel::model::{BelongsToMany, model};
# use laravel::time::Timestamp;
# use crate::models::User;
# #[model]
# pub struct Supplier {
#     pub id: i64,
#     pub name: String,
#     pub created_at: Timestamp,
#     pub updated_at: Timestamp,
#     #[belongs_to_many]
#     pub products: BelongsToMany<Product>,
# }
# halogen::columns!(Supplier);
# pub struct SupplierPolicy;
# #[policy]
# impl SupplierPolicy {
#     pub fn view_any(_user: &User) -> bool { true }
#     pub fn create(user: &User) -> bool { user.is_admin() }
#     pub fn update(user: &User, _supplier: &Supplier) -> bool { user.is_admin() }
#     pub fn delete(user: &User, _supplier: &Supplier) -> bool { user.is_admin() }
# }
use halogen::action::{Actions, AttachAction, BulkActions, DetachAction, DetachBulkAction};
use halogen::form::{Form, TextInput};
use halogen::relation_manager::{HeaderActions, RelationManagers};
use halogen::table::{Table, TextColumn};

use crate::models::Product;

#[halogen::relation_manager(
    relationship = Supplier::products,
    record_title_attribute = Product::name
)]
impl ProductsRelationManager {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required().max_length(255),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name).description(Product::sku).searchable(),
            TextColumn::new(Product::stock).numeric(0),
        ))
    }

    /// The team knows a product by its SKU as often as by its name.
    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        actions.add_with::<AttachAction>(|attach| {
            attach.preload().search_columns([Product::sku, Product::name])
        })
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<DetachAction>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<DetachBulkAction>()
    }
}

#[halogen::resource(
    model = Supplier,
    policy = SupplierPolicy,
    record_title_attribute = Supplier::name
)]
impl SupplierResource {
    fn form(form: Form<Supplier>) -> Form<Supplier> {
        form.components((TextInput::new(Supplier::name).required().max_length(255),))
    }

    fn table(table: Table<Supplier>) -> Table<Supplier> {
        table.columns((TextColumn::new(Supplier::name).searchable(),))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<ProductsRelationManager>()
    }
}
# fn main() {}
```

**Attach** opens a picker of the products the user may see, and links the one chosen. **Detach** unlinks a product and leaves it in the catalog. Attach and detach compile for a `#[belongs_to_many]` relation alone. The related policy's `update` must allow every attach and detach of its record, and every record of a bulk detach.

`add_with` shapes a header action's modal and the records its picker offers:

| Method | Does |
|---|---|
| `slide_over()`, `modal_width(Width::Large)` | Opens the modal as a slide-over, or at a width |
| `preload()` | Lists the records as soon as the picker opens, instead of once the user types |
| `search_columns([Product::sku, Product::name])` | Searches these columns, in place of the manager's `record_title_attribute` |
| `options_scope(\|query, user\| ..)` | Narrows what the picker offers, within the related resource's scope |
| `allow_duplicates()` | Lets **Attach** link a record the owner already has, for a join table that holds a pair twice |
| `pick_from_table()` | Picks from the related resource's table in a dialog, with its search, filters and sort |

A long catalog is easier to pick from as a table:

```rust,ignore {title="src/admin/relation_managers/products.rs"}
fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
    actions.add_with::<AttachAction>(|attach| attach.pick_from_table())
}
```

The panel won't boot when `CreateAction` sets one of the picker's options, since it picks no record, nor when an action other than **Attach** allows duplicates.

## Associate and dissociate records

`AssociateAction` and `DissociateAction` write the related record's foreign key instead of a join table, as handing an unassigned record to the owner and taking it back. The manager's `foreign_key` argument names the column, as `foreign_key = Order::customer_id`, and dissociating needs a column that is an `Option`. The related policy's `update` allows each of them.

## Run your own actions in the rows

An action of yours runs in a manager's rows once it implements `Action` for the manager. Shop's **Mark as shipped** works on a customer's page as it does on the orders list:

```rust,standalone_crate {title="src/admin/relation_managers/orders.rs"}
# use app::*;
# use halogen::form::{Form, TextInput};
# use halogen::table::{Table, TextColumn};
use halogen::action::{Actions, DeleteAction, EditAction};
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;

use crate::admin::actions::MarkAsShipped;
use crate::models::{Customer, Order, OrderPolicy, OrderStatus, User};

# #[halogen::relation_manager(relationship = Customer::orders, record_title_attribute = Order::number)]
# impl OrdersRelationManager {
#     fn form(form: Form<Order>) -> Form<Order> {
#         form.components((TextInput::new(Order::number).required(),))
#     }
#     fn table(table: Table<Order>) -> Table<Order> {
#         table.columns((TextColumn::new(Order::number),))
#     }
#     fn record_actions(actions: Actions<Self>) -> Actions<Self> {
#         actions.add::<MarkAsShipped>().add::<EditAction>().add::<DeleteAction>()
#     }
# }
impl Action<OrdersRelationManager> for MarkAsShipped {
    type Input = ();

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition.icon(Icon::Truck)
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::ship(user, order))
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        order
            .update()
            .status(OrderStatus::Shipped)
            .shipped_at(laravel::now())
            .await?;
        Ok(ActionResult::success(format!("Order #{} shipped.", order.number)))
    }
}
# fn main() {}
```

The manager lists it in `record_actions`, as `actions.add::<MarkAsShipped>().add::<EditAction>().add::<DeleteAction>()`. Inside a manager, the action runs on the manager's records alone, under its own `authorize` and the related policy's `update`, and refreshes the manager's table. A bulk action implements `BulkAction` for the manager the same way. `ViewAction` opens a record read-only in a modal of the manager's form.

## Arrange several managers

A record with one manager shows it as a section under the form, and a record with several shows a tab for each, which the URL's `relation` query names. `relation_managers` arranges them:

- `managers.group(RelationGroup::new("Sales").icon(Icon::ShoppingCart).add::<OrdersRelationManager>().add::<ReturnsRelationManager>())` puts several managers in one tab, one under another, each with its heading and badge;
- `managers.combine_with_form_tabs()` makes the record's form, or its infolist on the View page, the first tab, with the managers' tabs beside it;
- `managers.add_with::<OrdersRelationManager>(RelationManager::eager)` sends the manager's table with the page, where a tab's table otherwise loads the first time the tab shows.

## Count records on the tab

`badge(owner)` puts a badge on the manager's tab, and may be `async`. The page loads the badges once it has shown, so a slow count never holds up a visit. `is_visible(owner)` decides from the owner record alone whether it has the manager, so it isn't `async`, and the requests of a hidden manager answer `404`.

```rust,standalone_crate {title="src/admin/relation_managers/orders.rs"}
# use app::*;
# use halogen::form::{Form, TextInput};
# use halogen::table::{Table, TextColumn};
# use crate::models::{Customer, Order};
use halogen::Badge;

# #[halogen::relation_manager(relationship = Customer::orders, record_title_attribute = Order::number)]
# impl OrdersRelationManager {
async fn badge(customer: &Customer) -> laravel::Result<Option<Badge>> {
    let orders = customer.orders().count().await?;
    Ok((orders > 0).then(|| Badge::new(orders)))
}
#     fn form(form: Form<Order>) -> Form<Order> {
#         form.components((TextInput::new(Order::number).required(),))
#     }
#     fn table(table: Table<Order>) -> Table<Order> {
#         table.columns((TextColumn::new(Order::number),))
#     }
# }
# fn main() {}
```

A badge's own query runs as you write it, outside the related resource's scope; the table lists what the scope allows.

## Know what a manager declares

`#[halogen::relation_manager]` requires `relationship`. It also takes:

| Argument | Does |
|---|---|
| `label`, `icon` | The tab's label and icon, from the relation's name unless set |
| `model_label`, `plural_model_label` | The related records' names in buttons and toasts |
| `record_title_attribute` | The column that names a related record, which **Attach** and **Associate** search |
| `foreign_key` | The column that **Associate** and **Dissociate** write |
| `user` | The panel's user model, `crate::models::User` unless set |
| `input`, `version`, `without_version_check`, `without_projection`, `database_transactions` | As on [a resource](resource-attribute.md) |

Its block may declare the functions of a resource that work in a modal on the owner's page: the hooks, the changes to the form's data, the [replaced writes](replacing-writes.md), the toasts, `rules`, `#[filter]` methods, extra inputs and `form_locked`. A `query`, an `infolist`, an export, an import and a `navigation_badge` belong to the related model's resource, and a manager that declares one fails to compile, pointing at that resource. So do `create_page_redirect`, `edit_page_redirect` and the pages' header actions, since a manager has no pages.

## Give a manager a page of its own

`record_sub_navigation` can list a manager as a page under the record, at `/admin/customers/42/orders`, instead of a tab. [Add pages under a record](record-pages.md#show-a-manager-on-its-own-page) covers relation pages. When the related records need full pages of their own, nest their resource under the owner's instead: [Nest a resource under its parent](nested-resources.md).

## See also

- Reference: [Built-in actions](../actions/built-in-actions.md)
- How-to: [Relationship selects](../forms/relationship-select.md)
- How-to: [Replace a write](replacing-writes.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
