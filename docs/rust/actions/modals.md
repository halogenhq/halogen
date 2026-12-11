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

Collect stock quantities, a customer change or files before an action runs. Define the [action](write-an-action.md) first; its input struct supplies the typed keys of the modal's fields.

## Give the action an input

Derive `Input`, `Serialize` and `Deserialize` on the values the handler needs:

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

`ActionDefinition::schema` binds fields to those keys. The server validates the submission before it decodes the input and calls `handle`, and invalid values keep the modal open with each field's error. An action with no input uses `()`.

## Choose fields the modal supports [#know-what-a-modals-fields-can-do]

A modal's fields take [expressions](../forms/expressions.md), layouts and live hooks. Precognition validates the fields a request names without calling the handler, and valid input answers `204`. Its requests skip the action's counter and password confirmation, and have a throttle of their own.

An input struct has no database table, so the database's uniqueness rules are refused. Form actions belong to a resource's unsaved form and can't sit in an action's modal. Bulk and user menu actions take no upload fields. A relationship select reuses a matching relationship of the resource's form, which page and user menu actions don't have.

## Shape the modal

| Setting | Method | Result |
|---|---|---|
| Heading | `modal_heading`, `modal_heading_with` | Fixed text or text from the record |
| Description | `modal_description`, `modal_description_with` | The consequence, below the heading |
| Submit label | `modal_submit_action_label` | Names the operation |
| Icon and color | `modal_icon`, `modal_icon_color` | Marks the heading |
| Width | `modal_width` | Caps the container's width |
| Alignment | `modal_alignment` | Aligns the heading and the footer |
| Sticky edges | `sticky_modal_header`, `sticky_modal_footer` | Keeps the controls in view while scrolling |
| Outside click | `without_closing_by_clicking_away` | Leaves closing to the modal's controls |
| Side sheet | `slide_over`, `slide_over_position` | Opens from the chosen side |

A record's modal takes the action's label and the record's title by default, and a plain confirmation is medium width. Fields follow their container's width, so columns stack in a narrow dialog. Closing a modal with changes follows the panel's unsaved-changes setting.

## Fill the input from the record

`fill_with` returns the initial values from the record and the user:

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
            .fill_with(|order: &Order, _user: &User| ChangeCustomerInput {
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

The handler receives the submitted values after validation, never the initial fill. An action on no record can't fill from one.

## Reuse a relationship select

A customer select in a modal reuses the relationship and the scope of the resource's form:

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

The server checks each submitted key against the allowed options, so a key of a customer outside them doesn't widen the query.

## Upload files

Declare a file field and take its stored values in the action's input:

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

Record, resource and page actions upload under their own upload routes. [Upload storage](../deployment/files.md) configures disk access and retention. Permission to upload doesn't replace the action's authorization.

## Divide the input into steps

`steps` in place of `schema` gives a wizard:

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

The definition refuses both forms together. Every step fills the same typed input, and the server validates the whole submission before handling it.

## Offer another action in the footer

Implement `FooterAction<ParentInput>` on another record action to map the parent modal's current input to its own:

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

**Restock and activate** keeps its own authorization and validation, so the team chooses it without giving Restock two meanings. It runs at Restock's endpoint as `restock.restock-and-activate`.

As a record's modal opens, it loads each footer action's state on that record, as a row's actions have theirs:

| The footer action | In the footer |
|---|---|
| Hidden by `visible_with`, or denied | Left out |
| Disabled by `disabled_with` | Disabled, with its tooltip |
| Denied, with `authorization_tooltip` | Disabled, with the denial's text |
| Denied, with `authorization_notification` | Shown; choosing it toasts the denial |

Its run checks its authorization again.

## See also

- How-to: [Confirm before running](confirmation.md)
- Reference: [Action definitions and results](reference.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Test actions](../testing/actions.md)
