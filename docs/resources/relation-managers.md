---
title: Manage related records
description: Define owner-scoped related tables, modal forms, relationship actions and manager tabs on resource pages.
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

Read and edit related records from their owner's page, such as orders beneath a customer.

Before you start: register a resource for the related model. Its scope and policy guard the manager's records.

## Generate a manager

```shell
laravel make:halogen-relation-manager Customer orders --generate
```

```text
Created src/admin/relation_managers/orders.rs.
Added OrdersRelationManager to CustomerResource in src/admin/resources/customers.rs.
```

The command reads `Customer::orders`, creates the manager and adds it to the customer resource. It chooses components from the related model as described in [Create a resource](create-a-resource.md#read-what-it-wrote). Supported relations are has-many, has-one and belongs-to-many.

## Declare the manager

A `#[halogen::relation_manager]` block defines a form and table for the related model. Register it on the owner resource:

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

The customer Edit page shows an Orders table with **New order**, **Edit** and **Delete**. Creating through it supplies `customer_id` on the server; the form doesn't need that field.

Registration is typed to the owner's model. The related resource's [scope](scoping.md), tenant boundary and `view_any` govern the rows. Its `update` and `delete` authorize writes. A missing related resource prevents boot.

## Know what each page allows

Managers on Edit can write after the owner passes `update`. On View they are read-only: rows keep **View**, with no header or toolbar actions. They share the record content's column, so a form's [`max_width`](create-and-edit-pages.md#narrow-a-short-form) also narrows its managers.

## Choose the manager's actions

| Function | Accepted actions | Default |
|---|---|---|
| `header_actions(HeaderActions<Self>)` | Create, attach, associate | **New** plus the model label |
| `record_actions(Actions<Self>)` | Edit, view, delete, detach, dissociate and [custom actions](../actions/write-an-action.md) | Edit and delete |
| `toolbar_actions(BulkActions<Self>)` | Delete, detach, dissociate and [custom bulk actions](../actions/bulk-actions.md) | None |

Each returns the same builder type it receives.

## Attach and detach records

A many-to-many relation links existing records through a join table. This supplier model relates its products through `product_supplier`, and the manager binds to its columns and relation as declared:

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
# fn main() {}
```

Declare the attach and detach actions on its manager:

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

**Attach** chooses an accessible product and links it. **Detach** removes the link while keeping the product. Both require a belongs-to-many relation and the related record's `update` ability; bulk detach checks each record.

| Picker option | Effect |
|---|---|
| `preload()` | Fetch options on opening |
| `search_columns([Product::sku, Product::name])` | Replace the title-column search |
| `options_scope(\|query, user\| ..)` | Narrow choices within the related resource's scope |
| `allow_duplicates()` | Permit repeated join pairs for Attach |
| `pick_from_table()` | Choose through the resource's table |
| `slide_over()`, `modal_width(Width::Large)` | Set modal presentation |

Use the table picker when users need its search, filters and sort:

```rust,ignore {title="src/admin/relation_managers/products.rs"}
fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
    actions.add_with::<AttachAction>(|attach| attach.pick_from_table())
}
```

Picker options on Create prevent boot, as does `allow_duplicates` on an action other than Attach.

## Associate and dissociate records

Use `AssociateAction` and `DissociateAction` for a related record's foreign key. Name it with `foreign_key = Order::customer_id`. Dissociation requires an optional column so the relationship can be cleared. The related resource's `update` authorizes both operations.

## Run your own actions in the rows

Implement `Action` for the manager type to reuse application behavior in its rows:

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

Then add the action through `record_actions`. Its record must belong to the manager, and both its own authorization and the related resource's `update` must allow the run. A bulk action implements `BulkAction` for that manager. Runs refresh the manager table. `ViewAction` displays the manager form read-only in a modal.

## Arrange several managers

One manager appears as a section. Several appear as tabs, with the active relation stored in the URL's `relation` query.

Use `RelationGroup` to collect managers into a single tab with separate headings and badges. `combine_with_form_tabs()` puts the record's form or infolist in the first tab. `add_with::<OrdersRelationManager>(RelationManager::eager)` includes a manager's table in the initial response; otherwise inactive tab data loads on first display.

## Count records on the tab

Return a badge from `badge(owner)` and control tab visibility with `is_visible(owner)`:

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

Badges may load asynchronously after the page. Visibility is synchronous; a hidden manager's endpoints answer `404`. Badge queries are application queries, so apply scopes explicitly when the count should match scoped rows.

## Know what a manager declares

| Argument | Meaning |
|---|---|
| `relationship` | Required owner relation |
| `label`, `icon` | Tab presentation; the label defaults to the relation name |
| `model_label`, `plural_model_label` | Related-record labels |
| `record_title_attribute` | Record title and picker search column |
| `foreign_key` | Column for associate and dissociate |
| `user` | Panel user type; defaults to `crate::models::User` |
| `input`, `version`, `without_version_check`, `without_projection`, `database_transactions` | Corresponding [resource options](resource-attribute.md) |

Manager functions include modal form and table definitions, rules, hooks, mutations, [replacement writes](replacing-writes.md), notifications, custom filters and form locks.

Queries, infolists, navigation badges and global search belong to the related resource. Page redirects and page header functions don't belong to a manager. The macro rejects those declarations.

## Give a manager a page of its own

Register it through `record_sub_navigation` to serve a relation page such as `/admin/customers/42/orders`. [Add pages under a record](record-pages.md#show-a-manager-on-its-own-page) covers that placement. Use a [nested resource](nested-resources.md) when the child records also need full Create, Edit and View pages.

## See also

- Reference: [Built-in actions](../actions/built-in-actions.md)
- How-to: [Relationship selects](../forms/relationship-select.md)
- How-to: [Replace a write](replacing-writes.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
