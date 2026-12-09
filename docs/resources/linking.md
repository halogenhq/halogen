---
title: Link to a resource's pages
description: Build typed URLs to a resource's list, Create, Edit and View pages, to an action's modal and to a prefilled create form.
type: how-to
related:
  - resources/labels-and-urls
  - actions/linking
  - notifications/database
  - panels/multiple-panels
prerequisites:
  - resources
---

Link a notification to the order it's about, open **Mark as shipped** from an email, or start a new order with its customer already chosen, with URLs the compiler checks.

Before you start: a resource's URLs come from its slug and the panel's path, as [Set labels, URLs and navigation](labels-and-urls.md) describes.

## Link to one of a resource's pages

Every resource has `url`, which takes a `ResourcePage` and returns the page's absolute URL. A notification about an order links to its edit page:

```rust,standalone_crate {title="src/notifications.rs"}
# use app::*;
use halogen::{Icon, Notification, NotificationAction, ResourcePage, Status};

use crate::admin::resources::OrderResource;
use crate::models::Order;

/// `notification` about `order`, with a link to the order.
pub fn about_order(
    notification: Notification,
    order: &Order,
) -> laravel::Result<Notification> {
    let url = OrderResource::url(ResourcePage::Edit(&order.number))?;
    Ok(notification
        .body(format!("Order #{}", order.number))
        .status(Status::Info)
        .icon(Icon::ShoppingCart)
        .actions([NotificationAction::new("Open the order").url(url).mark_as_read()]))
}
# fn main() {}
```

| `ResourcePage` | The page |
|---|---|
| `Index` | The list |
| `Create` | The create page |
| `Edit(&key)` | A record's edit page |
| `View(&key)` | A record's View page |

The key is typed as the model's route key: an order's number and a product's slug are `String`s, a customer's key is its `i64` id. A key of another type fails to compile:

```rust,compile_fail,standalone_crate
# use app::*;
use halogen::ResourcePage;

use crate::admin::resources::ProductResource;
use crate::models::Product;

fn edit_url(product: &Product) -> laravel::Result<String> {
    // A product's URLs name it by its slug, not its id.
    ProductResource::url(ResourcePage::Edit(&product.id))
}
# fn main() {}
```

`url` fails only when the panel isn't registered, so in a request it always returns the URL.

## Know where a URL points

The URL follows the resource wherever it lives:

- In a panel with [tenants](../panels/tenancy.md), it sits under the request's tenant, as `/admin/acme/orders/10263/edit`, or on the tenant's own host with a [tenant domain](../panels/tenant-domains.md). In a job that a request dispatched, it sits under that request's tenant. Outside both, it is the panel's own path, which leads the user to their default tenant.
- A resource in a [cluster](../panels/clusters.md) lives under the cluster's path, as `/admin/catalog/categories`.
- A [simple resource](simple-resources.md) creates and edits in a modal over its list, so `CategoryResource::url(ResourcePage::Edit(&category.id))` gives `/admin/categories?edit=12`, which opens the modal.
- A [nested resource's](nested-resources.md) pages live under a parent record, so its `url` takes the parent's key first: `OrderItemResource::url(&order.number, ResourcePage::Index)`.
- A [record page](record-pages.md) builds its URL from the record, as `ShippingLabelPage::url(&order)`.

## Link into another panel

`url` links into the panel `halogen::Admin`. A resource that two panels register links into the other with `url_in::<P>(page)`, where `P` is that panel's ID type (see [Run several panels](../panels/multiple-panels.md)):

```rust,standalone_crate {title="src/admin/links.rs"}
# use app::*;
use halogen::ResourcePage;

use crate::admin::resources::OrderResource;
use crate::models::Order;

/// The order in the warehouse's panel, whose ID type is `Warehouse`.
pub fn in_the_warehouse(order: &Order) -> laravel::Result<String> {
    OrderResource::url_in::<Warehouse>(ResourcePage::Edit(&order.number))
}
# #[derive(Debug, Default)]
# pub struct Warehouse;
# impl halogen::PanelId for Warehouse {
#     const ID: &'static str = "warehouse";
# }
# fn main() {}
```

Code that can't name the resource's type builds the URL from the panel's user type, the panel's ID type and the resource's slug: `ResourcePage::Edit(&key).url::<User, Admin>("orders")`.

## Open an action from a link

`action_url::<A>(&key)` opens the list with the action's modal open on a record. The warehouse's daily email links each paid order to **Mark as shipped**:

```rust,standalone_crate {title="src/mail/to_ship.rs"}
# use app::*;
use crate::admin::actions::MarkAsShipped;
use crate::admin::resources::OrderResource;
use crate::models::Order;

/// The link that ships `order` from its row of the orders list.
pub fn ship_link(order: &Order) -> laravel::Result<String> {
    OrderResource::action_url::<MarkAsShipped>(&order.number)
}
# fn main() {}
```

The list opens the modal once the server authorizes the action as it would the run, and an action without a modal opens nothing, so a link never runs one. More in [Open an action from a link](../actions/linking.md).

## Start a create form with values

The create page fills its fields from its URL's `fill` query, as in `/admin/orders/create?fill[customer_id]=42`, with `fill[tags][]=..` repeated for each item of a list. `create_url_with` builds such a URL from typed values. A customer's page offers **New order** with the customer already chosen:

```rust,standalone_crate {title="src/admin/links.rs"}
# use app::*;
use crate::admin::resources::OrderResource;
use crate::models::{Customer, Order};

/// The order form, with `customer` chosen.
pub fn new_order_for(customer: &Customer) -> laravel::Result<String> {
    OrderResource::create_url_with(|data| data.set(Order::customer_id, customer.id))
}
# fn main() {}
```

The page takes a value only for a field that a create writes, that the user may see and change, and whose column accepts the value. It ignores the rest: a value for a field hidden from the user or locked by `editable_by`, for a `fill_on_create` column, for the column that holds a record's tenant, for an extra input or for a name it doesn't know, and a value its column doesn't accept. These values only decide where the form starts, so the save validates and authorizes them like anything else the user types.

## See also

- How-to: [Set labels, URLs and navigation](labels-and-urls.md)
- How-to: [Open an action from a link](../actions/linking.md)
- Reference: [Database notifications](../notifications/database.md)
- How-to: [Run several panels](../panels/multiple-panels.md)
