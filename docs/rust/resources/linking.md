---
title: Link to pages and actions
description: Build typed resource URLs across panels, open action modals, and prefill create forms.
type: how-to
related:
  - resources/labels-and-urls
  - notifications/reference
  - panels/multiple-panels
  - resources/record-pages
prerequisites:
  - resources
---

Build links from resource and action types so panel paths, route keys and modal destinations stay aligned with the declaration.

[Resources](index.md) explains page kinds. [Labels and URLs](labels-and-urls.md) defines their segments; the helpers below encode record keys as individual path segments.

## Link to record pages

Pass a typed `ResourcePage` to the resource helper:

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
| `Index` | List. |
| `Create` | Creation form. |
| `Edit(&key)` | Edit. |
| `View(&key)` | Read-only record page. |

The key type follows the model route key. A product uses its slug, so its integer ID doesn't compile as that key:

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

A missing panel registration returns an error from URL construction. A valid URL still needs policy and scope checks when visited.

## Retain panel and tenant context

A normal `url` targets `Admin`; select another panel ID explicitly:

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

Tenant-aware URLs use that panel's tenant context, including domains. Jobs dispatched by tenant requests retain it. Without tenant context, the panel path sends the user through its default-tenant resolution.

Clusters add their prefix. Simple resources turn Create/Edit destinations into modal query URLs. Nested resource helpers take the parent key first; record-page helpers use their record. Prefer those helpers over string concatenation.

## Open an action modal

Build the action destination with its type:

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

The link opens the registered action's modal; it doesn't itself run a server write. The endpoint retains resource scope and action authorization. Use notification `run` only for actions collecting no input when immediate invocation is intended.

## Prefill creation

Supply typed initial form values:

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

Prefilled values remain input subject to form validation and server ownership rules. They don't grant access or replace trusted server defaults. Share only values appropriate for URL visibility.

Test links against the configured panel and tenant, including simple-resource modal destinations. Renaming a type can change derived IDs, so declare a stable ID when bookmarked action links must retain it.


## See also

- Reference: [Notification options](../notifications/reference.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
