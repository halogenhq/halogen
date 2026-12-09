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

Collect an action's input in a modal, from a restock quantity to a phone order split across several steps.

Before you start: [Write an action](write-an-action.md) introduces the action implementation used here.

## Give the action an input

Define an input struct and bind modal fields to its typed keys:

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

`halogen::Input` supplies keys such as `RestockInput::quantity`. The input also derives `Serialize` and `Deserialize`. `ActionDefinition::schema` collects its fields, and `handle` receives the validated, decoded struct.

Validation uses the fields' rules. A decoding failure becomes a field error. Failed submissions leave the modal open with errors or a refusal toast, so the user can correct and resubmit. With `Input = ()`, there are no fields; the action runs immediately unless it [requires confirmation](confirmation.md).

## Choose fields the modal supports [#know-what-a-modals-fields-can-do]

Modal fields support form [conditions](../forms/conditions.md) and [live fields](../forms/live-fields.md). A live hook calls the action endpoint under the action's authorization. The boot check rejects these configurations:

| Configuration | Reason |
|---|---|
| `unique` | An input struct has no database table |
| A [relationship select](../forms/relationship-select.md) without a matching select in the resource form | The modal must reuse that select's column, title, query scope and policy |
| A relationship select on a page or user menu action | There is no resource form to supply its scope |
| A [form action](../forms/form-actions.md) | Form actions operate on create or edit form state |
| [File fields](#upload-files) on bulk or user menu actions | Those action kinds accept no uploads |

Layout follows the modal's container width. For example, `columns(2)` stacks fields when the modal is narrow. Repeaters start with `min_items` blank items, or `default_items` if larger.

Action endpoints support [Precognition](https://laravel.com/docs/precognition). They authorize and validate the requested fields without calling `handle`; valid input returns `204`. These requests skip action [rate limits](rate-limits.md) and password confirmation and have their own throttle of 60 per minute per user.

When the panel enables unsaved-changes alerts, a dirty modal asks before closing through Cancel, Escape, its close button or an outside click.

## Shape the modal

Set presentation options on the action definition:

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

Widths range from `Width::Small` through `SevenExtraLarge`, plus `Full`. Below 40 rem, dialogs become bottom sheets; slide-overs keep their side placement. Buttons share one row and overflow into **More**.

The submit button uses the action's color, including solid red for `Color::Danger`. A modal with fields initially focuses its heading unless a field requests `autofocus()`.

## Open the modal on the record

Fill fields from a record when the task starts with its existing values. This order action opens with the current customer selected:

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

Opening the modal requests the optional `actionModal` prop through a partial reload. Every opening loads the record again and checks access as the run does. A refusal shows a danger toast instead. The relationship select shares the scope of the order form's `Select::relationship(Order::customer_id, Customer::name)`.

| Method | Record-dependent content |
|---|---|
| `fill(\|record, user\| Input { .. })` | Initial values, replacing field defaults; relationship labels are resolved and hidden fields receive no fill |
| `modal_heading_with(\|record\| ..)` | Heading |
| `modal_description_with(\|record\| ..)` | Description |
| `content(Infolist::new().components((..)))` | Read-only entries above the fields; see [Confirm before running](confirmation.md#show-the-record-before-the-user-confirms) |

The boot check verifies `fill`'s user type. These methods require a single record; setting them on bulk, resource, page or user menu actions prevents boot.

## Upload files

Use a [`FileUpload`](../forms/file-upload.md) field to let the user attach files before submitting:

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

Each picked file uploads separately to `{panel}/uploads`. Its token is bound to the session, resource, action and field path. Upload authorization checks the action and the field's visibility and editability; a refusal returns `403`.

File fields accept fresh upload tokens. A stored path submitted in their place returns a field `422`. The run revalidates files and copies them to the configured disk and directory under random names. `handle` receives stored paths. Success retains those files; failure removes the copies while allowing the user to retry the uploads.

Uploads work from resource lists and record pages, and from schema page, custom page and dashboard headers. Relation manager and table widget file fields are locked; upload from the resource's pages instead. Bulk and user menu modals cannot contain file fields.

## Split the modal into steps

Use `steps` with `halogen::form::Step` to guide users through a longer task. This customer action takes a phone order and redirects to its edit page for items:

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

`steps` replaces `schema`; setting both panics while building the definition. **Next** validates that step through Precognition before advancing. The final step submits the action. Reopening starts at the first step.

## Offer another action in the footer

Provide an alternate task with `extra_footer_action::<A>()`. The alternate action implements `FooterAction<ParentInput>` to fill its input from the parent's validated values. Here **Restock and activate** also puts the product on sale:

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

Add `.extra_footer_action::<RestockAndActivate>()` to Restock's definition. The compiler checks the parent input and resource types.

Clicking the footer button validates the parent's input through Precognition and opens the alternate modal above it. Cancelling returns to the unchanged parent modal and restores focus to the footer button. Running the alternate closes both modals.

The alternate uses its own authorization, visibility and disabled state. Its endpoint combines the names, such as `restock.restock-and-activate`. Footer actions may nest, but repeating an action in a modal chain panics while building the definition.

## Troubleshooting

### The panel doesn't boot after I add a relationship select to a modal

Add a matching `Select::relationship` to the resource form, using the same column name and title column. If that scope does not suit the task, use a plain [`Select`](../forms/select.md) with explicit options.

### The modal shows a toast instead of opening

Check `authorize`, `visible` and `disabled` against the record and signed-in user. Opening record content requires the same access as running the action.

## See also

- How-to: [Confirm before running](confirmation.md)
- How-to: [Add inputs the record doesn't store](../forms/extra-inputs.md)
- Reference: [`Action` and `ActionDefinition`](reference.md#modal)
- Testing: [Test actions](../testing/actions.md)
