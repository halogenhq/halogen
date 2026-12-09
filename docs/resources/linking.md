---
title: Link to a resource's pages
description: Build typed resource URLs across panels, open action modals, and prefill create forms.
type: how-to
related:
  - resources/labels-and-urls
  - actions/linking
  - notifications/database
  - panels/multiple-panels
prerequisites:
  - resources
---

Build resource links with typed route keys for notifications, actions and prefilled create forms.

Before you start: [Set labels, URLs and navigation](labels-and-urls.md) explains the segments used in these URLs.

## Link to one of a resource's pages

Call the resource's `url` helper with a `ResourcePage`. This notification links to an order's Edit page:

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

| Variant | Destination |
|---|---|
| `Index` | List |
| `Create` | Create form |
| `Edit(&key)` | Edit record |
| `View(&key)` | View record |

The helper expects the model's route-key type: an order number or product slug is a `String`; a customer id is an `i64`. A product id can't stand in for its slug:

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

The helper returns an error if the requested panel isn't registered.

## Know where a URL points

Tenant-aware URLs use the request's tenant, including its [domain](../panels/tenant-domains.md). Jobs dispatched by that request retain its tenant context. Without request or job context, links use the panel path, which routes users to their default tenant. See [Multi-tenancy](../panels/tenancy.md).

A [cluster](../panels/clusters.md) adds its prefix. A [simple resource](simple-resources.md) uses modal queries, such as `/admin/categories?edit=12`. A [nested resource](nested-resources.md) takes the parent key first: `OrderItemResource::url(&order.number, ResourcePage::Index)`. A [record page](record-pages.md) uses its record, as in `ShippingLabelPage::url(&order)`.

## Link into another panel

`url` targets `halogen::Admin`. Use `url_in::<P>` for another panel ID:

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

[Run several panels](../panels/multiple-panels.md) describes ID types and registration. When your code can't name the resource type, use `ResourcePage::Edit(&key).url::<User, Admin>("orders")`.

## Open an action from a link

`action_url::<A>(&key)` links to the list with that record's action modal open:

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

The server authorizes opening the modal. Visiting the link never runs the action; an action without a modal opens nothing. [Open an action from a link](../actions/linking.md) covers this flow.

## Start a create form with values

Use `create_url_with` to populate writable fields through typed values:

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

The URL carries `fill[customer_id]=42`. List values repeat a query key such as `fill[tags][]`.

Only fields the create writes and the user may see and change accept prefills. Hidden or locked fields, tenant columns, `fill_on_create` columns, extra inputs, unknown names and invalid column values are ignored. Prefills supply initial values; saving still authorizes and validates them.

## See also

- How-to: [Set labels, URLs and navigation](labels-and-urls.md)
- How-to: [Open an action from a link](../actions/linking.md)
- Reference: [Database notifications](../notifications/database.md)
- How-to: [Run several panels](../panels/multiple-panels.md)
