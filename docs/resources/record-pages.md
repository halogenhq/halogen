---
title: Add pages under a record
description: Add record forms and relation pages to shared sub-navigation, with scoped records and separate submit authorization.
type: how-to
related:
  - resources/relation-managers
  - resources/nested-resources
  - panels/schema-pages
  - panels/layout
prerequisites:
  - resources
filament: Record sub-navigation
---

Divide a record's work into separate pages with shared sub-navigation.

Before you start: declare the resource and any [relation managers](relation-managers.md) you want to give a page.

## List the record's pages

Return pages in display order from `record_sub_navigation`:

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

Each page shows the **Pages** navigation with the active item marked. Breadcrumbs start with the resource list and record.

| Item | Destination | Required access |
|---|---|---|
| `view()` | View | Resource View ability |
| `edit()` | Edit | Resource `update` |
| `page::<P>()` | [Record page](#add-a-record-page) | Resource View ability and the page's policy |
| `relation::<M>()` | [Relation page](#show-a-manager-on-its-own-page) | Resource View ability and related `view_any` |
| `resource::<N>()` | [Nested list](nested-resources.md) | Resource View ability and nested `view_any` |

View uses `view` when the resource declares `view = true`, otherwise `update`. Unavailable items are omitted. A direct request still checks authorization and answers `403` when denied.

## Add a record page

Declare `#[halogen::page(resource = ProductResource, record)]` over an input struct, as for a [schema page](../panels/schema-pages.md). The Stock page in the example lives at `/admin/products/aria-headphones/stock`.

| Function | Responsibility | Default |
|---|---|---|
| `components(form: Form<Data>) -> Form<Data>` | Fields, entries and layout | Required |
| `mount(user, record) -> laravel::Result<Data>` | Initial data | Required |
| `submit(user, record, data) -> laravel::Result<ActionResult>` | Save validated input | Read-only form; submit answers `404` |
| `authorize_submit(user, record)` | Save permission as `bool` or `Access` | Resource `update` |
| `title(user, record, data) -> String` | Heading | `title` argument or humanized type name |

The macro accepts `policy`, `slug`, `title`, `navigation_label`, `navigation_icon` and `max_content_width`. Opening requires the resource's View ability or the named policy method. Records are found inside the resource's [scope](scoping.md) and tenant; other keys answer `404`.

A submit sends the record's [version](stale-saves.md) and uses a transaction when version checking or the panel requires one. It can't silently overwrite a save from Edit.

File fields, relationship selects, dependent options and unique rules use the resource's option and upload routes. Live server callbacks and server form actions belong on Edit; a record page containing them fails the boot check.

Record pages inherit their resource's user and navigation context. They reject `user`, `navigation_group`, `navigation_sort`, `navigation` and `cluster`. They also reject page functions for header actions, widgets, tables, subheadings and navigation badges.

## Show a manager on its own page

Use `relation::<M>()` to give a manager a dedicated table page. A customer's orders live at `/admin/customers/42/orders`:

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

The relation's kebab-case name supplies the segment. The manager supplies its label and header, row and toolbar actions. Register a manager as either a relation page or a tab; listing it in both prevents boot.

Writes on a relation page require the owner's View ability. Writes in edit-page tabs require the owner's `update`. Both still check the related resource's policy for each operation, including `update` for attach and detach and `delete` for deletion.

## Move the list of pages

Set the panel's `sub_navigation_position` to place navigation at the start, end or top of the content:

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

[Clusters](../panels/clusters.md) use the same placement for their member navigation.

## Troubleshooting

### The panel won't boot after adding a page

Check for duplicate registrations and reserved slugs: `edit`, `actions`, `columns`, `relations` and `discussion`. A relation-page manager must also omit `is_visible`, which controls tabs. The boot report identifies the offending page.

### A page is missing from someone's list

Check the resource's View ability and the page's own authorization with that user.

## See also

- How-to: [Build a page from fields, tables and widgets](../panels/schema-pages.md)
- How-to: [Link to a resource's pages](linking.md)
- Reference: [Routes and query strings](../reference/routes.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
