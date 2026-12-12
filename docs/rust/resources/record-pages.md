---
title: Add pages under a record
description: Add record forms and relation pages to a record's sub-navigation, with scoped records, related selects, uploads and separate submit authorization.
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

Divide a record's work across pages that share one sub-navigation and find the record the same way, within its resource's query scope and policy.

Define the [resource](index.md) and any [relation managers](relation-managers.md) first. [Authorization](../concepts/authorization.md) explains how a record's access and each operation's ability combine.

## Register the destinations

List the record's pages in `record_sub_navigation`, in the order they show:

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

The sub-navigation leaves out each item that the user may not open. A direct request to that page still runs its checks and gets a `403`.

| Item | Page and access |
|---|---|
| `view()` | The View page, under the policy's `view` or `update`. |
| `edit()` | The edit page, under `update`. |
| `page::<P>()` | A record page, under the record's `view` and the page's policy. |
| `relation::<M>()` | The relation manager's table, under the record's `view` and the related resource's `view_any`. |
| `resource::<N>()` | The nested resource's list, under the record's `view` and the nested resource's `view_any`. |

## Add a record form [#add-a-record-page]

Declare `#[halogen::page(resource = ProductResource, record)]` over an input struct. The page takes the resource's user and shows under the record's breadcrumbs and sub-navigation.

| Function | Purpose |
|---|---|
| `components(Form<Data>)` | The fields and the layout. Required. |
| `mount(user, record)` | The data that the form starts from. Required. |
| `submit(user, record, data)` | The typed write, which returns an `ActionResult`. Optional. |
| `authorize_submit(user, record)` | Who saves. Defaults to the resource policy's `update`. |
| `title(user, record, data)` | The heading for the user and the record. |

The resource finds the record within its query scope and the current tenant, so a key that the user can't reach is a `404`. Without `submit`, the form is read-only and a save is a `404`. A user whom `authorize_submit` denies sees the form read-only under the denial's message. The macro takes a policy, a slug, a title, a navigation label and icon, and a content width.

Each save carries the record's version, so a page can't silently overwrite a save from the edit page: a conflict goes back to the page with the current values to merge. A Precognition request to the save validates the input and writes nothing, which [live validation](../forms/validation.md#validate-a-field-as-the-user-leaves-it) sends as the user leaves a field.

A record page has no user, cluster, navigation group, sort or registration of its own, and no table, widgets, header actions, subheading or badge. Live fields and server form actions fail the boot, since the page sends no form state.

## Choose related records, check unique values and upload files

A record page's form takes [relationship selects](../forms/relationship-select.md), [dependent options](../forms/dependent-options.md), [file uploads](../forms/file-upload.md) and unique values, served by the page's own routes. This page keeps where a product sits, its label in the warehouse and its shelf on the store, beside its manual:

```rust,standalone_crate {title="src/admin/pages/shelf.rs"}
# use app::*;
use halogen::form::{FileUpload, Form, Select, TextInput};
use halogen::{ActionResult, Icon, Input};
use serde::{Deserialize, Serialize};

use crate::admin::resources::ProductResource;
use crate::models::{Category, Product, ProductPolicy, User};

/// Where a product sits, and the manual that comes with it.
#[derive(Input, Serialize, Deserialize)]
pub struct Shelf {
    pub sku: String,
    pub category_id: i64,
    #[serde(default)]
    pub manual: Option<String>,
}

#[halogen::page(
    resource = ProductResource,
    record,
    policy = ProductPolicy::view,
    navigation_icon = Icon::Warehouse
)]
impl ShelfPage {
    fn components(form: Form<Shelf>) -> Form<Shelf> {
        form.components((
            TextInput::new(Shelf::sku)
                .label("SKU")
                .required()
                .max_length(32)
                .unique_in(Product::sku),
            Select::relationship(Shelf::category_id, Category::name).required(),
            FileUpload::new(Shelf::manual)
                .disk("public")
                .directory("manuals")
                .accepted_file_types(["application/pdf"]),
        ))
    }

    async fn mount(_user: &User, product: &Product) -> laravel::Result<Shelf> {
        Ok(Shelf {
            sku: product.sku.clone(),
            category_id: product.category_id,
            manual: product.manual.clone(),
        })
    }

    async fn submit(
        _user: &User,
        product: &Product,
        shelf: Shelf,
    ) -> laravel::Result<ActionResult> {
        product
            .clone()
            .update()
            .sku(shelf.sku)
            .category_id(shelf.category_id)
            .manual(shelf.manual)
            .await?;
        Ok(ActionResult::none())
    }
}
# fn main() {}
```

The category select loads its options from `GET /admin/products/{product}/shelf/fields/category_id/options`, and searches them with `?search=` as the user types. They're the records of the panel's category resource, within its query scope, for a user whom it lets `view_any`, and a save may choose only one of them or keep the product's own. A dependent select reads the same route with its parents' values as `?parent=`. The route runs the page's checks on the record, then `authorize_submit`, since a read-only form searches nothing: a field hidden from the user, or one they may not change, is a `403`, and any other field a `404`.

`unique_in(Product::sku)` checks the SKU against the products' table and ignores the product that the page edits, so it keeps its own SKU. In a panel with tenants, the check keeps to the current tenant's products when a tenant-owned resource owns them.

The manual uploads to `POST /admin/uploads` with the page's path on the record as `page`, such as `products/aria-headphones/shelf`, under the same checks. The upload's token binds to that product's page and the field, and the stored file becomes the page's once `submit` succeeds; a failed submit discards it.

The boot refuses what a record page can't serve, with the field's path:

```text
ProductResource's record page `shelf` can't show `sku`: a `unique` rule needs a table: name the column it checks with `unique_in`
ProductResource's record page `shelf` can't show `category_id`: a page serves no option form: create and edit the record on its resource's pages
the `products` resource's record page `shelf`'s `category_id` relates to a model that the panel has no resource for: add that model's resource, whose query scope and policy bound the records it offers
```

The first comes from `unique()`, which checks the form's own model, the second from `create_option_form` or `edit_option_form`, and the third from a select over a model that no resource of the panel lists.

## Give related records a page [#show-a-manager-on-its-own-page]

Register a relation manager with `relation::<M>()`:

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

The relation's name in kebab case is the page's segment, as `orders`. The manager brings its table and actions. Its writes need the record's `view` and the related resource's ability for the operation, where the edit page's tabs need the record's `update`.

A manager can't be both a tab and a page. A manager on a page has no `is_visible`, which only a tab follows.

## Position shared navigation

Set the sub-navigation's position on the panel:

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

The start, end and top positions apply to clusters too. The breadcrumbs keep the resource and the record on every page under it.

## Check routes and access

A record page's slug avoids the record's own segments: `edit`, `actions`, `columns`, `relations`, `discussion`, `access-tokens` and `ai-clients`. The boot reports a page listed twice and a slug that one of those routes takes. Test a user who can't reach the record and one whom the page's policy denies: a sub-navigation that hides an item isn't the server's check.

## See also

- How-to: [Link to pages and actions](linking.md)
- How-to: [Build a page from fields, tables and widgets](../pages/schema-pages.md)
- Reference: [Validation rules](../forms/validation-rules.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
