---
title: Act on many records
description: Run an action on the records selected in a list, one at a time or in one call, all or nothing, with a toast that reports each record's outcome.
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

Let the team select orders in the list, on one page or across pages, and ship them in one go, with a toast that says which went and why the others didn't.

Before you start: [Write an action](write-an-action.md) shows the record action a bulk action mirrors.

## Write a bulk action

A bulk action runs on each selected record. It implements `BulkAction<R>` as a record action implements `Action<R>`, except for `handle`, which returns `laravel::Result<()>` for its one record and takes the input by reference, since the panel validates the input once for the whole run. Shop ships a selection of orders with `MarkSelectedAsShipped`:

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

The resource lists it in `toolbar_actions`, alone or in a `BulkActionGroup`:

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

`laravel make:halogen-action MarkSelectedAsShipped --resource OrderResource --bulk` writes a bulk action and its test.

## How a bulk run goes

The panel authorizes every selected record on its own. A record that `authorize` denies, on which `visible` hides the action or `disabled` disables it, is rejected, and the run goes on with the next. A row can be selected at all only when it allows at least one of the table's bulk actions.

The run loads the selection 100 records at a time. On a panel that wraps its writes in transactions, each record gets a transaction of its own: the run reads the record again, locks it, authorizes it again, calls `handle`, and the record dispatches `halogen::events::BulkActionRan`. A record whose run fails leaves the others written.

A run during the request stops between two records once it has gone on for 20 seconds, within the timeout a proxy commonly gives a request, and counts the records it didn't reach as not attempted. A selection too long for that runs [on the queue](queued-actions.md) instead.

The selection stays after a run, so another bulk action can run on the same records, unless the action calls `deselect_records_after_completion()`. A bulk action's modal can't hold a [file field](modals.md#upload-files), and the action can't download a file.

## Use the selection bar

A list's bulk actions show nowhere until the user selects a row, so the toolbar never offers a button that can't run yet. A click on a row's checkbox selects it, and a shift-click selects every row between the one clicked last and this one. The selection holds across the list's pages, so the user can gather rows from several pages. A change to the search, a column search, a filter or the tab clears it, since its rows were picked from a list that has changed.

As soon as a row is selected, the selection bar takes the toolbar's place:

- It takes the toolbar's row and is exactly as tall, so the rows never shift as the user selects one.
- It counts the selection, and its **Clear** button deselects every row and returns the focus to the table.
- Once the whole page is selected, it offers to select every record the list matches, when the list knows how many it matches, they're more than the page shows, and they fit under the table's `max_selectable_records`. A row unticked after that leaves the match, and the bar counts what remains, as in "498 of 500 orders matching are selected."
- It holds the bulk actions as buttons while they fit, in the order of `toolbar_actions`, and in a **More** menu once the bar has no room, so the actions listed first stay one click away at any width.

A bulk action's modal names the selection it runs on, as in **Mark as shipped (3 orders)**, and the bulk delete's button gives the count: **Delete 3 orders**.

## Run on every matching record

The page sends the selection to the action's endpoint, `/admin/orders/bulk-actions/mark-selected-as-shipped`, in one of two shapes:

| Selection | Holds |
|---|---|
| `{ "keys": [..] }` | The route keys of the rows the user ticked, on any of the list's pages |
| `{ "all": true, "except": [..] }` | Every record the list matches, but the rows the user unticked after selecting every match. The query string carries the list's search, column searches, filters and tab. |

The server resolves either shape to route keys within the resource's query scope before it authorizes a single record. A key of `except` that the scope doesn't hold is ignored, so a run never tells whether such a record exists. A selection larger than the table's [`max_selectable_records`](../tables/layout.md), 1,000 unless set, runs on none of them, and a danger toast gives the maximum, as in "Select at most 1000 records at once." The selection bar keeps under that limit, and any other client meets the same refusal.

To ship every pending order to Spain but two that wait for a customs form, the team opens the **Pending** tab, searches "Spain", selects every match, unticks the two and runs **Mark as shipped**.

## Report each record's outcome

Every bulk run ends with a `BulkOutcome`, which holds a `RecordOutcome` for each selected key, in the order of the selection:

| Outcome | When |
|---|---|
| `Succeeded` | The action ran on the record, and its writes stay. |
| `Rejected(reason)` | The action didn't run on it: its key is outside the resource's scope, `authorize` denied it, `visible` hid it or `disabled` disabled it, the record changed since the user selected it, or `handle` returned `Err(Skip("..".into()).into())`. |
| `Failed(reason)` | `handle` failed on it and its writes rolled back: `Err(Fail("..".into()).into())` gives the reason, and any other error fails it without one. |
| `NotAttempted(reason)` | The run didn't reach it, or rolled it back with the rest of an [atomic](#run-on-all-or-none) run. |

The toast is drawn from these outcomes. Its title counts the run, as in "Mark as shipped: done for 8, skipped 2.", and its body groups the records the run didn't write by outcome and reason, naming up to three by their titles: "10263, 10271 skipped: Only a pending or processing order ships." It's a success when the action ran on every record, a warning when it didn't on some, and a danger when it ran on none. Two options title it yourself, while its body still lists the groups:

| Method | Titles the toast |
|---|---|
| `success_notification_title("..")` | When the run wrote every selected record |
| `failure_notification_title("..")` | When it didn't write some records |

The page receives the outcome in the flash as `bulkOutcome`, for anything that reads a run's outcome rather than its toast.

## Run on the rows as the user saw them

`requires_version()` makes a bulk action run on the selected records as the list showed them. The list's `recordVersions` prop holds the version of each row the action may select, the run sends back the versions of the selected rows, and a record whose version changed since is rejected before `handle` as "changed since you selected it". A selection of every matching record holds no versions, so the run refuses it with "Select the records on this page: this action runs on the records as you saw them.", and the selection bar disables the action, with the reason "Runs on the selected rows only."

## Run on all or none

`atomic()` runs a bulk action on every selected record or on none of them. The whole run takes one transaction, with a savepoint for each record. A `Skip` rolls back its own record alone, while a `Fail`, or any other error, rolls back the whole run: every other record, written already or not reached yet, is not attempted, for the same reason.

The shop launches a sale whole, so a discount reaches every selected product or none:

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

With a draft among the selection, the toast reads "The sale didn't start", and its body names the draft that failed and the products that weren't attempted, each with the draft's reason. An atomic action takes its transaction even on a panel whose other writes run without one. A record action that sets `atomic()` or a notification title panics while it is listed.

## Handle the selection in one call

A bulk collection action handles the selected records together, in one call, such as one email to every selected customer. It implements `BulkCollectionAction<R>`, and a resource lists it with `add_collection::<A>()`. Its `handle` receives every selected record the user may run it on, and returns an `ActionResult`, whose toast takes the place of the count:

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

The panel resolves and authorizes the selection as it does for a bulk action, under the same limit. It then reads the allowed records again, locks them, authorizes them once more and calls `handle` once, inside one transaction on a panel that wraps its writes. Each record dispatches `BulkActionRan`, and an error from `handle` rolls every record back. A collection action already runs once for the whole selection, so one that sets `atomic()` panics while it is listed.

## Read the selection from a record action

A record action can read the rows the user selected, for work that carries something from one record to others, such as filing the selected products under the category of the product whose row runs it. `access_selected_records` names a field of the input, a `Vec` of the model's route key type, which receives the selected rows' keys:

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

A field of any other type than a `Vec` of the route key doesn't compile. The run drops every key outside the resource's scope, and answers `422` when the list is longer than `max_selectable_records`. A page's header has no selection, so the field arrives empty there. In a row, the action stays disabled, with the reason "Select records first.", until the user selects some rows. Selecting a record authorizes nothing on it, so `handle` asks the policy about each record it writes. `Table::selectable()` gives checkboxes to a table whose records no bulk action could select.

## Test a bulk action

`halogen::testing` runs a bulk action on keys with `call_bulk_action::<R, A>(keys, input)`, on every match with `call_bulk_action_on_matching`, and on every match but some with `call_bulk_action_on_matching_except`, after the test request's search and filters. `bulk_outcome()` reads the outcome, and `assert_outcome(key, Outcome::Rejected)` checks one record's. [Test actions](../testing/actions.md) has the samples.

## See also

- How-to: [Run long actions in the background](queued-actions.md)
- How-to: [Let users undo](undo.md)
- Reference: [`BulkAction` and `BulkCollectionAction`](reference.md#bulkaction-and-bulkcollectionaction)
- Testing: [Test actions](../testing/actions.md)
