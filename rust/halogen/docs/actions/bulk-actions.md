# Bulk Actions

Run an action on every record your team selects, and report which ones stayed behind.

## Introduction

A bulk action runs on the records that your team selects in a list. They can ship twenty orders at once instead of opening each one.

Implement `BulkAction` for the resource. For each selected order, Halogen asks `authorize`, then calls `handle` if the user may ship it:

```rs title="src/admin/actions/mark_as_shipped.rs"
use halogen::{Action, ActionDefinition, BulkAction, Icon};
use laravel::auth::Access;

use crate::models::{Order, OrderPolicy, OrderStatus, User};

/// Hands every selected order that is still open to the carrier, and skips the
/// others.
#[derive(Action)]
pub struct MarkSelectedAsShipped;

impl BulkAction for MarkSelectedAsShipped {
    type Model = Order;
    type User = User;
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

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: &(),
    ) -> laravel::Result<()> {
        order
            .update()
            .status(OrderStatus::Shipped)
            .shipped_at(laravel::now())
            .await
    }
}
```

Orders that the user may not ship are skipped, and the others go through. The `deselect_records_after_completion` method clears the checkboxes at the end.

The button, the modal and the fields work as they do in [any other action](index.md).

## Adding the action to the list

Pass the type to `add` in `toolbar_actions`. Your list replaces the default one, so add **Delete** again if you want to keep it:

```rs title="src/admin/resources/orders.rs" preview="An orders list with one order selected, and a selection bar over the header offering Mark as shipped and Delete."
use halogen::action::{BulkActionGroup, BulkActions, DeleteBulkAction};

use crate::admin::actions::MarkSelectedAsShipped;
use crate::admin::resources::OrderResource;

pub fn toolbar_actions(
    actions: BulkActions<OrderResource>,
) -> BulkActions<OrderResource> {
    actions
        .add::<MarkSelectedAsShipped>()
        .group(BulkActionGroup::new().add::<DeleteBulkAction>())
}
```

When your team selects a record, a bar with the bulk actions covers the column names. Each action has a button of its own, even if you put it in a `BulkActionGroup`. Red actions come last. If there isn't room for all of them, the rest go in a **More** menu. To clear the selection, the user presses the cross or Escape.

### Limiting the selection

A list shows checkboxes when it has a bulk action. If a [row action reads the selection](#reading-the-selection-from-a-row), you may show them without one using `selectable` on the table.

By default, your team may select up to 1,000 records. You may change this using `max_selectable_records`. A page can't hold more records than the limit. If yours is below 100, choose smaller pages too:

```rs title="src/admin/resources/orders.rs"
use halogen::table::{Table, TextColumn};

use crate::models::Order;

fn table(table: Table<Order>) -> Table<Order> {
    table
        .columns([TextColumn::new(Order::number)])
        .selectable()
        .paginated([10, 25, 50])
        .max_selectable_records(50)
}
```

### Selecting every match

When someone selects a whole page, the bar offers to select every record that matches the search and filters. They may still leave some out. The action then runs on the records that match at that moment, not on those that matched when the page loaded.

If you change the list's filters in your code while someone has the page open, their filter may be gone. The action would then run on more records than they saw, so Halogen runs it on none and asks them to check the filters. The same happens with a filter that the user isn't allowed to see. A [script](../ai-and-api/http-api.md) that sends such a filter gets a `422` that names it.

You may remove the offer using `select_current_page_only` on the table. Your team may still select rows on several pages. See [Limiting bulk selection](../tables/sorting-and-pagination.md#limiting-bulk-selection) for an example.

## Checking each record

Halogen takes the records one by one, in the order they were selected. If every match is selected, it goes by their keys. It only runs the action on a record that the user can still see, and for which the action is visible, enabled and allowed.

If you turn on `database_transactions`, each record gets a transaction of its own, and access is checked again inside it.

If you use `requires_version`, a record that [changed since the user selected it](results-and-undo.md#requiring-the-version-the-user-saw) is skipped. This doesn't work when every match is selected.

:::warning
After 20 seconds, Halogen doesn't start on another record. It finishes the current one and leaves the rest as they were. If a run may take longer, [put it on the queue](queued-actions.md).

This limit doesn't apply when you [change all records or none](#changing-all-records-or-none) or [handle the selection in one call](#handling-the-selection-in-one-call).
:::

### Skipping a record

Your handler may find that a record needs nothing, or can't be changed. Return `Skip` to leave it out, or `Fail` to report a problem. Both take the reason:

```rs title="src/admin/actions/refund_selected.rs"
use halogen::{Fail, Skip};
use laravel::numeric::Decimal;

use crate::models::{Order, OrderStatus, User};

async fn handle(order: &mut Order, _user: &User, _input: &()) -> laravel::Result<()> {
    if order.status == OrderStatus::Pending {
        return Err(Skip("waiting for payment".into()).into());
    }
    if order.total == Decimal::from(0) {
        return Err(Fail("nothing to refund".into()).into());
    }
    order.update().status(OrderStatus::Cancelled).await
}
```

The toast groups the records by reason. It shows up to three reasons, with up to three records for each, and counts the others.

Any other error also counts as a failure. If it has a status such as `409`, its message is the reason.

### Understanding the result

Each selected record ends in one of four outcomes. You'll see these names in [events](../reference/events.md) and [tests](../testing/actions-and-accounts.md):

| Outcome | What happened |
|---|---|
| `Succeeded` | Your handler finished. |
| `Rejected` | A check refused the record, or your handler skipped it. |
| `Failed` | Your handler returned an error. |
| `NotAttempted` | The run stopped before this record, or its work was rolled back. |

### Changing the message

By default, the toast counts the records. You may set its title using `success_notification_title` for a run where every record went through, and `failure_notification_title` for one where some didn't:

```rs title="src/admin/actions/mark_as_shipped.rs"
use halogen::ActionDefinition;

use crate::models::Order;

fn definition(
    definition: ActionDefinition<Order, ()>,
) -> ActionDefinition<Order, ()> {
    definition
        .success_notification_title("The carrier has every order")
        .failure_notification_title("Some orders stayed behind")
}
```

The reasons still appear below the title. To change the default titles in the whole panel, [translate](../panels/languages.md) `bulk_actions.ran` and `bulk_actions.ran_and_skipped`.

## Changing all records or none

Sometimes a change should reach every record or none of them. For example, a sale should start for all its products at once. You may run the whole selection in one transaction using `atomic`:

```rs title="src/admin/actions/put_on_sale.rs" preview="A Put on sale modal for one selected product with a required Discount field in percent."
use halogen::form::TextInput;
use halogen::{Action, ActionDefinition, BulkAction, Fail, Icon, Input};
use laravel::auth::Access;
use laravel::numeric::Decimal;
use serde::{Deserialize, Serialize};

use crate::models::{Product, ProductPolicy, ProductStatus, User};

#[derive(Action)]
pub struct PutOnSale;

#[derive(Input, Serialize, Deserialize)]
pub struct PutOnSaleInput {
    pub percent: i32,
}

impl BulkAction for PutOnSale {
    type Model = Product;
    type User = User;
    type Input = PutOnSaleInput;

    fn definition(
        definition: ActionDefinition<Product, PutOnSaleInput>,
    ) -> ActionDefinition<Product, PutOnSaleInput> {
        definition
            .icon(Icon::Percent)
            .schema([TextInput::new(PutOnSaleInput::percent)
                .label("Discount")
                .required()
                .min_value(5)
                .max_value(70)
                .suffix("%")])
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
        product.update().sale_price(Some(price)).await
    }
}
```

If one product fails, Halogen takes back the discounts it already saved. A product that is only skipped or refused doesn't stop the others.

This only covers your database. It can't take back an email or a payment.

## Handling the selection in one call

If you need all the records together, for example to send one email to many customers, Implement `BulkCollectionAction` and add it with `add_collection`. The handler receives a list and returns one [result](results-and-undo.md):

```rs title="src/admin/actions/email_customers.rs"
use halogen::form::{TextInput, Textarea};
use halogen::{
    Action, ActionDefinition, ActionResult, BulkCollectionAction, Icon, Input,
};
use laravel::auth::Access;
use laravel::mail::{self, Message};
use serde::{Deserialize, Serialize};

use crate::models::{Customer, CustomerPolicy, User};

#[derive(Action)]
pub struct EmailCustomers;

#[derive(Input, Serialize, Deserialize)]
pub struct EmailCustomersInput {
    pub subject: String,
    pub message: String,
}

impl BulkCollectionAction for EmailCustomers {
    type Model = Customer;
    type User = User;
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
```

The list only holds the customers that this user may write to. All of them are in memory at once, so limit the selection if the records are large.

Your message is the whole toast, and it doesn't say how many records were left out. Without a message, the toast counts them as usual.

## Reading the selection from a row

An action on one record may also use the selection. For example, one product has the right category and your team wants to copy it to others. They select the others, then run the action on the product's own row.

You may put the selection in the action's input using `access_selected_records`:

```rs title="src/admin/actions/copy_category.rs"
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::models::{Product, ProductPolicy, User};

#[derive(Action)]
pub struct CopyCategoryToSelected;

#[derive(Input, Serialize, Deserialize)]
pub struct CopyCategoryInput {
    /// The selected products' slugs, within the products list's scope.
    pub products: Vec<String>,
}

impl Action for CopyCategoryToSelected {
    type Model = Product;
    type User = User;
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
```

:::warning
Halogen only checks access to the row's own product. Check each of the others yourself, as the example does.
:::

The input receives the keys used in the records' addresses, which are slugs here. In a page's header there's no list, so the selection is empty.

## Available methods

An action on a selection also has the [methods every action shares](index.md#available-methods) and the [methods for its modal](modals.md#available-methods).

| Option | Method | Does |
|---|---|---|
| Checkboxes | `selectable` | Show them on a table without a bulk action. |
| Limit | `max_selectable_records` | Change the limit of 1,000 records. |
| Current page | `select_current_page_only` | Remove the offer to select every matching record. |
| After the run | `deselect_records_after_completion` | Clear the selection. |
| One transaction | `atomic` | Change every record or none. |
| Version check | `requires_version` | Leave behind records that changed since they were selected. |
| Titles | `success_notification_title`, `failure_notification_title` | Change the toast's title. |
| Leaving out a record | `Skip`, `Fail` | Skip a record or report a problem, with a reason. |
| Selection in a row | `access_selected_records` | Give a record action the selected keys. |
| Adding | `add`, `add_collection`, `BulkActionGroup` | List bulk actions in the toolbar. |
