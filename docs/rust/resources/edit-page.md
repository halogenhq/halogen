---
title: Customize the Create and Edit pages
description: Choose save destinations and notifications, arrange form actions, lock forms, and save individual sections.
type: how-to
related:
  - layouts/compose
  - forms/drafts-and-autosave
  - resources/lifecycle-hooks
  - resources/stale-saves
  - actions/placing-actions
prerequisites:
  - resources
filament: CreateRecord, EditRecord
---

Configure save destinations, notifications and form behavior for the team's create and edit pages.

Before you start: define the resource's [form](../forms/index.md). A [simple resource](simple-resources.md) uses modals instead of these pages.

## Return to the list after a create

Choose the save destination with `create_page_redirect` or `edit_page_redirect`. Each returns a `ResourcePage` typed by the record's route key:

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

To apply a default across the panel, use `RedirectPage::Index`, `Edit` or `View`:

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

A resource function overrides that default. If the destination is unavailable to the user, Halogen tries Edit, View, then Index. **Create & create another** starts another create form. [Section saves](#save-one-section-on-its-own) and autosaves stay on Edit.

## Know the two pages

Create lives at `/admin/orders/create`; Edit lives at `/admin/orders/10263/edit`. Both use the resource's form. Sections form cards, and fields between sections share a card. [Relation managers](relation-managers.md) and [widgets](widgets.md) follow the edit form in the same column.

The action bar stays at the bottom of the viewport while the form extends below it. It offers **Create** or **Save changes**, plus **Cancel**, and marks unsaved changes. `Cmd+S` or `Ctrl+S` saves. `without_sticky_form_actions` places the buttons below the form instead. During a request, the save button shows progress and prevents duplicate submissions.

By default, creation opens Edit and an edit stays there. The toast names the operation and record, with a **View** link when permitted.

## Change the save's toast

Return an `Option<Notification>` from `created_notification` or `saved_notification`. `None` suppresses the toast:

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

These functions and redirect functions are synchronous functions of the saved record. [Toasts](../notifications/toasts.md) lists notification options.

## Narrow a short form

Set `max_width` in `form` to constrain its cards and the edit page's managers:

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

The read-only form on View uses that width too. An infolist has its own layout. [Lay out a form](../layouts/compose.md) covers sections, grids and container sizes.

## Add actions to the header

Use `create_header_actions`, `edit_header_actions` or `view_header_actions` for the corresponding page. This edit header offers a cancellation action:

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="The Edit page of order 10265 with a Cancel order button and a menu of more actions in its header, above the order’s Number field."}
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

The function replaces its page's defaults. Edit defaults to **View** and **Delete**; Create defaults to none. The example therefore leaves out **View**. Each record action uses its own authorization.

Edit's primary action is the form save, so header actions are outlined. **Delete** sits separately at the end of **More**. See [Place actions on pages](../actions/placing-actions.md).

## Lock a record's form

Return a reason from `form_locked` to prevent changes while a record is in a particular state:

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

The edit page and edit modals display read-only fields with the reason. Edit omits saving shortcuts and autosave. Updates return `409` with the reason after authorization and before validation; an [import](imports.md) update fails its row.

The check runs again on the locked row inside the update transaction. Declaring `form_locked` forces update transactions. The hook may be async and may use the acting user.

This lock governs form saves. Policies still govern page access and deletion; actions authorize themselves. Use [form expressions](../forms/expressions.md) for value-based disabling, or a [before-save hook](lifecycle-hooks.md) for a refusal involving a write.

## Save one section on its own

Put `SaveSectionAction` in a section's `footer_actions` to save its fields separately:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="The Edit page of Pulse Sport Earbuds with a Details section of its name and description, and a Pricing and inventory section with its own Save button."}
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

The section sends only its fields and the record version through the resource update path, including authorization, validation, hooks, [version checks](stale-saves.md) and notification. Other edits remain unsaved in the form.

## Troubleshooting

### Save does nothing and the toast says the form is locked

The record entered a state that `form_locked` refuses. Reload to display its reason above the fields.

### A save asks which value to keep

Another write changed the record after the form loaded. [Handle concurrent edits](stale-saves.md) explains the merge dialog.

## See also

- How-to: [Keep drafts and autosave](../forms/drafts-and-autosave.md)
- How-to: [Validate input](../forms/validation.md)
- Concept: [The life of a write](../concepts/writes.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
