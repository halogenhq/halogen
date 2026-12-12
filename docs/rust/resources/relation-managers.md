---
title: Manage related records
description: Define owner-scoped related tables, modal forms, relationship actions, join-row columns and manager tabs on resource pages.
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

Place related records beneath their owner, with table controls and modal forms scoped to that relationship.

Start with a [resource](index.md) for both the owner and the related model. The related resource's policy and scope stay the access boundary.

## Generate a related table

```shell
laravel make:halogen-relation-manager Customer orders --generate
```

```text
Created src/admin/relation_managers/orders.rs.
Added OrdersRelationManager to CustomerResource in src/admin/resources/customers.rs.
```

The generator reads `Customer::orders`, writes the manager and registers it on the owner. It supports has-many, has-one and belongs-to-many relations.

## Declare and register the manager

A manager supplies its own form and table over the related model:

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

The Edit page shows **New order**, **Edit** and **Delete**: the create button names the manager's model label. Creation supplies the owner's foreign key on the server. Registration is typed to the owner's model, and a related model without a resource in the panel fails the boot check.

Every write of the manager requires the owner's `update` ability. The View page shows read-only managers, which keep the rows' **View** and leave out the write actions of the header and the toolbar. The form's width also constrains the managers.

## Choose actions

| Function | Builder | Default |
|---|---|---|
| `header_actions` | `HeaderActions<Self>` | Create. |
| `record_actions` | `Actions<Self>` | Edit and delete. |
| `toolbar_actions` | `BulkActions<Self>` | None. |

Header actions create, attach or associate. Rows edit, view, delete, detach, dissociate or run your actions. The toolbar runs bulk actions on the selected rows.

A row's **Delete** deletes through the related resource, as its own list does: into the trash when that resource [soft-deletes](soft-deletes.md) its records, which then leave the manager's table.

## Attach existing records

A many-to-many relation stores links in its join table. The join row's own columns, such as whether a supplier is the preferred one for a product and how many days its deliveries take, live on a `#[join_row]` struct that the relation names as its second type:

```rust,standalone_crate {title="src/models/supplier.rs"}
# use app::*;
use laravel::model::{BelongsToMany, join_row, model};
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
    pub products: BelongsToMany<Product, Supply>,
}

/// The row of `product_supplier` that links a supplier to a product it delivers.
#[join_row(table = "product_supplier")]
pub struct Supply {
    /// Whether the shop orders the product from this supplier first.
    #[default]
    pub preferred: bool,
    /// How many days the supplier's deliveries take.
    pub lead_time_days: Option<i32>,
}
# fn main() {}
```

Configure attach and detach, and show the join row's columns beside the product's own:

```rust,standalone_crate {title="src/admin/relation_managers/products.rs"}
# use app::*;
# use laravel::auth::policy;
# use laravel::model::{BelongsToMany, join_row, model};
# use laravel::time::Timestamp;
# use crate::models::User;
# #[model]
# pub struct Supplier {
#     pub id: i64,
#     pub name: String,
#     pub created_at: Timestamp,
#     pub updated_at: Timestamp,
#     #[belongs_to_many]
#     pub products: BelongsToMany<Product, Supply>,
# }
# #[join_row(table = "product_supplier")]
# pub struct Supply {
#     #[default]
#     pub preferred: bool,
#     pub lead_time_days: Option<i32>,
# }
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
use halogen::table::{IconColumn, Table, TextColumn};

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
            IconColumn::join_row(Supply::preferred).boolean(),
            TextColumn::join_row(Supply::lead_time_days).suffix(" days"),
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

Attach and detach require a belongs-to-many relationship and the related record's `update` ability. Detach removes the link and keeps the record; the bulk detach checks each record.

| Picker method | Behaviour |
|---|---|
| `preload()` | Loads the options when the picker opens. |
| `search_columns` | Searches the given typed columns. |
| `query_with` | Narrows the choices inside the related scope. |
| `allow_duplicates()` | Lets Attach link the same pair again. |
| `pick_from_table()` | Picks from the related resource's table, with its controls. |
| `slide_over()`, `modal_width` | Changes the presentation. |

Use a table picker when choosing needs filters or sorting:

```rust,ignore {title="src/admin/relation_managers/products.rs"}
fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
    actions.add_with::<AttachAction>(|attach| attach.pick_from_table())
}
```

Picker options on Create, and duplicate-link options on an action other than Attach, fail the boot check.

## Show the join row's columns

`TextColumn::join_row` and `IconColumn::join_row` take a column of the relation's join row, such as `Supply::lead_time_days`, and keep the formatting of their kind: `boolean()`, `date()`, `suffix` and the rest. The manager reads each page's join rows with one more query, and each record carries the column under its name. Attach's modal and the rows' Edit set the join row's columns through a form over the join row, and a record attached without one takes the columns' defaults.

A join-row column can't sort or search the table. The boot check fails when the relation has no join row of the column's type, when the related model has a column of the same name, and when a resource's own table shows a join-row column, since only a manager reads the row that links a record to its owner.

## Associate through a foreign key

`AssociateAction` and `DissociateAction` use the declared `foreign_key`, such as `Order::customer_id`. Dissociation needs an optional column. Both require the related resource's `update` ability.

## Run application actions

Implement an action for the manager type:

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

Register it in `record_actions`. The record must belong to the owner, and both the action's `authorize` and the related resource's `update` ability must allow it. Bulk actions take the manager's type too. A run refreshes the related table. A [queued action](../actions/queued-actions.md) in the rows or the toolbar runs in the manager's own jobs, which bind the manager to its owner again before each run.

## Undo from the toast

A run in a manager offers what a run on the related resource's own list offers, through that resource and under its slug:

- An [undoable](../actions/undo.md) action's toast offers **Undo**, which puts back the fields of the related resource's form that the run changed, for the user who ran it, with the version check of that resource's edit page.
- A delete on a related resource that soft-deletes its records offers **Restore** under its toast, under the policy's `restore`.

The write events of the run carry the related resource's slug and its form's changes, so an activity log or a listener reads a manager's run as it reads one from the related list. A related resource nested under another resource offers neither, since the undo's URL would name it without its parent record.

## Arrange and count managers

One manager appears as a section; several become tabs, which the URL's `relation` query selects. `RelationGroup` collects managers into one tab. `combine_with_form_tabs()` places the record's content first. An eager registration loads a manager's rows with the page; other managers load when they show.

Return a badge and control tab visibility:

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

A badge may load asynchronously. Visibility is synchronous, and a hidden manager's endpoints answer `404`. Scope your badge's query yourself.

## Choose declarations and placement

The attribute's arguments cover `relationship`, the labels, the icon, the title attribute, the foreign key, the user, the input, the version, the projection and the transactions. A manager accepts rules, mutations, hooks, locks, notifications and replaced writes. Infolists, query scopes, navigation and the global search belong to the related resource, and a manager has no page redirect hooks.

Use a [relation page](record-pages.md) for a related list of its own, or a [nested resource](nested-resources.md) when the children need full pages. Register a manager as a tab or as a relation page, never both.

## See also

- Reference: [Built-in actions](../actions/built-in-actions.md)
- How-to: [Let users undo](../actions/undo.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
