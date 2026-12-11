---
title: Customize the Edit page
description: Choose save destinations and confirmations, arrange the edit form, lock records and save individual sections.
type: how-to
related:
  - resources/create-page
  - layouts/compose
  - resources/stale-saves
  - testing/resources
prerequisites:
  - resources
filament: CreateRecord, EditRecord
---

Give record editors an appropriate save destination, confirmation and form layout, and prevent saves when the record's state requires it.

Define the resource's [form](../forms/index.md) first. [The life of a write](../concepts/writes.md) explains the checks repeated on every save. Creation has its own [Create page guide](create-page.md).

## Choose save destinations

Redirect hooks return a `ResourcePage` using the model's route-key type. This save hook returns customer editors to List:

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
    fn edit_page_redirect(_customer: &Customer) -> ResourcePage<'_, i64> {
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

For Edit, implement `edit_page_redirect(record)` with the same return shape. Edit stays on the record by default. Set panel defaults when several resources should share a destination:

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

Resource hooks override those defaults. An unavailable destination falls back through Edit, View and Index. Section saves and autosaves remain on Edit.

## Word the save confirmation

Return a notification or suppress it with `None`:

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

`saved_notification` receives the saved record synchronously. The default is **Saved.** Messages sent from hooks appear alongside it. [Notification options](../notifications/reference.md) covers content and actions.

## Constrain the form [#narrow-a-short-form]

Limit card width in `form`:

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

Edit managers share this content column. View's read-only form also uses it; an infolist controls its own layout.

Edit lives at `/admin/orders/10263/edit`. Its action bar offers **Save changes** and **Cancel**, marks unsaved input and remains visible below long forms. `Cmd+S` or `Ctrl+S` saves. `without_sticky_form_actions` moves buttons below the form. A pending save shows progress and prevents duplicate submission.

## Add header actions

Replace `edit_header_actions` to expose record operations:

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

The default header has **View** and **Delete**. A replacement must include any defaults you want to retain. Header actions use their own authorization, while the form's save remains the primary operation. [Action placement](../actions/placing-actions.md) covers overflow and supported action kinds.

## Lock a record's form [#lock-a-records-form]

Return a reason from `form_locked` when the current state forbids form updates:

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

Edit and edit modals show read-only fields and the reason. Saving shortcuts and autosave are omitted. The server checks after authorization and before validation, returning `409` on refusal. Import updates fail their row.

The check repeats on the locked row inside the update transaction. Declaring the hook requires update transactions, even when the panel preference is off. It may be async and use the acting user. Policies continue to govern page access and deletion; custom actions authorize their own work.

## Save one section on its own

Put a `SaveSectionAction` in the section footer:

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

The request sends that section's fields and the record version through the normal update path, including validation, hooks and conflict checks. Other form edits remain unsaved. Use [drafts and autosave](../forms/drafts-and-autosave.md) when the workflow needs automatic persistence.

## Troubleshooting

A lock refusal means the record entered a state your hook excludes; reload to show its reason. A merge dialog means another writer changed the version; follow [concurrent edit handling](stale-saves.md) before retrying.


## See also

- How-to: [Keep drafts and autosave](../forms/drafts-and-autosave.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
