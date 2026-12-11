---
title: Link out with an action
description: Place record links in rows, headers and entries, open a list from its header with a count, and control who sees each link.
type: how-to
related:
  - resources/linking
  - actions/placing-actions
  - actions/reference
  - testing/actions
prerequisites:
  - actions
filament: Action
---

Place a customer email link or a prefilled order link beside a record, or a link in a list's header that opens the records waiting for the user. Read [action placements](placing-actions.md) before choosing where the link belongs.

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

The label supplies its kebab-case name. A URL action has no handler and no endpoint: the page it opens authorizes its own requests. **New order** uses the resource's typed prefill URL, so the order it creates still saves through the ordinary form.

## Choose where it opens

| Option | Effect |
|---|---|
| `url_with` | Computes a URL; `None` hides the action |
| `visible_with` | Hides it when the record predicate is false |
| `visible_for` | Hides it from the users whom a policy's ability denies |
| `open_url_in_new_tab` | Opens a separate tab |

Relative paths and `http`, `https`, `mailto` and `tel` URLs are accepted. An unsafe scheme hides the action. Build destinations from trusted routes and validated values; don't turn arbitrary stored text into a privileged URL.

## Place it

`add_url` takes the builder in record actions and the Edit and View headers. Groups take URL actions beside server actions. An entry can append a link to its value:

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

Use the shared trigger options for icons, labels, size and tooltips. An icon-only trigger keeps its label as its accessible name.

## Show it only to users who may follow it

`visible_for` takes a policy's ability without a record and hides the link from each user it denies. A link to the product form suits the staff who may create products:

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
# use app::*;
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
# fn main() {}
```

Shop's staff read products but don't create them, so an admin sees **Add product** and staff don't. The check shapes what the page shows; the product form still checks `create` when it's visited. The ability's user is the panel's: an ability of another user type fails the boot in a resource's actions and answers a `500` in an entry or a global search result:

```text
the URL action `add-product`'s `visible_for` checks a `app::models::customer::Customer`, but its resource's user is a `app::models::user::User`
```

## Open a list from its header

A `ResourceUrlAction` is a link on no record, for a list's or a record page's header. Its `url_with` receives the user, and `ListUrl` builds a typed link to a list with its tab or filters set. `count_badge_with` reads the trigger's badge for each request:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::action::{Actions, ResourceUrlAction};
use halogen::widgets::ListUrl;
use halogen::{Badge, Color, Icon};

use crate::admin::resources::ProductResource;
use crate::models::{Product, ProductPolicy, ProductStatus, User};

fn drafts() -> ResourceUrlAction<ProductResource> {
    ResourceUrlAction::new("Drafts")
        .icon(Icon::Pencil)
        .badge()
        .color(Color::Gray)
        .url_with(|_user: &User| ListUrl::<ProductResource>::new().filter(Product::status, "draft").url())
        .visible_for(ProductPolicy::create)
        .count_badge_with(|user: User| async move {
            let drafts = ProductResource::scoped_query(&user)?
                .filter(Product::status.eq(ProductStatus::Draft))
                .count()
                .await?;
            Ok((drafts > 0).then(|| Badge::new(drafts)))
        })
}

fn index_header_actions(actions: Actions<ProductResource>) -> Actions<ProductResource> {
    actions.add_resource_url(drafts())
}
# fn main() {}
```

An admin sees **Drafts** with the number of products still being written up, and opens the list filtered to them. The count runs on the resource's scoped query, so it holds only the records the user reaches. `None` drops the badge, and `count_badge` gives a fixed one that the read replaces.

`add_resource_url` adds the link to `Actions<R>` beside the resource's own actions. It has no endpoint, so a request to run it answers `404`. A link without a URL fails the boot:

```text
the URL action `drafts` has no URL: give it one with `.url_with(|user| ..)`
```

A resource action and a page action read their badges per request the same way, with [`count_badge_with`](reference.md#triggers) on their definitions.

## See also

- How-to: [Link to resource pages and action modals](../resources/linking.md)
- Reference: [Action definitions and results](reference.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test actions](../testing/actions.md)
