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

Let the team select records across a list and run one operation, with a report of which records succeeded, were skipped or failed.

Before you start: [Write an action](write-an-action.md) explains the record action a bulk operation follows.

## Write a bulk action

Implement `BulkAction<R>` to process each selected record. Shop ships selected orders with this action:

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

`handle` receives one mutable record and a reference to the shared input. It returns `laravel::Result<()>`; the panel builds the outcome summary. Input validation runs once for the selection.

Register the action in the resource's `toolbar_actions`:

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

The generator command `laravel make:halogen-action MarkSelectedAsShipped --resource OrderResource --bulk` creates a bulk action and its test. Use `BulkActionGroup` to place several bulk actions in one menu.

## Check and write each record [#how-a-bulk-run-goes]

The panel checks `authorize`, `visible` and `disabled` for every selected record. A refusal rejects that record and continues. A row is selectable when at least one bulk action allows it.

Records load in chunks of 100. With panel write transactions enabled, each record gets its own transaction: reload, lock, authorize again and call `handle`. Successful writes dispatch `halogen::events::BulkActionRan`. One record's failure does not roll back successful records.

During an HTTP request, processing stops between records after 20 seconds. Remaining records count as not attempted. [Queue the action](queued-actions.md) for longer work.

The selection remains after completion unless the definition calls `deselect_records_after_completion()`. Bulk actions cannot download files or contain [file fields](modals.md#upload-files).

## Use the selection bar

Selecting a row replaces the toolbar with a selection bar of the same height. The bar counts records and offers **Clear**, which empties the selection and returns focus to the table. Bulk buttons keep their declaration order and overflow into **More** as space narrows.

Shift-click selects the range from the last clicked checkbox. Selections persist across list pages. Changing search, column search, filters or tabs clears them.

After selecting the whole page, the bar offers every matching record when the total is known, exceeds the page size and fits `max_selectable_records`. Unticking records excludes them from that match. The count can read “498 of 500 orders matching are selected.” Modal headings identify the selection, such as **Mark as shipped (3 orders)**; bulk delete also counts its submit button, **Delete 3 orders**.

## Run on every matching record

The bulk endpoint, such as `/admin/orders/bulk-actions/mark-selected-as-shipped`, accepts two selection shapes:

| Shape | Meaning |
|---|---|
| `{ "keys": [..] }` | Explicit route keys, including rows selected on other pages |
| `{ "all": true, "except": [..] }` | All matches except excluded keys; query parameters carry search, column searches, filters and tab |

Both resolve inside the resource's query scope before record authorization. Excluded keys outside the scope are ignored without disclosing whether those records exist.

The default [`max_selectable_records`](../tables/layout.md) is 1,000. Exceeding it runs nothing and shows a danger toast such as “Select at most 1000 records at once.” The selection bar observes this limit, and the endpoint enforces it for other clients.

To ship pending orders to Spain except two awaiting customs forms, select the Pending tab, search for Spain, select every match and untick those two before running the action.

## Report each record's outcome

`BulkOutcome` contains a `RecordOutcome` for each selected key, in selection order:

| Outcome | Meaning |
|---|---|
| `Succeeded` | The handler completed and its writes remain |
| `Rejected(reason)` | The key was out of scope, access was refused, the version was stale, or the handler returned `Err(Skip("..".into()).into())` |
| `Failed(reason)` | The handler failed; `Err(Fail("..".into()).into())` supplies a reason, while other errors may have none |
| `NotAttempted(reason)` | Processing did not reach the record, or an [atomic rollback](#run-on-all-or-none) undid its work |

The toast counts outcomes and groups unsuccessful records by reason, naming up to three titles per group. For example: “Mark as shipped: done for 8, skipped 2.” Its status is success for all succeeded, warning for some succeeded and danger for none.

Set `success_notification_title` for complete success and `failure_notification_title` for any incomplete run. The grouped body remains. Clients can also read the `bulkOutcome` flash value.

## Run on the rows as the user saw them

Set `requires_version()` to compare each selected record with the list's `recordVersions`. A mismatch rejects that record before `handle` with “changed since you selected it”.

An all-matching selection carries no row versions. The selection bar disables this action with “Runs on the selected rows only.” The endpoint rejects it with “Select the records on this page: this action runs on the records as you saw them.”

## Run on all or none

Use `atomic()` when failures must roll back the selection. This product action applies a sale inside one transaction:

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

Each record gets a savepoint. `Skip` rolls back only that record. `Fail` or another error rolls back the entire run and marks the other records not attempted with the failure's reason. In this example a draft product prevents the sale, and the toast names it and the products left unprocessed.

Atomic runs open their transaction even when the panel disables transactions for other writes. Setting `atomic` or bulk notification titles on a record action panics during registration.

## Handle the selection in one call

Implement `BulkCollectionAction<R>` for work over the allowed records together, such as one email to several customers:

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

Register it with `add_collection::<A>()`. The panel resolves and authorizes the selection under the same limit as other bulk actions. With panel transactions enabled, it reloads and locks allowed records, authorizes again and calls `handle` once inside one transaction. An error rolls back the collection's writes; each successful record dispatches `BulkActionRan`.

The returned `ActionResult` supplies the toast instead of the count summary. Collection actions already process the selection in one call, so setting `atomic()` panics during registration.

## Read the selection from a record action

Use `access_selected_records` when one record supplies values for selected rows. This action copies a product's category to the selection:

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

The designated input field must be a `Vec` of the model's route-key type. Other types fail to compile. The endpoint removes out-of-scope keys and returns `422` if the selection exceeds `max_selectable_records`.

The row trigger stays disabled with “Select records first.” until rows are selected. Header actions receive an empty selection. Selection does not authorize writes: the handler must check policy access to every record it changes. Use `Table::selectable()` for checkboxes when no bulk action supplies selection.

## Test a bulk action

Use `call_bulk_action::<R, A>(keys, input)` for explicit keys, `call_bulk_action_on_matching` for the request's matches, or `call_bulk_action_on_matching_except` for matches minus exclusions. Apply searches and filters to the test request. Read `bulk_outcome()` or check an individual record with `assert_outcome(key, Outcome::Rejected)`. [Test actions](../testing/actions.md) has complete examples.

## See also

- How-to: [Run long actions in the background](queued-actions.md)
- How-to: [Let users undo](undo.md)
- Reference: [`BulkAction` and `BulkCollectionAction`](reference.md#bulkaction-and-bulkcollectionaction)
- Testing: [Test actions](../testing/actions.md)
