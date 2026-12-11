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

Collect typed input in an action modal to receive stock, attach files or take a phone order in steps.

Before you start: [Write an action](write-an-action.md) explains the action implementation these examples use.

## Give the action an input

Define an input struct and bind its typed keys to fields in the modal:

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

Deriving `halogen::Input` supplies keys such as `RestockInput::quantity`. Also derive `Serialize` and `Deserialize`. `ActionDefinition::schema` supplies the fields, and `handle` receives their validated and decoded values.

Field rules validate the submission; decoding failures become field errors. A failed submission keeps the modal open with errors or a refusal toast so the user can correct it. An action with `Input = ()` runs immediately unless it [requires confirmation](confirmation.md).

## Choose fields the modal supports [#know-what-a-modals-fields-can-do]

Use form [conditions](../forms/conditions.md) and [live fields](../forms/live-fields.md) in modals. Live hooks call the action endpoint under its authorization. The following configurations fail boot:

| Configuration | Reason |
|---|---|
| `unique` | An input struct has no database table |
| A [relationship select](../forms/relationship-select.md) without a matching select in the resource form | The modal must reuse that select's column, title, query scope and policy |
| A relationship select on a page or user menu action | There is no resource form to supply its scope |
| A [form action](../forms/form-actions.md) | Form actions operate on create or edit form state |
| [File fields](#upload-files) on bulk or user menu actions | Those action kinds accept no uploads |

Layouts follow the modal’s container width: `columns(2)` stacks fields in a narrow modal. Repeaters start with `min_items` blank items, or `default_items` when that count is larger.

Action endpoints accept [Precognition](https://laravel.com/docs/precognition) requests. They authorize and validate the requested fields without running `handle`, returning `204` for valid input. Precognition skips action [rate limits](rate-limits.md) and password confirmation and has its own throttle of 60 requests per minute per user.

When the panel enables unsaved-changes alerts, closing a dirty modal through **Cancel**, Escape, the close button or an outside click asks for confirmation.

## Shape the modal

Configure presentation on the action definition:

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

Widths run from `Width::Small` to `SevenExtraLarge`, with `Full` also available. Dialogs use bottom sheets below 40 rem; slide-overs keep their side placement. Footer buttons share a row, with excess buttons in **More**.

The submit button uses the action’s color, including a solid red fill for `Color::Danger`. A modal with fields initially focuses its heading unless a field sets `autofocus()`.

## Open the modal on the record

Use `fill` to start with values from the record. This action selects the order’s existing customer and includes its number in the heading:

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
            .fill_using(|order: &Order, _user: &User| ChangeCustomerInput {
                customer_id: order.customer_id,
            })
            .modal_heading_using(|order: &Order| format!("Move order #{}", order.number))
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

Opening the modal requests the optional `actionModal` prop through a partial reload. Halogen reloads the record and checks access; a refusal shows a danger toast. The relationship select shares the scope of `Select::relationship(Order::customer_id, Customer::name)` in the resource form.

| Method | Record-dependent content |
|---|---|
| `fill(\|record, user\| Input { .. })` | Initial values, replacing field defaults; relationship labels are resolved and hidden fields receive no fill |
| `modal_heading_using(\|record\| ..)` | Heading |
| `modal_description_using(\|record\| ..)` | Description |
| `content(Infolist::new().components((..)))` | Read-only entries above the fields; see [Confirm before running](confirmation.md#show-the-record-before-the-user-confirms) |

The boot check verifies the user type accepted by `fill`. Record-dependent methods require one record, so bulk, resource, page and user menu actions reject them at boot.

For a task that starts with an empty selection, use explicit options and a static heading:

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

Use a [`FileUpload`](../forms/file-upload.md) field in the action’s schema. This action appends uploaded photos to the product’s images:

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

Files upload separately to `{panel}/uploads`. The token belongs to the session, resource, action and field path. Upload authorization checks the action and the field’s visibility and editability; denial returns `403`.

File fields accept fresh upload tokens. A stored path submitted instead causes a field `422`. Running the action revalidates uploads and copies them to the configured disk and directory under random names. `handle` receives the stored paths. Success keeps those files; failure removes the copies and leaves the uploads available for retry.

Uploads work on resource lists and record pages, and in schema page, custom page and dashboard headers. Relation manager and table widget actions lock file fields; upload from a resource page. Bulk and user menu modals reject file fields.

## Split the modal into steps

Supply `steps` with `halogen::form::Step` to divide a task into stages. This customer action takes a phone order and redirects to the order’s edit page for its items:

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

`steps` replaces `schema`; declaring both panics when the action is built. **Next** validates the current step with Precognition before advancing. The last step submits the action. Reopening starts at the first step.

## Offer another action in the footer

Register `extra_footer_action::<A>()` on the parent action. The alternate action implements `FooterAction<ParentInput>` to construct its input from the parent’s validated values. This **Restock** modal offers **Restock and activate** beside **Add to stock**:

```rust,standalone_crate {title="src/admin/actions/restock_and_activate.rs" preview="A Restock modal for Pulse Sport Earbuds with a required Units received field and Add to stock, Restock and activate and Cancel buttons."}
# use app::*;
use halogen::action::FooterAction;
use halogen::form::TextInput;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::admin::resources::ProductResource;
use crate::models::{Product, ProductPolicy, ProductStatus, User};

#[derive(Action)]
pub struct Restock;

#[derive(Input, Serialize, Deserialize)]
pub struct RestockInput {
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
            .modal_submit_action_label("Add to stock")
            .extra_footer_action::<RestockAndActivate>()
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
        Ok(ActionResult::success("Stock added."))
    }
}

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

The compiler checks that the parent input and resource types agree. **Add to stock** increases the stock; **Restock and activate** also sets the product’s status to active.

Picking the extra footer button validates the parent’s input through Precognition, then opens the alternate modal above it. Cancelling returns to the parent and focuses the footer button. A successful alternate run closes both modals.

The alternate enforces its own authorization, visibility and disabled state. Its endpoint combines action names, such as `restock.restock-and-activate`. Footer actions may nest, but repeating an action in the modal chain panics during definition building.

## Troubleshooting

### The panel doesn't boot after I add a relationship select to a modal

Add a matching `Select::relationship` to the resource form with the same column name and title column. If the task needs another scope, use a plain [`Select`](../forms/select.md) with explicit options.

### The modal shows a toast instead of opening

Check the action’s `authorize`, `visible` and `disabled` rules for the record and signed-in user. Loading the modal’s record content requires the same access as running it.

## See also

- How-to: [Confirm before running](confirmation.md)
- How-to: [Add inputs the record doesn’t store](../forms/extra-inputs.md)
- Reference: [`Action` and `ActionDefinition`](reference.md#modal)
- Testing: [Test actions](../testing/actions.md)
