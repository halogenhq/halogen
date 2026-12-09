---
title: Ask for input in a modal
description: Give an action a typed input that its modal collects and validates, and shape the modal, open it on the record, upload files, split it into steps and offer footer actions.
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

Ask the user for what an action needs before it runs, such as how many units arrived when restocking a product, in a modal whose fields the server validates and decodes into a typed struct.

Before you start: [Write an action](write-an-action.md) shows the action type this page adds an input to.

## Give the action an input

An action's `type Input` is a struct that derives `halogen::Input`, `Serialize` and `Deserialize`. The derive gives each field a typed key, such as `RestockInput::quantity`, and the modal's fields take those keys in `schema((..))`, as a resource's form fields take a model's columns:

```rust,standalone_crate {title="src/admin/actions/restock.rs"}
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

The server validates the input by the fields' rules, as it validates a create form, decodes it into `RestockInput` and passes it to `handle`. A value that doesn't decode becomes its field's error. When a run fails, the modal stays open with the fields' errors or the error's toast, so the user corrects the input and sends it again.

An action whose `Input` is `()` has no fields: it runs as soon as the user clicks, or once they confirm when its definition calls [`requires_confirmation()`](confirmation.md).

## Know what a modal's fields can do

A modal's fields behave as a form's do, [conditions](../forms/conditions.md) and [live fields](../forms/live-fields.md) included: a live field's hook runs on the action's own endpoint, authorized as the run. A few rules hold, and the panel doesn't boot when a modal breaks one:

- No field can be `unique`, since an input has no table to check against.
- A [relationship select](../forms/relationship-select.md) offers what the resource's form offers in its select of the same column and title, so the two share one scope and one policy, and the resource's form must hold that select. Page and user menu actions belong to no resource, so their modals hold no relationship select.
- A modal holds no [form action](../forms/form-actions.md), which runs on a create or edit form's state.
- A bulk action's modal and a user menu action's hold no [file field](#upload-files), because those runs take no uploads.

The fields lay out by the modal's own width, as a section's do: a form with `columns(2)` sets two fields side by side in a wide modal and stacks them in a narrow one or on a phone. A repeater starts with `min_items` blank items, or `default_items` when that is more, as it does on a create form.

Every action's endpoint answers [Precognition](https://laravel.com/docs/precognition) requests. The server authorizes such a request as it would the run, validates the whole input or the fields the request names, and stops before `handle`, answering `204` when the input is valid. A Precognition request runs nothing, so it doesn't count against the [rate limit](rate-limits.md) and never asks for a password; Precognition requests have a throttle of their own, 60 a minute for each user.

On a panel with unsaved-changes alerts, a modal whose fields the user changed asks before it closes, through **Cancel**, Escape, the close button or a click outside.

## Shape the modal

The modal tells the user what the action does and what it runs on before they commit:

| Method | Sets | Default |
|---|---|---|
| `modal_heading` | The heading | The action's label, then the record's title for a record action, as in **Restock “Aria headphones”**, or the selection for a bulk action, as in **Mark as shipped (3 orders)** |
| `modal_description` | The text under the heading | "Are you sure you would like to do this?" in a [confirmation](confirmation.md); nothing in any other modal |
| `modal_submit_action_label` | The label of the button that runs the action | The action's label |
| `modal_icon` | The icon beside the heading | A warning sign for a danger action, none for any other |
| `modal_icon_color` | That icon's color | The action's own color |
| `modal_width` | The widest the modal grows, as a `halogen::Width` | `Width::Medium` for a confirmation or a slide-over, `Width::TwoExtraLarge` for a modal with fields, content or footer actions |
| `modal_alignment` | How the icon, heading, description and buttons align, as a `halogen::schema::Alignment` | Centered in a `Width::Small` modal; elsewhere, the header at the start and the buttons at the end |
| `sticky_modal_header`, `sticky_modal_footer` | Keeps the heading, or the buttons, in view while the body scrolls | The whole dialog scrolls |
| `without_closing_by_clicking_away()` | Keeps the modal open on a click outside it, for a form that would be costly to fill in twice | A click outside closes it |
| `slide_over()` | Opens the modal as a panel that slides in from the side, with its heading and buttons always in view | A dialog |
| `slide_over_position` | The side a slide-over enters from, `SlideOverPosition::Start` or `End`, which follow the page's writing direction | The end |

`modal_width` takes the panel's content widths, from `Width::Small` to `Width::SevenExtraLarge`, and `Width::Full`. From 40 rem up, a modal is a dialog centered in the window. Below that, as on a phone, every modal but a slide-over opens as a sheet from the bottom of the screen. The modal's buttons sit in one row, and those that don't fit move into a **More** menu.

The button that runs the action takes the action's color, so a `Color::Danger` action has a solid red button. A modal with fields puts the focus on its heading, unless a field sets `autofocus()`, so the user reads what the modal is for before reaching the first field.

## Open the modal on the record

A record action's modal can start from the record it opens for. As the modal opens, the page loads it through a partial reload of the page's `actionModal` prop, authorized as the run would be, so a user who may not run the action there gets a danger toast instead of the modal. The page loads it again each time the modal opens, since the record may have changed.

An order placed under a duplicate customer account moves to the right customer, starting from the current one:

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

The select offers the customers that the order form's `Select::relationship(Order::customer_id, Customer::name)` offers, with the same scope.

| Method | Shows |
|---|---|
| `fill(\|record, user\| Input { .. })` | The input the fields start from, in place of their defaults. A relationship select shows the label of the record it starts on, and a field the user may not see receives nothing. The user is the resource's user type, which the boot checks. |
| `modal_heading_with(\|record\| ..)` | The heading, worded for the record. |
| `modal_description_with(\|record\| ..)` | The text under the heading, worded for the record. |
| `content(Infolist::new().components((..)))` | The record's entries, read-only, above the fields. [Confirm before running](confirmation.md#show-the-record-before-the-user-confirms) shows one. |

Bulk, resource, page and user menu actions have no single record to show, so the panel refuses to boot when one of them sets these methods.

## Upload files

A [`FileUpload`](../forms/file-upload.md) in a modal uploads as one in a form does: each file on its own, to `{panel}/uploads`, as soon as the user picks it, answered with a token the modal submits in the file's place. The token belongs to the action alone: it binds to the session, the resource and the action, and the field's path.

```rust,standalone_crate {title="src/admin/actions/add_photos.rs"}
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

An upload asks the same questions as the run: the record must offer the action to the user, `authorize` must admit them, and the user must see and be able to change the field, or the upload answers `403`. A modal starts empty, so its file fields submit fresh uploads alone, and any other value, such as a stored file's path, is the field's `422`. The run checks each file against the field's rules again and copies it to the field's disk and directory under a random name before `handle` receives the stored paths. It keeps the copies once `handle` succeeds and deletes them when it fails, so the user can send the same uploads again.

Uploads belong to the actions on a resource's list and record pages, and to the header actions of a schema page, a custom page or a dashboard. A bulk action and a user menu action take none, and a file field in their modals keeps the panel from booting. A relation manager's actions and a table widget's rows show their file fields locked, so the user uploads from the resource's own pages.

## Split the modal into steps

`steps([..])` splits a long modal into a wizard of `halogen::form::Step`s, which the user fills in one after another. It takes the place of `schema((..))`, and a definition that sets both panics while it is built. **Next** sends the step's fields as a Precognition request and moves on once they are valid; the last step runs the action. The modal starts from the first step each time it opens.

From a customer's row, the team takes an order by phone, then opens it to add its items:

```rust,standalone_crate {title="src/admin/actions/take_phone_order.rs"}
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

## Offer another action in the footer

`extra_footer_action::<A>()` puts another record action beside the modal's submit button, which the user runs in place of this one. A click on it validates this modal's input with a Precognition request, then opens `A`'s modal over this one, starting from what `A`'s `FooterAction::fill` makes of that input.

Restock's modal offers **Restock and activate**, which also puts a draft product on sale:

```rust,standalone_crate {title="src/admin/actions/restock_and_activate.rs"}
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

Restock's definition offers it with `.extra_footer_action::<RestockAndActivate>()`. A footer action whose `FooterAction` names an input other than its parent's, or a resource other than its parent's, doesn't compile.

- When `A` runs, it closes both modals.
- When `A`'s modal closes without a run, this modal is as the user left it, and the focus goes back to `A`'s button.
- `A` is authorized by its own `authorize`, and runs at its parent's endpoint under a combined name, `restock.restock-and-activate`. The page shows it hidden or disabled as the record decides for `A`.
- `A` may have footer actions of its own, but a modal that would offer one action twice panics while it is built.

## Troubleshooting

### The panel doesn't boot after I add a relationship select to a modal

The modal's select needs its twin in the resource's form: a `Select::relationship` over a column of the same name with the same title column. Add it to the form, or pick from a plain [`Select`](../forms/select.md) whose options you build.

### The modal shows a toast instead of opening

Opening the modal is authorized as the run is. The record doesn't offer the action to this user, because `authorize`, `visible` or `disabled` says so.

## See also

- How-to: [Confirm before running](confirmation.md)
- How-to: [Add inputs the record doesn't store](../forms/extra-inputs.md)
- Reference: [`Action` and `ActionDefinition`](reference.md#modal)
- Testing: [Test actions](../testing/actions.md)
