---
title: Add pages under a record
description: Spread a record over several pages, with a sub-navigation of its View and edit pages, record pages of your own and relation pages.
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

Give a record that holds a lot several pages, each about one thing, with a list of them beside the content: a product's details, its stock, and the orders a customer placed.

Before you start: the resource exists, and any manager you want as a page is declared ([Manage related records](relation-managers.md)).

## List the record's pages

`record_sub_navigation` lists the record's pages in their order. Each of them then shows the list, named **Pages**, beside its content, with the open page marked, and starts its breadcrumbs with the resource's list and the record:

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

`SubNavigation` takes the record's pages, each shown to a user who may open it:

| Item | Page | Shows to a user who may |
|---|---|---|
| `view()` | The View page | View the record: the policy's `view` with `view = true`, or else its `update` |
| `edit()` | The edit page | Update the record |
| `page::<P>()` | A [record page](#add-a-record-page) | View the record, and open the page under its own policy |
| `relation::<M>()` | A [relation page](#show-a-manager-on-its-own-page) | View the record, and list the related records under their resource's `view_any` |
| `resource::<N>()` | A [nested resource's](nested-resources.md) list | View the record, and list the nested records under `N`'s `view_any` |

A link never leads to a refusal, and a user who types the URL of a page left out of their list gets a `403`, since the page checks the same rules.

## Add a record page

A record page is a form over the record that is neither its edit page nor its View page, at its slug under the record: the Stock page above lives at `/admin/products/aria-headphones/stock`. `#[halogen::page(resource = ProductResource, record)]` declares it, over a struct that derives `halogen::Input`, as a [schema page](../panels/schema-pages.md) is. Its block declares:

| Function | Does | Without it |
|---|---|---|
| `components(form: Form<Data>) -> Form<Data>` | The page's fields, entries and layouts | Required |
| `mount(user, record) -> laravel::Result<Data>` | Reads the form's data from the record | Required |
| `submit(user, record, data) -> laravel::Result<ActionResult>` | Writes the data, once the fields' rules pass, with the toast and the redirect of its `ActionResult` | The form is read-only, and a submit answers `404` |
| `authorize_submit(user, record)` | Whether the user may submit, as a `bool` or an `Access`; a denial shows the form read-only under its message, and refuses a submit with `403` | The resource's policy's `update` |
| `title(user, record, data) -> String` | The page's heading for the record | The `title` argument, or the type's name in words |

The macro takes `policy`, `slug`, `title`, `navigation_label`, `navigation_icon` and `max_content_width`. The page opens under the resource's View ability, or under the policy method that `policy` names, as the Stock page opens for every member of the team though only an admin edits a product. It opens only for a record within the resource's [scope](scoping.md), and its tenant's in a panel with tenants, so any other record is a `404`.

The submit runs in a database transaction when the panel has them, or when it checks the record's [version](stale-saves.md), and sends the version the page opened at, so the Stock page and the edit page never overwrite each other's saves. The form's fields work as on the edit page: file uploads, relationship selects, `unique` rules and options that follow another field run under the record's resource, through its option and upload routes. A live field that runs `after_state_updated` and a form action that runs on the server belong on the edit page: the panel won't boot when a record page's form holds one.

A record page shows in the record's list, not in the navigation, and its user is its resource's. `user`, `navigation_group`, `navigation_sort`, `navigation` and `cluster` fail to compile on it, and so do the functions of a page it has no place for: header actions, widgets, a table, a subheading and a navigation badge.

## Show a manager on its own page

`relation::<M>()` shows the relation manager `M` on a page of its own, at the relation's name under the record in kebab case. A customer's orders get their own page at `/admin/customers/42/orders`:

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

The page holds the manager's table alone, under the manager's label, with the header's, rows' and toolbar's actions that the manager declares. A manager is either a page or a tab: the panel won't boot when a resource lists one manager in both `record_sub_navigation` and `relation_managers`.

A relation page belongs to a record that the user may view, so its writes need the owner's View ability alone, where a tab's writes need the edit page's `update`. The related resource's policy still authorizes each write: its `update` for an edit, an attach or a detach, and its `delete` for a delete.

## Move the list of pages

The list shows at the start of the content. The panel's `sub_navigation_position` puts it at the end, or above the content as tabs, for every record of the panel:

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

A [cluster's](../panels/clusters.md) sub-navigation is drawn the same way, under the same name, and lists the cluster's members.

## Troubleshooting

### The panel won't boot after adding a page

The panel refuses to start when the list names a page twice, when a record page's slug is one of the record's own routes (`edit`, `actions`, `columns`, `relations` or `discussion`), or when a relation page's manager declares `is_visible`, which only a tab can follow. The report names the resource and the page.

### A page is missing from someone's list

The list leaves out each page the user may not open. Check the page's policy, or the resource's View ability, with that user.

## See also

- How-to: [Build a page from fields, tables and widgets](../panels/schema-pages.md)
- How-to: [Link to a resource's pages](linking.md)
- Reference: [Routes and query strings](../reference/routes.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
