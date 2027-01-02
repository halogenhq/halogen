# Results & Undo

Tell your team what an action did, send them somewhere, give them a file or a key, or let them take it back.

## Introduction

When an action finishes, your handler returns a result. The simplest one is a message, such as "Order #10265 cancelled." It appears as a toast in the corner of the page.

A toast may also have a body and a button. This one names the order, reminds your team to write to the customer and links to the customer's page:

```rs title="src/admin/actions/cancel_order.rs" preview="A toast saying Order #10265 cancelled, with the line Let the customer know why and an Open customer link."
use halogen::{
    Action, ActionDefinition, ActionResult, Notification, NotificationAction,
    ResourcePage,
};
use laravel::auth::Access;

use crate::admin::resources::CustomerResource;
use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[derive(Action)]
pub struct CancelOrder;
impl Action for CancelOrder {
    type Model = Order;
    type User = User;
    type Input = ();
    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition.requires_confirmation()
    }
    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::update(user, order).into())
    }
    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        order.update().status(OrderStatus::Cancelled).await?;
        let customer = CustomerResource::url(ResourcePage::Edit(&order.customer_id))?;
        Ok(ActionResult::success(cancelled(&order.number, customer)))
    }
}

pub fn cancelled(number: &str, customer_url: String) -> Notification {
    Notification::new(format!("Order #{number} cancelled."))
        .body("Let the customer know why.")
        .persistent()
        .actions([NotificationAction::new("Open customer").url(customer_url)])
}
```

`success` takes a text or a [notification](../panels/notifications.md). The `persistent` call keeps the toast open until someone closes it.

## Choosing the message

Not every run ends well. You may choose the message that fits:

- `danger` says that the action couldn't do its job. If the action has a window, it stays open with what the user typed, so they can correct it and try again, or cancel.
- `notify` lets you choose the status yourself.
- `none` says nothing.

```rs title="src/admin/actions/check_parcel.rs"
use halogen::{ActionResult, Notification, Status};

use crate::models::{Order, OrderStatus, User};

async fn handle(
    order: &mut Order,
    _user: &User,
    _input: (),
) -> laravel::Result<ActionResult> {
    Ok(match order.status {
        OrderStatus::Pending => {
            ActionResult::danger("The payment hasn't cleared yet.")
        }
        OrderStatus::Shipped => ActionResult::notify(
            Notification::new("The parcel is already on its way.")
                .status(Status::Info),
        ),
        _ => ActionResult::none(),
    })
}
```

If you return `none` from a page's `submit`, the page still says "Saved".

If you can't tell whether the work was done, such as when a payment provider doesn't answer, send a warning using `notify`. It closes the window, so nobody runs the action a second time by accident.

:::warning
A red toast doesn't undo what the handler already saved. To roll back, return an error and turn on `database_transactions` for the panel.
:::

### Reporting work that's half done

Suppose the card was charged, but the carrier couldn't print a label. Neither "done" nor "failed" is true. You may list what worked and what didn't using `partial`. Each step is a text, or an `ActionStep::new` with the text to show:

```rs title="src/admin/actions/ship_with_carrier.rs"
use halogen::ActionResult;
use halogen::action::ActionStep;

fn label_refused() -> ActionResult {
    ActionResult::partial(
        ["Charged the card"],
        [ActionStep::new("Printed the shipping label")
            .reason("The carrier's service is down")],
    )
}
```

The toast is a warning titled "Done in part". You may explain why a step failed using `reason`. Save enough on the order to print the label later without charging the card again.

If your own code receives a result, `is_partial` tells you whether some steps are missing.

## Opening a page afterwards

You may send the user to another page using `redirect`. For an address outside the panel, use `redirect_external`. To leave the panel open, add `open_in_new_tab`:

```rs title="src/admin/actions/take_phone_order.rs"
use halogen::{ActionResult, ResourcePage};

use crate::admin::resources::OrderResource;
use crate::models::Order;

fn open_the_order(order: &Order) -> laravel::Result<ActionResult> {
    let edit = OrderResource::url(ResourcePage::Edit(&order.number))?;
    Ok(ActionResult::success("Order placed.").redirect(edit))
}

fn open_the_carriers_site(order: &Order) -> ActionResult {
    ActionResult::success("Pickup booked.")
        .redirect_external(format!("https://carrier.example/track/{}", order.number))
        .open_in_new_tab()
}
```

Build addresses inside the panel with [resource links](../resources/labels-and-urls.md#linking). An external address must be a safe one, such as `https`. Any other scheme answers `500`.

## Downloading a file

If the action makes a file, call `downloads` in its definition and return `download`. This one writes a packing slip:

```rs title="src/admin/actions/download_packing_slip.rs"
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;
use laravel::http::Download;

use crate::models::{Order, OrderItem, Product, User};

#[derive(Action)]
pub struct DownloadPackingSlip;

impl Action for DownloadPackingSlip {
    type Model = Order;
    type User = User;
    type Input = ();

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition
            .label("Packing slip")
            .icon(Icon::Download)
            .downloads()
    }

    async fn authorize(_user: &User, _order: &Order) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        let items = OrderItem::query()
            .filter(OrderItem::order_id.eq(order.id))
            .get()
            .await?;
        let mut slip = format!(
            "Order,{}\nShip to,{}\n\nQuantity,SKU\n",
            order.number, order.shipping_country
        );
        for item in items {
            let product = Product::query()
                .filter(Product::id.eq(item.product_id))
                .first()
                .await?;
            let sku = product
                .map(|product: Product| product.sku)
                .unwrap_or_default();
            slip.push_str(&format!("{},{sku}\n", item.quantity));
        }
        let name = format!("packing-slip-{}.csv", order.number);
        Ok(ActionResult::download(Download::new(name, slip)))
    }
}
```

The browser first gets a link that works once and only for five minutes. Your handler runs when the browser follows it, after another access check. No toast appears.

A PDF, an image or a ZIP file goes into the same response. If you make PDFs with a library, pass its bytes to `Download::new`.

You may download from a record, a selection, and the header of a list, a page or a dashboard. It also works in a [relation manager](../resources/managing-relationships.md) and [on the queue](queued-actions.md#files), but not in the user menu or a form.

### Opening the file in the page

Your team may only want to read a file, such as an invoice. Call `openable` in place of `downloads`, and the file opens over the page:

```rs title="src/admin/actions/open_invoice.rs"
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;
use laravel::http::Download;
use laravel::storage;

use crate::models::{Order, User};

#[derive(Action)]
pub struct OpenInvoice;

impl Action for OpenInvoice {
    type Model = Order;
    type User = User;
    type Input = ();

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition.label("Invoice").icon(Icon::FileText).openable()
    }

    async fn authorize(_user: &User, _order: &Order) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        let disk = storage::disk("local")?;
        let path = format!("invoices/{}.pdf", order.number);
        if disk.missing(&path).await? {
            return Ok(ActionResult::danger("This order has no invoice yet."));
        }
        let name = format!("invoice-{}.pdf", order.number);
        Ok(ActionResult::download(Download::new(
            name,
            disk.get(&path).await?,
        )))
    }
}
```

It opens in the same viewer as the files of a record, where your team may also download it. The viewer shows [images, PDFs, audio and video](../infolists/file-entry.md#which-files-open). Any other type of file downloads instead.

### Where Halogen keeps the file

Halogen keeps the file of an action that opens it, runs in a relation manager or runs on the queue. Your handler then runs once, as soon as someone presses the button or the job starts, and not when the browser follows a link.

The file goes on the panel's [private disk](../production/queues-and-files.md#files). Only the person who ran the action gets a link to it, which works for about half an hour. The file stays there for a week, or for [the time you choose](../production/queues-and-files.md#keeping-exports-longer).

If that disk is a bucket, allow it in your [content security policy](../production/security.md#allowing-the-files-of-a-disk), so that images, audio and video open over the page.

### One file for a selection

To put several records in one file, use a [`BulkCollectionAction`](bulk-actions.md#handling-the-selection-in-one-call). This one lists what the warehouse needs to fetch for the selected orders:

```rs title="src/admin/actions/download_picking_list.rs"
use halogen::{Action, ActionDefinition, ActionResult, BulkCollectionAction, Icon};
use laravel::auth::Access;
use laravel::http::Download;

use crate::models::{Order, OrderItem, Product, User};

#[derive(Action)]
pub struct DownloadPickingList;

impl BulkCollectionAction for DownloadPickingList {
    type Model = Order;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Order>) -> ActionDefinition<Order> {
        definition
            .label("Picking list")
            .icon(Icon::Download)
            .downloads()
    }

    async fn authorize(_user: &User, _order: &Order) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(
        orders: &mut [Order],
        _user: &User,
        _input: &(),
    ) -> laravel::Result<ActionResult> {
        let mut list = String::new();
        for order in orders.iter() {
            let items = OrderItem::query()
                .filter(OrderItem::order_id.eq(order.id))
                .get()
                .await?;
            for item in items {
                let product = Product::find_or_fail(item.product_id).await?;
                list.push_str(&format!(
                    "{},{},{}\n",
                    order.number, product.sku, item.quantity
                ));
            }
        }
        if list.is_empty() {
            return Ok(ActionResult::danger("These orders have no items."));
        }
        Ok(ActionResult::download(Download::new(
            "picking-list.csv",
            format!("Order,SKU,Quantity\n{list}"),
        )))
    }
}
```

The file leaves out the orders that this user may not take, and a toast says how many. If none are left, there's no file.

Halogen checks each order again when the browser follows the link. If one of them was deleted or refused since, there's no file, and the toast says which one.

When there's nothing to write, return a message as this handler does. The user sees it in place of an empty file.

### A file from a header

An action on [no record](index.md#running-an-action-without-a-record) downloads the same way. This one goes in the header of the product list:

```rs title="src/admin/actions/download_stock_list.rs"
use halogen::action::ResourceAction;
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;
use laravel::http::Download;

use crate::admin::resources::ProductResource;
use crate::models::{Product, User};

#[derive(Action)]
pub struct DownloadStockList;

impl ResourceAction<ProductResource> for DownloadStockList {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Stock list")
            .icon(Icon::Download)
            .downloads()
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let mut list = "SKU,Stock\n".to_owned();
        for product in Product::query().order_by(Product::sku).get().await? {
            list.push_str(&format!("{},{}\n", product.sku, product.stock));
        }
        Ok(ActionResult::download(Download::new(
            "stock-list.csv",
            list,
        )))
    }
}
```

To download the rows of a list as your team filtered them, use an [export](../resources/exporting.md).

## Showing a value once

Some actions make a value that nobody should be able to read later, such as an API key or a private link. Call `reveals` in the definition and return `reveal` with a title and each value under its label:

```rs title="src/admin/actions/rotate_api_key.rs"
use halogen::{Action, ActionDefinition, ActionResult, RevealedValues};
use laravel::auth::Access;

use crate::models::{Customer, CustomerPolicy, User};

#[derive(Action)]
pub struct RotateApiKey;

impl Action for RotateApiKey {
    type Model = Customer;
    type User = User;
    type Input = ();

    fn definition(
        definition: ActionDefinition<Customer, ()>,
    ) -> ActionDefinition<Customer, ()> {
        definition
            .label("Rotate API key")
            .requires_confirmation()
            .reveals()
    }

    async fn authorize(user: &User, customer: &Customer) -> laravel::Result<Access> {
        Ok(CustomerPolicy::update(user, customer).into())
    }

    async fn handle(
        customer: &mut Customer,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        let key = rotate_key(customer).await?;
        Ok(ActionResult::reveal(
            RevealedValues::new("API key rotated")
                .description("Copy the key now. The old one stopped working.")
                .value("Key ID", key.id)
                .value("API key", key.secret),
        ))
    }
}
```

The values open in a dialog, each with a button that copies it. The dialog stays until the user presses **Done**, and no toast appears. Without a `description`, it says "Copy this now: it won't be shown again".

Halogen sends the values with the next page and keeps them nowhere else. The [activity log](../resources/activity-log.md) only says that the action ran. In your own database, store a hash of a key and not the key itself.

:::warning
Never put such a value in a toast, in [data](#returning-data) or in a [reported change](#reporting-changes-outside-the-record). Halogen may store those or send them to a script.
:::

Only the panel's pages run such an action, because nothing else can show the dialog. The [HTTP API](../ai-and-api/http-api.md), the [MCP server](../ai-and-api/mcp-server.md) and the assistant refuse it before your handler runs.

It works on a record, in the header of a list or a page, and on a selection that is [handled in one call](bulk-actions.md#handling-the-selection-in-one-call). It can't make a file or run [on the queue](queued-actions.md), and the panel's test refuses one that does.

## Running an action from a toast

A toast may offer the next step. For example, once a payment arrives, your team may want to ship the order. Use `run` on the toast's button with the resource, the action and the order's number:

```rs title="src/payments.rs"
use halogen::{Notification, NotificationAction, Status};

use crate::admin::actions::MarkAsShipped;
use crate::admin::resources::OrderResource;
use crate::models::Order;

fn payment_cleared(order: &Order) -> laravel::Result<()> {
    Notification::new(format!("Order #{} is paid", order.number))
        .status(Status::Success)
        .actions([NotificationAction::new("Mark as shipped")
            .button()
            .run::<OrderResource, MarkAsShipped>(&order.number)?
            .close()])
        .send()
}
```

This works for actions without fields, which don't [require a version](#requiring-the-version-the-user-saw). Halogen checks access and the rate limit when someone presses the button, not when you send the toast. To close the toast at the same time, use `close`.

## Returning data

If a script or an AI assistant runs your action, it may need more than a message. You may add values to the answer using `data`:

```rs title="src/admin/actions/book_pickup.rs"
use halogen::ActionResult;
use serde::Serialize;

#[derive(Serialize)]
struct Pickup {
    reference: String,
}

fn booked(reference: String) -> ActionResult {
    ActionResult::success("Pickup booked.").data(Pickup { reference })
}
```

The [HTTP API](../ai-and-api/http-api.md) and the [MCP server](../ai-and-api/mcp-server.md) include these values in their answer. The panel never shows them. The values must be ones that can be written as JSON. Otherwise, the answer is `500`.

:::warning
Anyone who may run the action through the API can read these values, so leave out anything private.
:::

In your own code, read them back with `data_value`.

### Reporting changes outside the record

Halogen compares the record before and after a run, so clients and the [activity log](../resources/activity-log.md) can see what changed. It can't see a change you make somewhere else, such as in a warehouse system. You may report that using `changed`:

```rs title="src/admin/actions/move_product.rs"
use halogen::ActionResult;
use halogen::action::changed;
use halogen::events::ActionChange;

async fn move_to(product: &Product, shelf: String) -> laravel::Result<ActionResult> {
    let before = move_stock(product, &shelf).await?;
    changed(ActionChange::new("shelf", "Shelf", before, shelf))?;
    Ok(ActionResult::success("Product moved."))
}
```

Pass four values to `ActionChange::new`: a name for your code, a label for people, the value before and the value after. The values may be anything that can be written as JSON. To hide both values, add `secret` to the change.

This only works while an action runs on one record, and returns an error anywhere else.

## Showing the change right away

By default, a row changes once the server answers. If you already know the outcome, you may show it at once using `optimistic`.

Start with `RowPatch::new` and call `set` for each column that changes. It takes the model's column and the value to show, and the two types must match:

```rs title="src/admin/actions/mark_as_shipped.rs"
use halogen::{Action, ActionDefinition, ActionResult, Icon, RowPatch};
use laravel::auth::Access;

use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[derive(Action)]
pub struct MarkAsShipped;

impl Action for MarkAsShipped {
    type Model = Order;
    type User = User;
    type Input = ();

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition
            .icon(Icon::Truck)
            .optimistic(RowPatch::new().set(Order::status, OrderStatus::Shipped))
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::ship(user, order))
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        order
            .update()
            .status(OrderStatus::Shipped)
            .shipped_at(laravel::now())
            .await?;
        Ok(ActionResult::success(format!(
            "Order #{} shipped.",
            order.number
        )))
    }
}
```

The row says **Shipped** as soon as someone presses the button. The server's answer then replaces it. If the action fails, the row goes back to what it was.

This works in lists, relation managers and table widgets. The action can't have fields or run on the queue. In a record's header there's no row to change. A column that shows Markdown or HTML waits for the server's answer.

Halogen doesn't check whether someone edited the record first. If that matters, add [a version check](#requiring-the-version-the-user-saw).

### Changing several rows

A bulk action works the same way. Only selected rows on the current page change, and only those the action may run on:

```rs title="src/admin/actions/mark_as_shipped.rs"
use halogen::{Action, ActionDefinition, BulkAction, Icon, RowPatch};
use laravel::auth::Access;

use crate::models::{Order, OrderPolicy, OrderStatus, User};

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
            .optimistic(RowPatch::new().set(Order::status, OrderStatus::Shipped))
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

If the server skips an order, its row shows the stored value again.

### Reading the current value

A switch such as "featured" depends on what the row shows. You may build the change from the record using `optimistic_with`:

```rs title="src/admin/actions/toggle_featured.rs"
use halogen::{Action, ActionDefinition, ActionResult, Icon, RowPatch};
use laravel::auth::Access;

use crate::models::{Product, ProductPolicy, User};

#[derive(Action)]
pub struct ToggleFeatured;

impl Action for ToggleFeatured {
    type Model = Product;
    type User = User;
    type Input = ();

    fn definition(
        definition: ActionDefinition<Product, ()>,
    ) -> ActionDefinition<Product, ()> {
        definition
            .icon(Icon::Star)
            .optimistic_with(|product: &Product| {
                RowPatch::new().set(Product::featured, !product.featured)
            })
    }

    async fn authorize(user: &User, product: &Product) -> laravel::Result<Access> {
        Ok(ProductPolicy::update(user, product))
    }

    async fn handle(
        product: &mut Product,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        let featured = !product.featured;
        product.update().featured(featured).await?;
        Ok(ActionResult::none())
    }
}
```

Halogen then also checks that nobody else changed the product in the meantime. If you call both methods, the last one counts.

### Requiring the version the user saw

Before a refund, the order should still be the one your team looked at. You may stop the action if someone changed it since using `requires_version`:

```rs title="src/admin/actions/refund_order.rs"
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
use laravel::auth::Access;

use crate::models::{Order, User};

#[derive(Action)]
pub struct RefundOrder;
impl Action for RefundOrder {
    type Model = Order;
    type User = User;
    type Input = ();
    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition
            .label("Refund")
            .icon(Icon::Undo2)
            .color(Color::Danger)
            .requires_confirmation()
            .requires_version()
    }
    async fn authorize(_user: &User, _order: &Order) -> laravel::Result<Access> {
        Ok(Access::allow())
    }
    async fn handle(
        _order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}
```

This example only shows the check. Its handler doesn't refund anything.

The user sees "The order has changed. Reload and try again." and may look again. A [bulk action](bulk-actions.md) skips orders that have changed and continues with the others.

The panel sends the version for you. A request from your own code must [send it too](../resources/editing-records.md#saving-from-your-own-code), or Halogen refuses it.

## Offering undo

If your action changes fields that are on the resource's form, Halogen can put them back for you. Call `undoable` in the definition:

```rs title="src/admin/actions/mark_as_shipped.rs"
use halogen::{Action, ActionDefinition, BulkAction, Icon, RowPatch};
use laravel::auth::Access;

use crate::models::{Order, OrderPolicy, OrderStatus, User};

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
            .optimistic(RowPatch::new().set(Order::status, OrderStatus::Shipped))
            .undoable()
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

The toast then has an **Undo** button. For this action, the form needs both the status and the shipping time, or only one of them comes back.

Only the person who ran the action can undo it. The offer works once and lasts ten minutes, or until the toast closes. After that, the answer is `404`.

Before it restores anything, Halogen checks that the user may update the record, that the values are still valid and that nobody changed the record since. In a selection, it restores the records it can and counts the others.

The records are restored in one transaction. If something unexpected fails, none of them change, and the user may try again within the same ten minutes. A [resource without a database table](../resources/custom-data-sources.md) saves each record on its own, so some may already be restored.

Hidden values, such as a password, can't come back. Halogen never keeps their old value.

If you turn off version checks, undo may overwrite a change someone made after the action. You do this using `without_version_check`.

Undo works for actions on a record or a selection. It isn't offered for an action [on the queue](queued-actions.md), or in a relation manager whose resource is nested under a parent.

### Writing your own undo

Halogen only restores the record's own form fields. It can't take back an email, a file, a password or a change to another record.

If cancelling an order also puts its items back in stock, you may write a second action that does the opposite. Pass it to `undo` on the result:

```rs title="src/admin/actions/cancel_order.rs"
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
use laravel::auth::Access;

use crate::models::{Order, OrderItem, OrderPolicy, OrderStatus, Product, User};

/// Calls off a pending order and puts its items back on the shelf.
#[derive(Action)]
pub struct CancelOrder;

/// Opens a cancelled order again and takes its items off the shelf.
#[derive(Action)]
pub struct ReopenOrder;

impl Action for CancelOrder {
    type Model = Order;
    type User = User;
    type Input = ();

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition
            .icon(Icon::CircleX)
            .color(Color::Danger)
            .visible_with(|order: &Order| order.status == OrderStatus::Pending)
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        if order.status != OrderStatus::Pending {
            return Ok(Access::deny("Only a pending order can be cancelled."));
        }
        Ok(OrderPolicy::update(user, order).into())
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        restock(order, 1).await?;
        order.update().status(OrderStatus::Cancelled).await?;
        Ok(ActionResult::success("Order cancelled.").undo::<ReopenOrder>())
    }
}

impl Action for ReopenOrder {
    type Model = Order;
    type User = User;
    type Input = ();

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition
            .label("Reopen")
            .icon(Icon::RotateCcw)
            .visible_with(|order: &Order| order.status == OrderStatus::Cancelled)
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        if order.status != OrderStatus::Cancelled {
            return Ok(Access::deny("Only a cancelled order can be reopened."));
        }
        Ok(OrderPolicy::update(user, order).into())
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        restock(order, -1).await?;
        order.update().status(OrderStatus::Pending).await?;
        Ok(ActionResult::success("Order reopened."))
    }
}

/// Puts each item of `order` back in stock, or with `-1` takes it out.
async fn restock(order: &Order, sign: i32) -> laravel::Result<()> {
    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .order_by(OrderItem::product_id)
        .get()
        .await?;
    for item in items {
        let mut product = Product::query()
            .filter(Product::id.eq(item.product_id))
            .lock_for_update()
            .first_or_fail()
            .await?;
        let stock = product.stock + sign * item.quantity;
        if stock < 0 {
            laravel::abort!(409, "There isn't enough stock to reopen this order.");
        }
        product.update().stock(stock).await?;
    }
    Ok(())
}
```

Add both actions to the resource, or to the relation manager whose rows offer the first. The second one must run on one record, without fields, a download or a [required version](#requiring-the-version-the-user-saw). Halogen checks its policy before showing the button and again when someone presses it.

If someone bought the items in the meantime, reopening stops with "There isn't enough stock to reopen this order." Turn on `database_transactions` so that the stock and the status change together.

If the action is also `undoable`, the toast offers your own action. The automatic undo would only put the fields back and leave the stock as it is.

### Restoring a deleted record

If your resource [keeps deleted records](../resources/deleting-records.md), the toast after a delete offers to restore the record to anyone who may. After a bulk delete, it restores the records together. You don't need to add anything for this.

If your team should be able to restore a record later, list `RestoreAction` too. See [Deleting and restoring](built-in-actions.md#deleting-and-restoring).

## Available methods

These methods build an action's result, its instant change and its undo.

| Option | Method | Does |
|---|---|---|
| Message | `success`, `danger` | Show a green or red toast. |
| Notification | `notify` | Show a notification of your own. |
| No message | `none` | Finish without a toast. |
| Unfinished work | `partial`, `ActionStep::new`, `reason` | List the steps that worked and those that didn't. |
| Reading a result | `is_partial`, `data_value` | Check for missing steps or read the data. |
| Next page | `redirect`, `redirect_external` | Open a page in the panel or outside it. |
| Another tab | `open_in_new_tab` | Open that page in a tab of its own. |
| File | `downloads`, `download` | Send a file. |
| File in the page | `openable` | Open the file over the page. |
| Values to copy | `reveals`, `reveal`, `RevealedValues::new`, `description`, `value` | Show values once, with a button that copies each. |
| Button in a toast | `NotificationAction::run`, `close` | Run an action from a toast. |
| Data | `data` | Add values for scripts and assistants. |
| Outside changes | `changed`, `ActionChange::new`, `secret` | Report a change Halogen can't see. |
| Instant change | `optimistic`, `optimistic_with` | Change the row before the server answers. |
| Columns to change | `RowPatch::new`, `set` | List the values the row shows. |
| Version check | `requires_version` | Stop if the record changed since the user saw it. |
| Automatic undo | `undoable` | Offer to restore the form's fields. |
| Your own undo | `undo` | Offer an action that does the opposite. |
