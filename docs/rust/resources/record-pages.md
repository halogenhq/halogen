---
title: Add pages under a record
description: Add record forms and relation pages to shared sub-navigation, with scoped records and separate submit authorization.
type: how-to
related:
  - resources/relation-managers
  - resources/nested-resources
  - pages/schema-pages
  - testing/resources
prerequisites:
  - resources
filament: Record sub-navigation
---

Divide a record's work across pages sharing one sub-navigation and the same scoped owner.

Define the [resource](index.md) and any [relation managers](relation-managers.md) first. [Authorization](../concepts/authorization.md) explains owner access and per-operation checks.

## Register the destinations

Return sub-navigation in display order:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{ActionResult, Icon, Input, SubNavigation};
use laravel::auth::policy;
use serde::{Deserialize, Serialize};

use crate::models::{Product, ProductPolicy, User};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required().max_length(255),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }

    /// A product's pages: the product, its editing, and its stock, which the staff keep.
    fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
        pages.view().edit().page::<StockPage>()
    }
}

/// What the Stock page edits.
#[derive(Input, Serialize, Deserialize)]
pub struct StockLevel {
    pub stock: i32,
}

/// The whole team counts stock, though only an admin changes the catalog.
pub struct StockPolicy;

#[policy]
impl StockPolicy {
    pub fn restock(_user: &User, _product: &Product) -> bool {
        true
    }
}

#[halogen::page(
    resource = ProductResource,
    record,
    policy = StockPolicy::restock,
    title = "Stock",
    navigation_icon = Icon::Warehouse
)]
impl StockPage {
    fn components(form: Form<StockLevel>) -> Form<StockLevel> {
        form.components((
            TextInput::new(StockLevel::stock)
                .min_value(0)
                .suffix("units")
                .helper_text("Count the shelf, then save."),
        ))
    }

    async fn mount(_user: &User, product: &Product) -> laravel::Result<StockLevel> {
        Ok(StockLevel {
            stock: product.stock,
        })
    }

    fn authorize_submit(user: &User, product: &Product) -> bool {
        StockPolicy::restock(user, product)
    }

    async fn submit(
        _user: &User,
        product: &Product,
        level: StockLevel,
    ) -> laravel::Result<ActionResult> {
        product.clone().update().stock(level.stock).await?;
        Ok(ActionResult::success(format!("{} restocked.", product.name)))
    }
}
# fn main() {}
```

Unavailable items are omitted. Direct requests still authorize and return `403` on denial.

| Item | Destination and access |
|---|---|
| `view()` | View under its view/update policy. |
| `edit()` | Edit under update. |
| `page::<P>()` | Record form under owner View and page authorization. |
| `relation::<M>()` | Related table under owner View and related `view_any`. |
| `resource::<N>()` | Nested resource list under owner View and nested `view_any`. |

## Add a record form [#add-a-record-page]

Declare `#[halogen::page(resource = ProductResource, record)]` over an input struct. It inherits the resource's user and navigation context.

| Function | Responsibility |
|---|---|
| `components(Form<Data>)` | Required fields and layout. |
| `mount(user, record)` | Required initial data. |
| `submit(user, record, data)` | Optional typed write returning `ActionResult`. |
| `authorize_submit(user, record)` | Save ability; defaults to resource update. |
| `title(user, record, data)` | Dynamic heading. |

Without submit, the form is read-only and submission returns `404`. The macro accepts a policy, slug, title, navigation label/icon and content width. The record is found inside resource and tenant scopes; inaccessible keys return `404`.

Saves carry record versions, so they can't silently overwrite Edit. Fields can use uploads, related options, dependent options and unique rules. Live callbacks and server form actions fail boot on record pages.

Record pages reject separate user, cluster, navigation group/sort/registration settings and page hooks for tables, widgets, actions, subheadings and badges.

## Give related records a page [#show-a-manager-on-its-own-page]

Register a manager with `relation::<M>()`:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
# use halogen::form::DateTimePicker;
use halogen::SubNavigation;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy, Order};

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

    fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
        pages.view().edit().relation::<OrdersRelationManager>()
    }
}
# #[halogen::relation_manager(relationship = Customer::orders, record_title_attribute = Order::number)]
# impl OrdersRelationManager {
#     fn form(form: Form<Order>) -> Form<Order> {
#         form.components((
#             TextInput::new(Order::number).required().max_length(20),
#             TextInput::new(Order::total).required(),
#             TextInput::new(Order::shipping_country).required(),
#             DateTimePicker::new(Order::placed_at).required(),
#         ))
#     }
#     fn table(table: Table<Order>) -> Table<Order> {
#         table.columns((TextColumn::new(Order::number).searchable(),))
#     }
# }
# fn main() {}
```

The relation's kebab-case name supplies its segment. The manager supplies the table and actions. Writes require owner View plus the related operation ability. Edit-page tabs instead require owner update.

A manager can't be registered both as a tab and a page. Relation-page managers also omit tab-specific `is_visible`.

## Position shared navigation

Set its position on the panel:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# use crate::models::User;
# use crate::policies::AdminPolicy;
use halogen::{Panel, SubNavigationPosition};

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .sub_navigation_position(SubNavigationPosition::Top)
}
# fn main() {}
```

Start, end and top placements also apply to clusters. Breadcrumbs retain resource and record context.

## Check routes and access

Avoid built-in record segments: `edit`, `actions`, `columns`, `relations` and `discussion`. Boot reports duplicate registrations and route collisions. Test a user missing either owner access or page authorization; seeing the sub-navigation isn't the server check.


## See also

- How-to: [Link to pages and actions](linking.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
