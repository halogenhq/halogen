---
title: Link out with an action
description: Place record links in rows, headers and entries, prefill destination forms, and control who sees each link.
type: how-to
related:
  - actions/placing-actions
  - resources/linking
  - resources/linking
  - actions/reference
prerequisites:
  - actions
filament: Action
roadmap: [P8]
---

Add links beside records for tasks such as emailing a customer or opening an order form with that customer selected.

Before you start: [Place actions on pages](placing-actions.md) describes the lists that accept URL actions.

## Add a URL action

A `UrlAction` is a builder value with a label and a record URL. It has no server handler or action endpoint:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::Icon;
use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, UrlAction};

use crate::admin::resources::{CustomerResource, OrderResource};
use crate::models::{Customer, Order};

fn email() -> UrlAction<Customer> {
    UrlAction::new("Email")
        .icon(Icon::Mail)
        .url_with(|customer: &Customer| Some(format!("mailto:{}", customer.email)))
}

fn new_order() -> UrlAction<Customer> {
    UrlAction::new("New order")
        .icon(Icon::ShoppingCart)
        .url_with(|customer: &Customer| {
            OrderResource::create_url_with(|data| {
                data.set(Order::customer_id, customer.id);
                data.set(Order::shipping_country, customer.country.clone());
            })
            .ok()
        })
}

fn record_actions(actions: Actions<CustomerResource>) -> Actions<CustomerResource> {
    actions.add_url(email()).group(
        ActionGroup::new()
            .add_url(new_order())
            .add::<EditAction>()
            .add::<DeleteAction>(),
    )
}
# fn main() {}
```

**Email** opens the customer's email address. **New order** uses `OrderResource::create_url_with` to prefill the customer and shipping country; saving still requires the destination form's authorization and validation. [Link to a resource's pages](../resources/linking.md) covers prefilling.

The constructor's label supplies the kebab-case action name: `email` or `new-order`. Use the [trigger options](reference.md#triggers) to set its icon, color, tooltip or presentation.

## Choose where it opens

| Method | Behavior |
|---|---|
| `url(\|customer: &Customer\| ..)` | Supplies the URL; returning `None` hides the action |
| `open_url_in_new_tab()` | Keeps the panel open and follows the URL in another tab |
| `visible(\|customer: &Customer\| ..)` | Shows the action only where the predicate is true |

Relative URLs and the `http`, `https`, `mailto` and `tel` schemes are accepted. An unsafe scheme such as `javascript:` hides the action.

## Place it

Use `add_url` in record actions or edit and View headers, either directly or inside an `ActionGroup`. On a View page, place the email link after an entry's value:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
# use halogen::action::UrlAction;
# use crate::models::Customer;
# fn email() -> UrlAction<Customer> {
#     UrlAction::new("Email").url_with(|customer: &Customer| Some(format!("mailto:{}", customer.email)))
# }
use halogen::entries::TextEntry;

# fn entry() -> TextEntry<Customer, String> {
TextEntry::new(Customer::email).suffix_url_action(email())
# }
# fn main() {}
```

This entry uses `suffix_url_action`. A [link to an action modal](../resources/linking.md) serves a different task: it opens a panel page where the user reviews and submits a server action.

## Show it only to users who may follow it

Use `visible_for` with a policy ability when the link should appear only for users allowed to follow it. For example, **Add product** belongs on category rows only for users allowed to create products:

```rust,ignore {title="src/admin/resources/categories.rs"}
use halogen::Icon;
use halogen::action::UrlAction;

use crate::admin::resources::ProductResource;
use crate::models::{Category, Product, ProductPolicy};

fn add_product() -> UrlAction<Category> {
    UrlAction::new("Add product")
        .icon(Icon::Plus)
        .url_with(|category: &Category| {
            ProductResource::create_url_with(|data| {
                data.set(Product::category_id, category.id);
            })
            .ok()
        })
        .visible_for(ProductPolicy::create)
}
```

The panel evaluates the ability for the signed-in user while building the page. Staff do not see **Add product** because Shop's product policy reserves catalog creation for admins. The destination must still authorize every request, including requests from users who construct the URL themselves.

## See also

- How-to: [Link to a resource's pages](../resources/linking.md)
- How-to: [Open an action from a link](../resources/linking.md)
- Reference: [`UrlAction`](reference.md#urlaction)
- Testing: [Test actions](../testing/actions.md)
