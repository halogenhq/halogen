---
title: Act on many records
description: Process selected records individually or together, enforce selection limits, and report partial results or roll back an atomic run.
type: how-to
related:
  - actions/queued-actions
  - actions/undo
  - tables/layout
  - testing/actions
prerequisites:
  - actions
filament: BulkAction
---

Ship a selection of orders with one submission and report each record's outcome. Start with the resource's [action authorization](write-an-action.md) and a selectable list.

## Write a bulk action

Implement `BulkAction<R>` when each order can be handled independently:

```rust,standalone_crate {title="src/admin/actions/mark_as_shipped.rs"}
# use app::*;
use halogen::{Action, ActionDefinition, BulkAction, Icon};
use laravel::auth::Access;

use crate::admin::resources::OrderResource;
use crate::models::{Order, OrderPolicy, OrderStatus, User};

/// Hands every selected order that is still open to the carrier, and skips the others.
#[derive(Action)]
pub struct MarkSelectedAsShipped;

impl BulkAction<OrderResource> for MarkSelectedAsShipped {
    type Input = ();

    fn definition(definition: ActionDefinition<Order>) -> ActionDefinition<Order> {
        definition
            .label("Mark as shipped")
            .icon(Icon::Truck)
            .deselect_records_after_completion()
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::ship(user, order))
    }

    async fn handle(order: &mut Order, _user: &User, _input: &()) -> laravel::Result<()> {
        order
            .update()
            .status(OrderStatus::Shipped)
            .shipped_at(laravel::now())
            .await
    }
}
# fn main() {}
```

The handler receives one mutable record and a reference to shared, validated input. Its result is `laravel::Result<()>`. Register it in the toolbar:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::action::{BulkActionGroup, BulkActions, DeleteBulkAction};

use crate::admin::actions::MarkSelectedAsShipped;
use crate::admin::resources::OrderResource;

fn toolbar_actions(actions: BulkActions<OrderResource>) -> BulkActions<OrderResource> {
    actions
        .add::<MarkSelectedAsShipped>()
        .group(BulkActionGroup::new().add::<DeleteBulkAction>())
}
# fn main() {}
```

`BulkActionGroup` groups selection operations. The generator accepts `--bulk` alongside `--resource`.

## Check and write each record [#how-a-bulk-run-goes]

Authorization, visibility and disabled checks apply to every selected record. Refused records are rejected without preventing allowed records from running. Records load in chunks of 100. With write transactions enabled, each record is reloaded, locked and authorized within its own transaction.

The selection can hold explicit keys or all matching records with exclusions. The server rebuilds the resource's scoped query using its search and filters; a submitted selection cannot bypass that scope. In-request processing has a 20-second budget. Queue larger work rather than relying on the request to finish it.

## Report each record's outcome

| Outcome | Meaning |
|---|---|
| `Succeeded` | Handler completed |
| `Rejected` | Authorization or `Skip` refused it |
| `Failed` | Handler failed, including `Fail` |
| `NotAttempted` | Execution stopped before reaching it |

Reasons appear in the summary. `success_notification_title` and `failure_notification_title` customize its headings; `deselect_records_after_completion` clears the selection.

## Run on all or none

Use `atomic` for a bulk operation that must roll back together:

```rust,standalone_crate {title="src/admin/actions/put_on_sale.rs"}
# use app::*;
use halogen::form::TextInput;
use halogen::{Action, ActionDefinition, BulkAction, Fail, Icon, Input};
use laravel::auth::Access;
use laravel::numeric::Decimal;
use serde::{Deserialize, Serialize};

use crate::admin::resources::ProductResource;
use crate::models::{Product, ProductPolicy, ProductStatus, User};

#[derive(Action)]
pub struct PutOnSale;

#[derive(Input, Serialize, Deserialize)]
pub struct PutOnSaleInput {
    pub percent: i32,
}

impl BulkAction<ProductResource> for PutOnSale {
    type Input = PutOnSaleInput;

    fn definition(
        definition: ActionDefinition<Product, PutOnSaleInput>,
    ) -> ActionDefinition<Product, PutOnSaleInput> {
        definition
            .icon(Icon::Percent)
            .schema((TextInput::new(PutOnSaleInput::percent)
                .label("Discount")
                .required()
                .min_value(5)
                .max_value(70)
                .suffix("%"),))
            .atomic()
            .failure_notification_title("The sale didn't start")
    }

    async fn authorize(user: &User, product: &Product) -> laravel::Result<Access> {
        Ok(ProductPolicy::update(user, product))
    }

    async fn handle(
        product: &mut Product,
        _user: &User,
        input: &PutOnSaleInput,
    ) -> laravel::Result<()> {
        if product.status != ProductStatus::Active {
            return Err(Fail(format!("{} isn't in the store", product.name)).into());
        }
        let factor = Decimal::from(100 - input.percent) / Decimal::from(100);
        let price = (product.price.clone() * factor).round(2);
        product.update().price(price).await
    }
}
# fn main() {}
```

A failure rolls back the transaction and reports the affected records. Database rollback cannot reverse a payment, email or other external operation. Keep such side effects outside a transaction's promise of atomicity.

## Handle the selection in one call

Use `BulkCollectionAction<R>` when one operation needs the allowed records together:

```rust,standalone_crate {title="src/admin/actions/email_customers.rs"}
# use app::*;
use halogen::form::{TextInput, Textarea};
use halogen::{
    Action, ActionDefinition, ActionResult, BulkCollectionAction, Icon, Input,
};
use laravel::auth::Access;
use laravel::mail::{self, Message};
use serde::{Deserialize, Serialize};

use crate::admin::resources::CustomerResource;
use crate::models::{Customer, CustomerPolicy, User};

#[derive(Action)]
pub struct EmailCustomers;

#[derive(Input, Serialize, Deserialize)]
pub struct EmailCustomersInput {
    pub subject: String,
    pub message: String,
}

impl BulkCollectionAction<CustomerResource> for EmailCustomers {
    type Input = EmailCustomersInput;

    fn definition(
        definition: ActionDefinition<Customer, EmailCustomersInput>,
    ) -> ActionDefinition<Customer, EmailCustomersInput> {
        definition.label("Email").icon(Icon::Mail).schema((
            TextInput::new(EmailCustomersInput::subject)
                .required()
                .max_length(150),
            Textarea::new(EmailCustomersInput::message).required(),
        ))
    }

    async fn authorize(user: &User, customer: &Customer) -> laravel::Result<Access> {
        Ok(CustomerPolicy::update(user, customer).into())
    }

    async fn handle(
        customers: &mut [Customer],
        user: &User,
        input: &EmailCustomersInput,
    ) -> laravel::Result<ActionResult> {
        let addresses: Vec<&str> = customers
            .iter()
            .map(|customer| customer.email.as_str())
            .collect();
        let message = Message::new()
            .subject(input.subject.clone())
            .text(input.message.clone());
        mail::to(user.email.as_str())
            .bcc(addresses)
            .queue(message)
            .await?;
        Ok(ActionResult::success(format!(
            "Emailed {} customers.",
            customers.len()
        )))
    }
}
# fn main() {}
```

The handler receives a mutable slice and returns `ActionResult`. The resource's `max_selectable_records` bounds this in-memory collection. Authorizations still run per record before the collection handler receives it.

## Read the selection from a record action

An action acting on one target can also receive selected route keys:

```rust,standalone_crate {title="src/admin/actions/copy_category.rs"}
# use app::*;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::admin::resources::ProductResource;
use crate::models::{Product, ProductPolicy, User};

#[derive(Action)]
pub struct CopyCategoryToSelected;

#[derive(Input, Serialize, Deserialize)]
pub struct CopyCategoryInput {
    /// The selected products' slugs, within the products list's scope.
    pub products: Vec<String>,
}

impl Action<ProductResource> for CopyCategoryToSelected {
    type Input = CopyCategoryInput;

    fn definition(
        definition: ActionDefinition<Product, CopyCategoryInput>,
    ) -> ActionDefinition<Product, CopyCategoryInput> {
        definition
            .label("Copy category to selected")
            .icon(Icon::FolderInput)
            .requires_confirmation()
            .access_selected_records(CopyCategoryInput::products)
    }

    async fn authorize(user: &User, product: &Product) -> laravel::Result<Access> {
        Ok(ProductPolicy::update(user, product))
    }

    async fn handle(
        product: &mut Product,
        user: &User,
        input: CopyCategoryInput,
    ) -> laravel::Result<ActionResult> {
        let selected = Product::query()
            .filter(Product::slug.is_in(input.products))
            .get()
            .await?;
        let mut copied = 0;
        for mut other in selected
            .into_iter()
            .filter(|other: &Product| other.id != product.id)
        {
            if ProductPolicy::update(user, &other).allowed() {
                other.update().category_id(product.category_id).await?;
                copied += 1;
            }
        }
        Ok(ActionResult::success(format!(
            "Copied the category to {copied} products."
        )))
    }
}
# fn main() {}
```

`access_selected_records` names the typed input field. Resolve those keys through allowed queries and authorize operations performed on them; possession of a key isn't permission.

## Run on the rows as the user saw them

`requires_version` compares each selected row's supplied version before writing it. A stale row keeps its values and receives an outcome. Read [concurrent edits](../resources/stale-saves.md) for the resource's version source.

## See also

- How-to: [Run long actions in the background](queued-actions.md)
- How-to: [Let users undo](undo.md)
- Reference: [Action definitions and results](reference.md)
- Testing: [Test actions](../testing/actions.md)
