# Editing Records

Change the Edit page, save a section on its own and handle two people editing the same record.

## Introduction

When someone opens a record for editing, Halogen checks the policy's `update` ability and fills the [resource's form](index.md) with the record's values. Create uses the same form, but you may [show different fields](../forms/conditional-fields.md) on each page.

By default, the Edit page offers **View** and **Delete** above the form. If the record's [tabs](record-pages.md) already lead to the View page, there is no **View** button. You may replace these actions using the `edit_header_actions` method. For example, your team may cancel an order while it's still open:

```rs title="src/admin/resources/orders.rs" preview="Order 10265 with a Cancel order button and a menu above the Number field."
use halogen::action::{Actions, DeleteAction};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;

use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::number).required().max_length(20)])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number).searchable()])
    }

    fn edit_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<CancelOrder>().add::<DeleteAction>()
    }
}

/// Cancels an order that hasn't shipped.
#[derive(Action)]
pub struct CancelOrder;

impl Action for CancelOrder {
    type Model = Order;
    type User = User;
    type Input = ();

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition.icon(Icon::CircleX).requires_confirmation()
    }

    async fn authorize(_user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(if order.status.is_open() {
            Access::allow()
        } else {
            Access::deny("Only a pending or processing order is cancelled.")
        })
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        order.update().status(OrderStatus::Cancelled).await?;
        Ok(ActionResult::success(format!(
            "Order #{} cancelled.",
            order.number
        )))
    }
}
```

Your list replaces the default one, so include **Delete** if you want to keep it. Here the policy checks the order's status before letting someone cancel it.

## Locking the form

Sometimes your team needs to open a record that nobody should change, such as a delivered order. The `form_locked` method returns the reason, which Halogen shows above a read-only form:

```rs title="src/admin/resources/orders.rs" preview="Order 10042 with a warning that it was delivered above read-only Shipping country and Notes fields."
use halogen::form::{Form, TextInput, Textarea};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::shipping_country)
                .required()
                .max_length(100),
            Textarea::new(Order::notes).rows(3),
        ))
    }

    async fn form_locked(order: &Order, _user: &User) -> Option<String> {
        let reason = match order.status {
            OrderStatus::Delivered => "This order was delivered, so it can't change.",
            OrderStatus::Cancelled => "This order was cancelled, so it can't change.",
            _ => return None,
        };
        Some(reason.to_owned())
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number).searchable()])
    }
}
```

Return `None` to let the user edit the order.

What if the order is delivered while someone is typing? Halogen checks the lock again when they save, and refuses the save with a `409` response. The lock only covers the form. [Actions](../actions/index.md) still check their own permissions.

## Saving one section

If your team often changes one part of a long form, you may give that section its own Save button. Add `SaveSectionAction` to the section's `footer_actions`:

```rs title="src/admin/resources/products.rs" preview="Pulse Sport Earbuds with a Save button beneath Price and Stock in the Pricing and inventory section."
use halogen::action::SaveSectionAction;
use halogen::form::{Form, RichEditor, Section, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            Section::new("Details").schema((
                TextInput::new(Product::name).required().max_length(255),
                RichEditor::new(Product::description),
            )),
            Section::new("Pricing & inventory")
                .columns(2)
                .footer_actions([SaveSectionAction])
                .schema((
                    TextInput::new(Product::price)
                        .prefix("$")
                        .required()
                        .min_value(0.0),
                    TextInput::new(Product::stock).min_value(0).suffix("units"),
                )),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name).searchable()])
    }
}
```

The button only saves the fields in its section. Halogen validates them, runs the [save hooks](lifecycle-hooks.md) and checks for [conflicting edits](#stale-saves). The page stays open and keeps what the user typed in the other sections.

## Adding your own buttons

You may add a button that saves the form with some fields set, such as **Publish** beside **Save**. See [drafts and publishing](drafts-and-publishing.md).

## Adjusting the form width

By default, a form is up to [48 rem wide](../forms/layout.md#limiting-the-width-of-the-form). You may change this using the `max_width` method:

```rs title="src/admin/resources/customers.rs" preview="A form for Ethan Carter with Name, Email and Country in a limited width."
form.max_width(Width::FourExtraLarge).components((
    TextInput::new(Customer::name).required().max_length(255),
    TextInput::new(Customer::email).email().required().unique(),
    TextInput::new(Customer::country).required().max_length(100),
))
```

The form width and the [position of the buttons](creating-records.md#arranging-the-form) apply to both Create and Edit.

## Choosing where to go after saving

By default, the Edit page stays open. To open another page, such as the list, use the `edit_page_redirect` method on the resource:

```rs title="src/admin/resources/customers.rs"
fn edit_page_redirect(_customer: &Customer) -> ResourcePage<'_, i64> {
    ResourcePage::Index
}

```

You may set the default for every resource using the `resource_edit_page_redirect` method on the panel. A resource's own choice wins over it:

```rs title="src/admin/mod.rs"
.resource_create_page_redirect(RedirectPage::View)
.resource_edit_page_redirect(RedirectPage::Index)
```

If the user opened the record from a list, they may press `J` to [open the next record](viewing-records.md#move-through-the-list) instead.

## Changing the confirmation

After a save, Halogen shows a notification. You may write your own. For example, a team that edits both drafts and published products may want to know when customers can see a change:

```rs title="src/admin/resources/products.rs" preview="A Product saved notification saying Pulse Sport Earbuds is live in the store."
pub fn saved(name: &str, active: bool) -> Notification {
    let body = if active {
        format!("{name} is live in the store.")
    } else {
        name.to_owned()
    };
    Notification::new("Product saved")
        .status(Status::Success)
        .body(body)
}
```

Return it from the `saved_notification` method, which receives the saved product. To show no notification at all, return `None`:

```rs title="src/admin/resources/products.rs"
fn saved_notification(product: &Product) -> Option<Notification> {
    Some(saved(
        &product.name,
        product.status == ProductStatus::Active,
    ))
}
```

## Saving automatically

The `autosave` method saves the form when the user stops typing. In this example, Halogen waits five seconds after the last change:

```rs title="src/admin/resources/products.rs"
use std::time::Duration;

use halogen::form::{Form, RichEditor, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name,
    autosave = Duration::from_secs(5)
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            RichEditor::new(Product::description),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name).searchable()])
    }
}
```

An [automatic save](../forms/drafts-and-autosave.md) runs the same checks as a manual one, but shows no success notification. It only works on Edit. On Create, the user still submits the form.

## Handling conflicting edits

Suppose Olivia and Sam both open the same order. Olivia adds a delivery note and saves first. Sam's form still shows the order as it was before.

When Sam saves, Halogen doesn't overwrite Olivia's note. If they changed different fields, the form combines their changes. If they both changed the note, Sam chooses **Keep mine** or **Use theirs**. An automatic save can ask the same question, and so can the window that [edits the option of a select](../forms/relationship-select.md#editing-the-chosen-record).

The **Delete** button of the page checks this too. If Olivia saved in the meantime, the order stays and Sam is asked to reload it.

### Counting saves

To notice another save, Halogen compares the record's `updated_at`. If the model has none, it compares a hash of the fields on the form. If the form edits related records, it compares their values too.

This is enough for most resources. But two quick saves can share the same `updated_at`, and a hash misses changes to values that aren't on the form.

If you need to notice every save, add a counter that starts at zero:

```rs title="database/migrations/2026_12_10_004001_add_lock_version_to_orders_table.rs"
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("orders", |table| {
            table.big_integer("lock_version").default(0);
        })
        .await
}
```

Add `lock_version: i64` to the model and point `version` at it:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{Form, TextInput, Textarea};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number,
    version = Order::lock_version
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number).required().max_length(20),
            Textarea::new(Order::notes).rows(3),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number).searchable()])
    }
}
```

Halogen adds one to the counter on each save. If other code changes the same record, it must do this too. Leave the counter out of the form. To show it to your team, add it to the infolist or the table.

### Checking a version in an action

An action can also depend on what the user saw. For example, someone who issues a refund should look at the order again if its total has changed. The `requires_version` method refuses the action if the record has changed since the page was loaded:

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

### Saving from your own code

Halogen's forms and tables send the version for you. If a form of your own saves to the panel, send `record.$version` in the `If-Match` header, exactly as you received it:

```js
const form = useForm({ notes: record.notes });

form.patch(url, { headers: { 'If-Match': record.$version } });
```

A save without the header gets a `428` and writes nothing. To write over whatever is there, send `*`. [Routes](../shared/routes.md#versions) has the other requests that need a version, such as the run of an action.

### Allowing one save to overwrite another

:::warning
With `without_version_check`, an older form may overwrite another person's changes. Only use this setting if the last save should win.
:::

If you added a counter, remove it from the resource before you turn off the check:

```rs title="src/admin/resources/customers.rs"
#[halogen::resource(model = Customer, policy = CustomerPolicy, record_title_attribute = Customer::name, without_version_check)]
```

### Testing a conflict

To test a conflict, submit two edits with the same version. Sam should see Olivia's note, and the database should still hold it:

```rs title="tests/conflicts.rs"
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_save_another_save_overtook_writes_nothing(
    app: Application,
) -> laravel::Result<()> {
    let olivia = User::factory().create().await?;
    let sam = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;
    let edit = app
        .halogen::<User>()
        .edit_url::<OrderResource>(&order.number);
    let opened = app
        .halogen()
        .edit::<OrderResource>(&order.number)
        .acting_as(&sam)
        .await
        .assert_halogen()
        .resource::<OrderResource>();

    app.halogen()
        .update::<OrderResource>(
            &order.number,
            opened
                .submitted()
                .set(Order::notes, Some("Gift wrap".to_owned())),
        )
        .acting_as(&olivia)
        .from(&edit)
        .await
        .assert_redirect_to(&edit);

    app.halogen()
        .update::<OrderResource>(
            &order.number,
            opened
                .submitted()
                .set(Order::notes, Some("Leave at the door".to_owned())),
        )
        .acting_as(&sam)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("conflict.theirs.notes", "Gift wrap");
    assert_eq!(
        Order::find_or_fail(order.id).await?.notes.as_deref(),
        Some("Gift wrap")
    );
    Ok(())
}
```

## Available methods

These methods control the Edit page and its saves.

| Option | Method | Does |
|---|---|---|
| Permission | `update` | Decide who may edit the record. |
| Header | `edit_header_actions` | Replace View and Delete. |
| Lock | `form_locked` | Explain why the form is read-only and refuse updates. |
| Section | `footer_actions`, `SaveSectionAction` | Save one section on Edit. |
| Own buttons | `save_buttons` on a form | Save the record with some fields set. |
| Width | `max_width` | Set the form's width. |
| Destination | `edit_page_redirect`, `resource_edit_page_redirect` | Choose a page for this resource or the panel. |
| Confirmation | `saved_notification` | Change or omit the notification. |
| Automatic saves | `autosave` | Save by itself, so many seconds after a change. |
| Conflicts | `version`, `without_version_check` | Use a counter or turn off version checks. |
| Action | `requires_version` | Check the version the user saw. |
