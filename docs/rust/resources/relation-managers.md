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

Start with a [resource](index.md) for both owner and related model. The related resource's policy and scope remain the access boundary.

## Generate a related table

```shell
laravel make:halogen-relation-manager Customer orders --generate
```

```text
Created src/admin/relation_managers/orders.rs.
Added OrdersRelationManager to CustomerResource in src/admin/resources/customers.rs.
```

The generator reads `Customer::orders`, writes the manager and registers it on the owner. Supported relations are has-many, has-one and belongs-to-many.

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

The Edit page shows **New order**, **Edit** and **Delete**: the create button names the manager's model label. Creation supplies the owner foreign key on the server. Registration is typed to the owner model; an absent related resource fails boot.

Edit requires the owner's `update` ability before manager writes. View displays read-only managers, retaining row **View** without write-oriented header or toolbar actions. The form's width also constrains managers.

## Choose actions

| Function | Builder | Default |
|---|---|---|
| `header_actions` | `HeaderActions<Self>` | Create. |
| `record_actions` | `Actions<Self>` | Edit and delete. |
| `toolbar_actions` | `BulkActions<Self>` | None. |

Header actions can create, attach or associate. Rows can edit, view, delete, detach, dissociate or run custom actions. Toolbars can run supported bulk operations.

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

Attach and detach require a belongs-to-many relationship and the related record's `update` ability. Detach removes the link while retaining the record; bulk detach checks each record.

| Picker method | Behaviour |
|---|---|
| `preload()` | Loads options on opening. |
| `search_columns` | Uses specified typed columns. |
| `query_with` | Narrows choices inside related scope. |
| `allow_duplicates()` | Allows repeated join pairs for Attach. |
| `pick_from_table()` | Uses resource table controls. |
| `slide_over()`, `modal_width` | Changes presentation. |

Use a table picker when choosing needs filters or sorting:

```rust,ignore {title="src/admin/relation_managers/products.rs"}
fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
    actions.add_with::<AttachAction>(|attach| attach.pick_from_table())
}
```

Picker options on Create and duplicate-link options on actions other than Attach fail boot.

## Show the join row's columns

`TextColumn::join_row` and `IconColumn::join_row` take a column of the relation's join row, such as `Supply::lead_time_days`, and keep the formatting of their kind: `boolean()`, `date()`, `suffix` and the rest. The manager reads each page's join rows with one more query, and each record carries the column under its name. Attach's modal and the rows' Edit set the join row's columns through a form over the join row, and a record attached without one takes the columns' defaults.

A join-row column can't sort or search the table. Boot fails when the relation has no join row of the column's type, when the related model has a column of the same name, and when a resource's own table shows a join-row column, since only a manager reads the row that links a record to its owner.

## Associate through a foreign key

`AssociateAction` and `DissociateAction` use the declared `foreign_key`, such as `Order::customer_id`. Dissociation needs an optional column. Both operations require the related resource's update ability.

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

Register it in `record_actions`. The record must belong to the manager, and both action authorization and the related resource's update ability must allow it. Bulk actions use the manager type too. Runs refresh the related table. A [queued action](../actions/queued-actions.md) in the rows or the toolbar runs in the manager's own jobs, which bind the manager to its owner again before each run.

## Arrange and count managers

One manager appears as a section; several become tabs selected by the URL's `relation` query. `RelationGroup` collects managers into one tab. `combine_with_form_tabs()` places record content first. Eager registration loads a manager's rows with the page; inactive managers otherwise load when displayed.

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

Badges may load asynchronously. Visibility is synchronous; hidden manager endpoints return `404`. Scope custom badge queries explicitly.

## Choose declarations and placement

Arguments cover `relationship`, labels, icon, title attribute, foreign key, user, input, version, projection and transactions. Managers accept rules, mutations, hooks, locks, notifications and replacement writes. Infolists, query scopes, navigation and global search belong to the related resource; page redirect hooks don't belong to a manager.

Use a [relation page](record-pages.md) for a dedicated related list, or a [nested resource](nested-resources.md) when children need full pages. Don't register the same manager as a tab and a relation page.

## See also

- Reference: [Built-in actions](../actions/built-in-actions.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
