---
title: Open an action from a link
description: Build a typed link to a record action’s modal from a notification, email or another page.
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

Send users from a notification, email or another page directly to an action's modal on a record.

Before you start: define the modal with [Ask for input in a modal](modals.md).

## Build the link

Use `ProductResource::action_url::<Restock>(&product.slug)` to open **Restock** on a product. The helper builds a list URL such as `/admin/products?action=restock&record=aria-headphones`:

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

The toast links to the products list with the modal open. A [database notification](../notifications/database.md) can carry the same button in the bell. The key must have the resource's route-key type; another type fails to compile. An unregistered resource panel makes `action_url` return an error.

## Check access when the link opens [#what-opening-the-link-checks]

Opening a link never executes the action. The page finds the record within the resource's query scope and checks `authorize`, `visible` and `disabled`. A refusal produces a toast instead of a modal. An action without a modal opens nothing.

The modal [loads its record data](modals.md#open-the-modal-on-the-record) when it opens, so its contents reflect the record at arrival. After handling the link, the page removes `action` and `record` from the URL to prevent another opening on reload or back navigation. Edit and View pages accept links for their header actions too.

## Return through a modal link [#links-the-panel-builds-for-you]

[Password confirmation](confirmation.md#ask-for-the-password-first) uses a modal link to return a record action to its list after the user confirms. The user reviews and submits the action again. An [MCP client](../ai-and-apis/mcp-tools.md) can also direct confirmation to the panel's modal when it cannot collect confirmation in chat.

## See also

- How-to: [Database notifications](../notifications/database.md)
- How-to: [Link out with an action](url-actions.md)
- How-to: [Link to a resource's pages](../resources/linking.md)
- Reference: [`Action` and `ActionDefinition`](reference.md)
