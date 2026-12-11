---
title: Link out with an action
description: Place record links in rows, headers and entries, prefill destination forms, and control who sees each link.
type: how-to
related:
  - resources/linking
  - actions/placing-actions
  - actions/reference
  - testing/actions
prerequisites:
  - actions
filament: Action
roadmap: [P8]
---

Place a customer email link or a prefilled order link beside a record. Read [action placements](placing-actions.md) before choosing where the link belongs.

## Add a URL action

Construct a `UrlAction` and supply its record URL with `url_with`:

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

The label supplies its kebab-case name. There is no action handler or action endpoint. The destination enforces its own authorization. **New order** uses the resource's typed prefill URL, so its eventual save still follows the ordinary form path.

## Choose where it opens

| Option | Effect |
|---|---|
| `url_with` | Computes a URL; `None` hides the action |
| `visible_with` | Hides it when the record predicate is false |
| `open_url_in_new_tab` | Opens a separate tab |

Relative paths and `http`, `https`, `mailto` and `tel` URLs are accepted. An unsafe scheme hides the action. Construct destinations from trusted routes and validated values; don't turn arbitrary stored text into a privileged URL.

## Place it

`add_url` accepts the builder in record actions and Edit or View headers. Groups accept URL actions beside server actions. Entries can append a link to their value:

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

Use the shared trigger options for icons, labels, size and tooltips. An icon-only trigger retains its label as its accessible name.

## Show it only to users who may follow it

An ability-based visibility check can keep a creation link to users permitted to create products:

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

This check controls presentation. A destination must repeat authorization when visited. Shop's staff can read products but cannot create them, so the link and the destination follow that distinction.

## See also

- How-to: [Link to resource pages and action modals](../resources/linking.md)
- Reference: [Action definitions and results](reference.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test actions](../testing/actions.md)
