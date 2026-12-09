---
title: Open an action from a link
description: Build a typed link that opens a record action's modal on a list or record page, for notifications, emails and other pages.
type: how-to
related:
  - actions/modals
  - notifications/database
  - actions/url-actions
  - resources/linking
prerequisites:
  - actions
filament: Action
---

Send the user straight to an action's modal on a record, from a notification, an email or another page, such as a low-stock alert whose button opens **Restock** on the product.

Before you start: [Ask for input in a modal](modals.md) shows the modal this link opens.

## Build the link

When the URL of a list page names one of its record actions and a record, as `/admin/products?action=restock&record=aria-headphones` does, the page authorizes the action on the record and opens its modal there. The resource's `action_url::<A>(&key)` builds that URL, typed by the action and the record's route key:

```rust,standalone_crate {title="src/stock.rs"}
# use app::*;
# use halogen::{Action, ActionDefinition, ActionResult, Input};
# use laravel::auth::Access;
# use crate::models::User;
# #[derive(Input, serde::Serialize, serde::Deserialize)]
# pub struct RestockInput {
#     pub quantity: i32,
# }
# #[derive(Action)]
# pub struct Restock;
# impl Action<ProductResource> for Restock {
#     type Input = RestockInput;
#     fn definition(
#         definition: ActionDefinition<Product, RestockInput>,
#     ) -> ActionDefinition<Product, RestockInput> {
#         definition
#     }
#     async fn authorize(_user: &User, _product: &Product) -> laravel::Result<Access> {
#         Ok(Access::allow())
#     }
#     async fn handle(_product: &mut Product, _user: &User, _input: RestockInput) -> laravel::Result<ActionResult> {
#         Ok(ActionResult::none())
#     }
# }
use halogen::{Notification, NotificationAction, Status};

use crate::admin::resources::ProductResource;
use crate::models::Product;

/// Warns that a product is about to sell out, with a button that restocks it.
fn warn_low_stock(product: &Product) -> laravel::Result<()> {
    let restock = NotificationAction::new("Restock")
        .button()
        .url(ProductResource::action_url::<Restock>(&product.slug)?);
    Notification::new(format!("{} is running low", product.name))
        .body(format!("{} units left.", product.stock))
        .status(Status::Warning)
        .actions([restock])
        .send()
}
# fn main() {}
```

After an order leaves a product low, its toast offers **Restock**, and the click lands on the products list with Restock's modal open on the product. A [database notification](../notifications/database.md) carries the same button to the bell, for a user who isn't on the page. `action_url` fails when the resource's panel isn't registered, and a key of the wrong type doesn't compile.

## What opening the link checks

The link opens a modal and never runs anything:

- The page authorizes the action on the record as the run would: the record must be in the resource's query scope, and `authorize`, `visible` and `disabled` must offer the action to this user. A user who may not run it there gets the refusal as a toast, without a modal.
- An action without a modal never runs from a URL, so a link alone can't change a record. Such a link opens nothing.
- The page then drops `action` and `record` from its URL, so a reload or the back button doesn't open the modal again.
- The modal loads the record when it opens, as [Open the modal on the record](modals.md#open-the-modal-on-the-record) describes, so it shows the record as it is when the user arrives.

A record's edit and View pages open their header actions the same way, from `?action=` on their own URL.

## Links the panel builds for you

The panel uses these links itself. The confirm page of a [password confirmation](confirmation.md#ask-for-the-password-first) returns to the list through one, so the modal of the action that asked for it opens again on its record. An [MCP client](../ai-and-apis/mcp-tools.md) without in-chat confirmation sends its user to one, so the user confirms in the panel's own modal.

## See also

- How-to: [Database notifications](../notifications/database.md)
- How-to: [Link out with an action](url-actions.md)
- How-to: [Link to a resource's pages](../resources/linking.md)
- Reference: [`Action` and `ActionDefinition`](reference.md)
