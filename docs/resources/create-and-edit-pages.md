---
title: Customize the Create and Edit pages
description: Choose where a save leads, narrow the form, add header actions, lock a record's form and save one section on its own.
type: how-to
related:
  - forms/layout
  - forms/drafts-and-autosave
  - resources/lifecycle-hooks
  - resources/stale-saves
  - actions/placing-actions
prerequisites:
  - resources
filament: CreateRecord, EditRecord
---

Shape the pages where the team creates and edits records, such as Shop's orders, which change until they are delivered and then stay as the customer received them.

Before you start: the resource has a form ([Forms](../forms/index.md)). A [simple resource](simple-resources.md) creates and edits in a modal over its list and has neither page.

## Know the two pages

The create page, at `/admin/orders/create`, and the edit page, at `/admin/orders/10263/edit`, both show the resource's form. The form spans the page's content width in cards: each section is a card, and each run of fields between sections shares one. The edit page's [relation managers](relation-managers.md) and [widgets](widgets.md) sit in the same column, with the same edges.

While the form runs past the bottom of the window, its buttons stay in a bar along that edge: **Create** or **Save changes**, and **Cancel**. The bar says "Unsaved changes" as soon as a value changes, and `Cmd+S` or `Ctrl+S` saves from inside any field. `without_sticky_form_actions` on the resource puts the buttons under the form instead. A save button shows a spinner while its request runs, and can't send the form twice.

A saved create opens the record's edit page, and a saved edit stays there, with a toast that names the record: "Order created" or "Order saved", the record's title as its body, and a **View** action when the user may view it.

## Return to the list after a create

`create_page_redirect` and `edit_page_redirect` choose where a save leads, from the saved record. They return a `ResourcePage` typed by the model's route key. The team types in wholesale customers from a spreadsheet one after another, so a created customer leads back to the list:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::ResourcePage;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl CustomerResource {
    fn create_page_redirect(_customer: &Customer) -> ResourcePage<'_, i64> {
        ResourcePage::Index
    }

    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name).searchable(),))
    }
}
# fn main() {}
```

For every resource of the panel at once, set the panel's default with `RedirectPage::Index`, `Edit` or `View`:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# use crate::models::User;
# use crate::policies::AdminPolicy;
use halogen::{Panel, RedirectPage};

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .resource_create_page_redirect(RedirectPage::View)
        .resource_edit_page_redirect(RedirectPage::Index)
}
# fn main() {}
```

A resource's own function wins over the panel's default. When the user may not open the page chosen, the save goes to the first of the edit page, the View page and the list that they may open. Some saves stay where they are whatever you choose: **Create & create another** returns to an empty create page, and a [section that saves alone](#save-one-section-on-its-own) and an [autosave](../forms/drafts-and-autosave.md) stay on the edit page.

## Change the save's toast

`created_notification` and `saved_notification` replace the toast with a `Notification` of your own, or with none when they return `None`. Whoever saves an active product learns that the store shows the change:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Notification, Status};

use crate::models::{Product, ProductPolicy, ProductStatus};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn saved_notification(product: &Product) -> Option<Notification> {
        let body = match product.status {
            ProductStatus::Active => {
                format!("{} is live: the store shows this version.", product.name)
            }
            _ => product.name.clone(),
        };
        Some(Notification::new("Product saved").status(Status::Success).body(body))
    }

    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required().max_length(255),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
# fn main() {}
```

Redirects and toasts are plain functions of the saved record, so neither is `async`. [Toasts](../notifications/toasts.md) covers the notification's options.

## Narrow a short form

A form of a few fields stretches across a wide screen. `max_width` keeps it to a width, and the edit page's relation managers narrow with it. In the resource's `form`:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
# use halogen::form::{Form, TextInput};
# use halogen::table::{Table, TextColumn};
# use crate::models::{Customer, CustomerPolicy};
use halogen::Width;

# #[halogen::resource(model = Customer, policy = CustomerPolicy)]
# impl CustomerResource {
fn form(form: Form<Customer>) -> Form<Customer> {
    form.max_width(Width::FourExtraLarge).components((
        TextInput::new(Customer::name).required().max_length(255),
        TextInput::new(Customer::email).email().required().unique(),
        TextInput::new(Customer::country).required().max_length(100),
    ))
}
#     fn table(table: Table<Customer>) -> Table<Customer> {
#         table.columns((TextColumn::new(Customer::name),))
#     }
# }
# fn main() {}
```

The width belongs to the form, so the View page reads at it too. [Lay out a form](../forms/layout.md) covers sections, grids and the columns a form takes by its container's size.

## Add actions to the header

`create_header_actions`, `edit_header_actions` and `view_header_actions` list each page's header actions. The edit page's header holds **View** and **Delete** unless the resource lists its own, and the create page's holds none. An order that hasn't left the warehouse can be cancelled from its edit page:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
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
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required().max_length(20),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }

    fn edit_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<CancelOrder>().add::<DeleteAction>()
    }
}

/// Cancels an order that hasn't shipped.
#[derive(Action)]
pub struct CancelOrder;

impl Action<OrderResource> for CancelOrder {
    type Input = ();

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition.icon(Icon::CircleX).requires_confirmation()
    }

    async fn authorize(_user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(match order.status.is_open() {
            true => Access::allow(),
            false => Access::deny("Only a pending or processing order is cancelled."),
        })
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        order.update().status(OrderStatus::Cancelled).await?;
        Ok(ActionResult::success(format!("Order #{} cancelled.", order.number)))
    }
}
# fn main() {}
```

The list you return replaces the default whole, so the edit page here has no **View**. A record action shows as the record's row would show it, under its own `authorize`. Since the form's **Save changes** is the page's primary action, every header action is outlined, and **Delete** ends the **More** menu, set apart. [Place actions on pages](../actions/placing-actions.md) lists every page's places.

## Lock a record's form

Some records stop changing once they reach a state, though the team still opens them. `form_locked` returns why the record's form is locked, or `None` while it may change. A delivered or cancelled order stays as it ended:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput, Textarea};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::shipping_country).required().max_length(100),
            Textarea::new(Order::notes).rows(3),
        ))
    }

    fn form_locked(order: &Order, _user: &User) -> Option<String> {
        let reason = match order.status {
            OrderStatus::Delivered => "This order was delivered, so it can't change.",
            OrderStatus::Cancelled => "This order was cancelled, so it can't change.",
            _ => return None,
        };
        Some(reason.to_owned())
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

While it returns a reason:

- the edit page shows every field read-only, under a warning that gives the reason, with no **Save changes**, no `Cmd+S` and no autosave;
- a simple resource's or a relation manager's edit modal shows the fields read-only under the reason;
- an update of the record answers `409` with the reason, after the policy and before anything is validated or written, so a save from a page opened before the lock ends in a toast that gives it;
- an [import](imports.md) row that would update the record fails with the reason.

The update asks again inside its transaction, on the row it holds locked, so a write that locks the form can't slip between the check and the save. A resource with `form_locked` runs every update in a transaction for that reason. `form_locked` may be `async`, and it receives the user, so a lock can spare an admin. It locks the form and nothing else: the policy still decides who opens the edit page and who deletes the record, and the record's actions run under their own `authorize`.

A form that locks itself from its own values, with no reason to give, uses `Form::disabled_when` ([Show, hide and disable fields](../forms/conditions.md)). A refusal that depends on what the user changed belongs in a `before_save` hook ([Run code before and after a write](lifecycle-hooks.md)).

## Save one section on its own

On the edit page, a section with `SaveSectionAction` among its `footer_actions` gets its own **Save** button under its fields. A product's price and stock change more often than its description, so the team saves them alone:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::action::SaveSectionAction;
use halogen::form::{Form, RichEditor, Section, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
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
                    TextInput::new(Product::price).prefix("$").required().min_value(0.0),
                    TextInput::new(Product::stock).min_value(0).suffix("units"),
                )),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
# fn main() {}
```

The button sends that section's fields alone, with the version the page opened at, through the same update as the page's save: its policy, validation, hooks, [version check](stale-saves.md) and toast. The other fields keep the user's changes, unsaved, and the page stays on the record.

## Troubleshooting

### Save does nothing and the toast says the form is locked

`form_locked` returned a reason for the record, perhaps after the page opened. Reload the page to see the reason above the fields.

### A save asks which value to keep

Someone else saved the record after you opened it. [Handle concurrent edits](stale-saves.md) explains the dialog.

## See also

- How-to: [Keep drafts and autosave](../forms/drafts-and-autosave.md)
- How-to: [Validate input](../forms/validation.md)
- Concept: [The life of a write](../core-concepts/writes.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
