---
title: Ask for input in a modal
description: Collect and validate typed action input, fill it from a record, and configure files, steps and alternate footer actions.
type: how-to
related:
  - actions/confirmation
  - forms/extra-inputs
  - forms/validation
  - actions/reference
prerequisites:
  - actions
  - forms
filament: Action
---

Collect typed action input in a modal, whether users receive stock, attach files or take a phone order in steps.

Before you start: [Write an action](write-an-action.md) introduces the action implementation used in these samples.

## Give the action an input

Declare a typed input struct, then bind its keys to modal fields:

```rust,standalone_crate {title="src/admin/actions/restock.rs" preview="A Restock modal over the page of Pulse Sport Earbuds, with a Units received field measured in units and Add to stock and Cancel buttons."}
# use app::*;
use halogen::form::TextInput;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input, Width};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::admin::resources::ProductResource;
use crate::models::{Product, ProductPolicy, User};

#[derive(Action)]
pub struct Restock;

#[derive(Input, Serialize, Deserialize)]
pub struct RestockInput {
    /// How many units arrived from the supplier.
    pub quantity: i32,
}

impl Action<ProductResource> for Restock {
    type Input = RestockInput;

    fn definition(
        definition: ActionDefinition<Product, RestockInput>,
    ) -> ActionDefinition<Product, RestockInput> {
        definition
            .icon(Icon::PackagePlus)
            .schema((TextInput::new(RestockInput::quantity)
                .label("Units received")
                .required()
                .min_value(1)
                .max_value(10_000)
                .suffix("units"),))
            .modal_description("The units go on sale as soon as you add them.")
            .modal_submit_action_label("Add to stock")
            .modal_width(Width::Medium)
    }

    async fn authorize(user: &User, product: &Product) -> laravel::Result<Access> {
        Ok(ProductPolicy::update(user, product))
    }

    async fn handle(
        product: &mut Product,
        _user: &User,
        input: RestockInput,
    ) -> laravel::Result<ActionResult> {
        let stock = product.stock + input.quantity;
        product.update().stock(stock).await?;
        Ok(ActionResult::success(format!(
            "{} now has {stock} units.",
            product.name
        )))
    }
}
# fn main() {}
```

`halogen::Input` supplies keys such as `RestockInput::quantity`. Derive `Serialize` and `Deserialize` for the input too. `ActionDefinition::schema` defines the fields; `handle` receives the validated, decoded input.

Field rules validate submissions, and decoding failures become field errors. A failed submission keeps the modal open with errors or a refusal toast. Users can correct it and retry. With `Input = ()`, there are no fields, so the action runs immediately unless it [requires confirmation](confirmation.md).

## Choose fields the modal supports [#know-what-a-modals-fields-can-do]

Modal fields accept form [conditions](../forms/conditions.md) and [live fields](../forms/live-fields.md). Live hooks call the action endpoint under its authorization. These configurations fail the boot check:

| Configuration | Reason |
|---|---|
| `unique` | An input struct has no database table |
| A [relationship select](../forms/relationship-select.md) without a matching select in the resource form | The modal must reuse that select's column, title, query scope and policy |
| A relationship select on a page or user menu action | There is no resource form to supply its scope |
| A [form action](../forms/form-actions.md) | Form actions operate on create or edit form state |
| [File fields](#upload-files) on bulk or user menu actions | Those action kinds accept no uploads |

Layouts respond to the modal’s container width. For example, `columns(2)` stacks fields in a narrow modal. Repeaters begin with `min_items` blank items, or `default_items` when that is larger.

Action endpoints support [Precognition](https://laravel.com/docs/precognition): they authorize and validate the requested fields without calling `handle`. Valid input returns `204`. Precognition skips action [rate limits](rate-limits.md) and password confirmation, and uses a separate throttle of 60 requests per minute per user.

With unsaved-changes alerts enabled on the panel, a dirty modal asks before closing through Cancel, Escape, its close button or an outside click.

## Shape the modal

Set the modal’s presentation on the action definition:

| Method | Purpose | Default |
|---|---|---|
| `modal_heading` | Heading text | Action label plus record title, or selection count for a bulk action |
| `modal_description` | Text below the heading | Confirmation question for a plain confirmation; otherwise empty |
| `modal_submit_action_label` | Submit button text | Action label |
| `modal_icon` | Heading icon | Warning sign for danger actions; otherwise none |
| `modal_icon_color` | Heading icon color | Action color |
| `modal_width` | Maximum width as `halogen::Width` | `Medium` for confirmations and slide-overs; `TwoExtraLarge` for dialogs with fields, content or footer actions |
| `modal_alignment` | Header and button alignment as `halogen::schema::Alignment` | Centered at `Width::Small`; otherwise header at start and buttons at end |
| `sticky_modal_header`, `sticky_modal_footer` | Keep heading or buttons visible during scrolling | Off |
| `without_closing_by_clicking_away()` | Ignore outside clicks | Outside clicks close the modal |
| `slide_over()` | Open from the side | Centered dialog |
| `slide_over_position` | `SlideOverPosition::Start` or `End`, following writing direction | `End` |

Widths range from `Width::Small` to `SevenExtraLarge`, plus `Full`. Dialogs become bottom sheets below 40 rem; slide-overs retain their side placement. Buttons occupy one row, with overflow in **More**.

The submit button takes the action’s color; `Color::Danger` gives it a solid red fill. A modal containing fields initially focuses its heading unless a field calls `autofocus()`.

## Open the modal on the record

Use `fill` when input should start with record values. This order action opens with the existing customer selected and uses the order number in its heading:

```rust,standalone_crate {title="src/admin/actions/change_customer.rs"}
# use app::*;
use halogen::form::Select;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input, Width};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::admin::resources::OrderResource;
use crate::models::{Customer, Order, OrderPolicy, User};

#[derive(Action)]
pub struct ChangeCustomer;

#[derive(Input, Serialize, Deserialize)]
pub struct ChangeCustomerInput {
    pub customer_id: i64,
}

impl Action<OrderResource> for ChangeCustomer {
    type Input = ChangeCustomerInput;

    fn definition(
        definition: ActionDefinition<Order, ChangeCustomerInput>,
    ) -> ActionDefinition<Order, ChangeCustomerInput> {
        definition
            .icon(Icon::UserPen)
            .schema((Select::relationship(
                ChangeCustomerInput::customer_id,
                Customer::name,
            )
            .label("Customer")
            .searchable()
            .required(),))
            .fill(|order: &Order, _user: &User| ChangeCustomerInput {
                customer_id: order.customer_id,
            })
            .modal_heading_with(|order: &Order| format!("Move order #{}", order.number))
            .modal_description("The order, its items and its total go to this customer.")
            .modal_width(Width::Medium)
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::update(user, order).into())
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        input: ChangeCustomerInput,
    ) -> laravel::Result<ActionResult> {
        order.update().customer_id(input.customer_id).await?;
        Ok(ActionResult::success("Customer changed."))
    }
}
# fn main() {}
```

Every opening requests the optional `actionModal` prop in a partial reload, reloads the record and checks the action’s access. A refusal displays a danger toast. The relationship select shares the scope of `Select::relationship(Order::customer_id, Customer::name)` in the order form.

| Method | Record-dependent content |
|---|---|
| `fill(\|record, user\| Input { .. })` | Initial values, replacing field defaults; relationship labels are resolved and hidden fields receive no fill |
| `modal_heading_with(\|record\| ..)` | Heading |
| `modal_description_with(\|record\| ..)` | Description |
| `content(Infolist::new().components((..)))` | Read-only entries above the fields; see [Confirm before running](confirmation.md#show-the-record-before-the-user-confirms) |

The boot check verifies the user type accepted by `fill`. These methods need one record, so bulk, resource, page and user menu actions reject them at boot.

A task that starts with an empty selection can use explicit options and a static heading. This variant asks users to choose a customer without loading initial values from the order:

```rust,standalone_crate {title="src/admin/actions/change_customer.rs" preview="A Move order modal with an empty required Customer select and Change customer and Cancel buttons."}
# use app::*;
use halogen::form::Select;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input, Width};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::admin::resources::OrderResource;
use crate::models::{Customer, Order, OrderPolicy, User};

#[derive(Action)]
pub struct ChangeCustomer;

#[derive(Input, Serialize, Deserialize)]
pub struct ChangeCustomerInput {
    pub customer_id: i64,
}

impl Action<OrderResource> for ChangeCustomer {
    type Input = ChangeCustomerInput;

    fn definition(
        definition: ActionDefinition<Order, ChangeCustomerInput>,
    ) -> ActionDefinition<Order, ChangeCustomerInput> {
        definition
            .icon(Icon::UserPen)
            .schema((Select::new(ChangeCustomerInput::customer_id)
                .label("Customer")
                .options([
                    (2_i64, "Ethan Carter"),
                    (3_i64, "Poppy Turner"),
                    (9_i64, "Hugo Fontaine"),
                ])
                .required(),))
            .modal_heading("Move order")
            .modal_description("The order, its items and its total go to this customer.")
            .modal_width(Width::Medium)
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::update(user, order).into())
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        input: ChangeCustomerInput,
    ) -> laravel::Result<ActionResult> {
        order.update().customer_id(input.customer_id).await?;
        Ok(ActionResult::success("Customer changed."))
    }
}
# fn main() {}
```

## Upload files

Add a [`FileUpload`](../forms/file-upload.md) field when an action accepts attachments:

```rust,standalone_crate {title="src/admin/actions/add_photos.rs" preview="An Add photos modal for Pulse Sport Earbuds with a drop zone that takes up to 8 files, and Add photos and Cancel buttons."}
# use app::*;
use halogen::form::FileUpload;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
use laravel::auth::Access;
use laravel::db::Json;
use serde::{Deserialize, Serialize};

use crate::admin::resources::ProductResource;
use crate::models::{Product, ProductPolicy, User};

#[derive(Action)]
pub struct AddPhotos;

#[derive(Input, Serialize, Deserialize)]
pub struct AddPhotosInput {
    pub photos: Json<Vec<String>>,
}

impl Action<ProductResource> for AddPhotos {
    type Input = AddPhotosInput;

    fn definition(
        definition: ActionDefinition<Product, AddPhotosInput>,
    ) -> ActionDefinition<Product, AddPhotosInput> {
        definition
            .icon(Icon::ImagePlus)
            .schema((FileUpload::new(AddPhotosInput::photos)
                .image()
                .disk("public")
                .directory("products")
                .required()
                .max_files(8),))
    }

    async fn authorize(user: &User, product: &Product) -> laravel::Result<Access> {
        Ok(ProductPolicy::update(user, product))
    }

    async fn handle(
        product: &mut Product,
        _user: &User,
        input: AddPhotosInput,
    ) -> laravel::Result<ActionResult> {
        let mut images = product
            .images
            .clone()
            .map(|images| images.0)
            .unwrap_or_default();
        images.extend(input.photos.0);
        product.update().images(Some(Json(images))).await?;
        Ok(ActionResult::success("Photos added."))
    }
}
# fn main() {}
```

Files upload separately to `{panel}/uploads`. Each token belongs to the session, resource, action and field path. Upload authorization checks the action and whether the field is visible and editable. Denial returns `403`.

File fields accept fresh upload tokens; submitting a stored path instead returns a field `422`. The run revalidates uploads and copies them to the configured disk and directory with random names. `handle` receives stored paths. Success keeps the files. Failure removes the copies and leaves the uploads available for a retry.

Uploads work on resource lists and record pages, and in schema page, custom page and dashboard headers. File fields in relation manager and table widget actions are locked; upload from a resource page. Bulk and user menu modals reject file fields.

## Split the modal into steps

Provide `steps` with `halogen::form::Step` for a task that spans several stages. This customer action takes a phone order and redirects to its edit page to add items:

```rust,standalone_crate {title="src/admin/actions/take_phone_order.rs" preview="The first of two steps of a Take phone order modal for Poppy Turner, with Number and Total fields and Next and Cancel buttons."}
# use app::*;
use halogen::form::{DateTimePicker, Step, TextInput};
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input, ResourcePage};
use laravel::auth::Access;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::admin::resources::{CustomerResource, OrderResource};
use crate::models::{Customer, Order, User};

#[derive(Action)]
pub struct TakePhoneOrder;

#[derive(Input, Serialize, Deserialize)]
pub struct PhoneOrderInput {
    pub number: String,
    pub total: Decimal,
    pub shipping_country: String,
    pub placed_at: Timestamp,
}

impl Action<CustomerResource> for TakePhoneOrder {
    type Input = PhoneOrderInput;

    fn definition(
        definition: ActionDefinition<Customer, PhoneOrderInput>,
    ) -> ActionDefinition<Customer, PhoneOrderInput> {
        definition
            .icon(Icon::Phone)
            .steps([
                Step::new("Order").schema((
                    TextInput::new(PhoneOrderInput::number)
                        .prefix("#")
                        .required()
                        .max_length(20),
                    TextInput::new(PhoneOrderInput::total)
                        .prefix("$")
                        .required()
                        .min_value(0.0),
                )),
                Step::new("Shipping").schema((
                    TextInput::new(PhoneOrderInput::shipping_country)
                        .required()
                        .max_length(100),
                    DateTimePicker::new(PhoneOrderInput::placed_at).required(),
                )),
            ])
            .modal_submit_action_label("Place order")
    }

    async fn authorize(_user: &User, _customer: &Customer) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(
        customer: &mut Customer,
        _user: &User,
        input: PhoneOrderInput,
    ) -> laravel::Result<ActionResult> {
        let order = Order::create()
            .customer_id(customer.id)
            .number(input.number)
            .total(input.total)
            .shipping_country(input.shipping_country)
            .placed_at(input.placed_at)
            .await?;
        let edit = OrderResource::url(ResourcePage::Edit(&order.number))?;
        Ok(ActionResult::success("Order placed.").redirect(edit))
    }
}
# fn main() {}
```

`steps` replaces `schema`; defining both panics when building the action. **Next** validates the current step through Precognition before advancing. The final step submits. Opening the modal again starts at the first step.

## Offer another action in the footer

Register `extra_footer_action::<A>()` for an alternate task. The alternate implements `FooterAction<ParentInput>` to build its input from the parent’s validated values. **Restock and activate** also puts the product on sale:

```rust,standalone_crate {title="src/admin/actions/restock_and_activate.rs" preview="A Restock and activate modal for Pulse Sport Earbuds with a required Quantity field and Restock and activate and Cancel buttons."}
# use app::*;
# #[derive(halogen::Input, serde::Serialize, serde::Deserialize)]
# pub struct RestockInput {
#     pub quantity: i32,
# }
use halogen::action::FooterAction;
use halogen::form::TextInput;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::admin::resources::ProductResource;
use crate::models::{Product, ProductPolicy, ProductStatus, User};

#[derive(Action)]
pub struct RestockAndActivate;

#[derive(Input, Serialize, Deserialize)]
pub struct RestockAndActivateInput {
    pub quantity: i32,
}

impl Action<ProductResource> for RestockAndActivate {
    type Input = RestockAndActivateInput;

    fn definition(
        definition: ActionDefinition<Product, RestockAndActivateInput>,
    ) -> ActionDefinition<Product, RestockAndActivateInput> {
        definition
            .icon(Icon::CircleCheck)
            .schema((TextInput::new(RestockAndActivateInput::quantity)
                .required()
                .min_value(1),))
            .modal_description("The product goes on sale with these units.")
    }

    async fn authorize(user: &User, product: &Product) -> laravel::Result<Access> {
        Ok(ProductPolicy::update(user, product))
    }

    async fn handle(
        product: &mut Product,
        _user: &User,
        input: RestockAndActivateInput,
    ) -> laravel::Result<ActionResult> {
        let stock = product.stock + input.quantity;
        product
            .update()
            .stock(stock)
            .status(ProductStatus::Active)
            .await?;
        Ok(ActionResult::success(format!(
            "{} is on sale.",
            product.name
        )))
    }
}

impl FooterAction<RestockInput> for RestockAndActivate {
    type Resource = ProductResource;

    fn fill(
        _product: &Product,
        _user: &User,
        restock: RestockInput,
    ) -> RestockAndActivateInput {
        RestockAndActivateInput {
            quantity: restock.quantity,
        }
    }
}
# fn main() {}
```

Add `.extra_footer_action::<RestockAndActivate>()` to the Restock definition. The compiler checks that the resource and parent input types agree.

Clicking the footer button validates the parent input through Precognition and opens the alternate modal above it. Cancelling restores the parent and focuses that footer button. A successful alternate run closes both modals.

The alternate checks its own authorization, visibility and disabled state. Its endpoint combines action names, such as `restock.restock-and-activate`. Footer actions can nest, but repeating an action in the modal chain panics while building the definition.

## Troubleshooting

### The panel doesn't boot after I add a relationship select to a modal

Declare a matching `Select::relationship` in the resource form with the same column name and title column. If the task needs a different scope, use a plain [`Select`](../forms/select.md) with explicit options.

### The modal shows a toast instead of opening

Check `authorize`, `visible` and `disabled` for the record and signed-in user. Loading record content requires the same access as running the action.

## See also

- How-to: [Confirm before running](confirmation.md)
- How-to: [Add inputs the record doesn’t store](../forms/extra-inputs.md)
- Reference: [`Action` and `ActionDefinition`](reference.md#modal)
- Testing: [Test actions](../testing/actions.md)
