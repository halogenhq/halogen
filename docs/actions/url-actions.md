---
title: Link out with an action
description: Add a URL action that opens a page, another site, an email or a prefilled create form from a row, a page header or a View page's entry.
type: how-to
related:
  - actions/placing-actions
  - resources/linking
  - actions/linking
  - actions/reference
prerequisites:
  - actions
filament: Action
roadmap: [P8]
---

Give a row or a page a link that looks and sits like an action, such as writing to a customer or starting an order for them, without any work on the server.

Before you start: [Place actions on pages](placing-actions.md) shows the lists a URL action joins.

## Add a URL action

A `UrlAction` opens a page rather than running on the server, so it has no type, no handler and no endpoint of its own. `url` returns each record's URL, or `None` to hide the action on that record. A customer's row offers to write to them and to start an order for them:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::Icon;
use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, UrlAction};

use crate::admin::resources::{CustomerResource, OrderResource};
use crate::models::{Customer, Order};

fn email() -> UrlAction<Customer> {
    UrlAction::new("Email")
        .icon(Icon::Mail)
        .url(|customer: &Customer| Some(format!("mailto:{}", customer.email)))
}

fn new_order() -> UrlAction<Customer> {
    UrlAction::new("New order")
        .icon(Icon::ShoppingCart)
        .url(|customer: &Customer| {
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

**New order** opens the order form with the customer and the country already filled in, through the order resource's `create_url_with` (see [Link to a resource's pages](../resources/linking.md)). The form still validates and authorizes what the user saves.

A URL action's label, in kebab case, is its name, so `email` and `new-order` here. It takes the [trigger options](reference.md#triggers): `icon`, `color`, `tooltip`, `button()`, `link()` and `icon_button()`.

## Choose where it opens

| Method | Does |
|---|---|
| `url(\|record\| ..)` | The record's URL, or `None` to hide the action on that record |
| `open_url_in_new_tab()` | Opens the page in another tab and leaves the panel's tab as it was |
| `visible(\|record\| ..)` | Hides the action on further records |

A URL action opens only a URL that is relative or of the `http`, `https`, `mailto` or `tel` scheme. Any other URL hides the action, because a `javascript:` URL could run script in the panel.

## Place it

`add_url` lists a URL action in a row, alone or in an `ActionGroup`, and in the header of the edit or View page. An entry's `suffix_url_action` shows it after that entry's value on the View page, on each record whose URL the action opens:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
# use halogen::action::UrlAction;
# use crate::models::Customer;
# fn email() -> UrlAction<Customer> {
#     UrlAction::new("Email").url(|customer: &Customer| Some(format!("mailto:{}", customer.email)))
# }
use halogen::entries::TextEntry;

# fn entry() -> TextEntry<Customer, String> {
TextEntry::new(Customer::email).suffix_url_action(email())
# }
# fn main() {}
```

An action's [modal can open from a link](linking.md) too, which is a different thing: that link opens the panel's own page with the modal on a record.

## Show it only to users who may follow it

A URL action writes nothing, so it needs no `authorize` to keep data safe: every page it opens turns away a user who may not open it. Still, a button that leads to a refusal is a dead end, so `visible_to` shows the action only to the users whom a policy ability allows, as a field's `visible_to` does. A category's row offers **Add product** to the admins alone, who are the ones the product policy lets create:

```rust,ignore {title="src/admin/resources/categories.rs"}
use halogen::Icon;
use halogen::action::UrlAction;

use crate::admin::resources::ProductResource;
use crate::models::{Category, Product, ProductPolicy};

fn add_product() -> UrlAction<Category> {
    UrlAction::new("Add product")
        .icon(Icon::Plus)
        .url(|category: &Category| {
            ProductResource::create_url_with(|data| {
                data.set(Product::category_id, category.id);
            })
            .ok()
        })
        .visible_to(ProductPolicy::create)
}
```

The panel asks the ability for each user as it builds the page, so a member of the staff sees no **Add product** on any row.

## See also

- How-to: [Link to a resource's pages](../resources/linking.md)
- How-to: [Open an action from a link](linking.md)
- Reference: [`UrlAction`](reference.md#urlaction)
- Testing: [Test actions](../testing/actions.md)
