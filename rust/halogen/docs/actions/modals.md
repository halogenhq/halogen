# Modals

Ask your team to confirm an action, fill in a few fields or enter a password before it runs.

## Introduction

By default, an action runs as soon as someone presses it. You may open a modal first, to ask a question or to collect some values.

For example, your warehouse team receives products all day. This action asks how many arrived and adds them to the stock:

```rs title="src/admin/actions/restock.rs" preview="A Restock modal over the page of Pulse Sport Earbuds, with a Units received field measured in units and Add to stock and Cancel buttons."
use halogen::form::TextInput;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input, Width};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::models::{Product, ProductPolicy, User};

#[derive(Action)]
pub struct Restock;

#[derive(Input, Serialize, Deserialize)]
pub struct RestockInput {
    /// How many units arrived from the supplier.
    pub quantity: i32,
}

impl Action for Restock {
    type Model = Product;
    type User = User;
    type Input = RestockInput;

    fn definition(
        definition: ActionDefinition<Product, RestockInput>,
    ) -> ActionDefinition<Product, RestockInput> {
        definition
            .icon(Icon::PackagePlus)
            .schema([TextInput::new(RestockInput::quantity)
                .label("Units received")
                .required()
                .min_value(1)
                .max_value(10_000)
                .suffix("units")])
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
```

The modal opens because the action has a `schema`. If someone enters `0`, it stays open and shows the mistake beside the field.

## Asking for confirmation

To ask before an action runs, use `requires_confirmation`. The modal shows the action's name and the record's title. Say what the action does using `modal_description`, and name the button using `modal_submit_action_label`:

```rs title="src/admin/actions/cancel_order.rs" preview="A Cancel order confirmation for order 10265 with a line on what cancelling does and a red Cancel the order button beside Cancel."
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
use laravel::auth::Access;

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
        definition
            .icon(Icon::CircleX)
            .color(Color::Danger)
            .visible_with(|order: &Order| order.status.is_open())
            .requires_confirmation()
            .modal_description(
                "The customer gets no parcel, and the order leaves the open tabs.",
            )
            .modal_submit_action_label("Cancel the order")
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
        Ok(ActionResult::success(format!(
            "Order #{} cancelled.",
            order.number
        )))
    }
}
```

If the action has fields, you don't need this method, because your team already has to submit them.

The [built-in actions](built-in-actions.md) that delete records for good ask on their own. If someone selects every record that a list matches, they also have to type how many there are.

### Changing the heading

By default, the heading is the action's label and the record's title. You may write your own using `modal_heading`:

```rs title="src/admin/actions/cancel_order.rs" preview="A Cancel this order confirmation with a cancellation description and a red Cancel the order button."
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
use laravel::auth::Access;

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
        definition
            .icon(Icon::CircleX)
            .color(Color::Danger)
            .visible_with(|order: &Order| order.status.is_open())
            .modal_heading("Cancel this order?")
            .requires_confirmation()
            .modal_description(
                "The customer gets no parcel; the order leaves the open tabs.",
            )
            .modal_submit_action_label("Cancel the order")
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
        Ok(ActionResult::success(format!(
            "Order #{} cancelled.",
            order.number
        )))
    }
}
```

### Showing the record

If your team should check the record before they decide, you may show it in the modal using `content`. It takes the same [entries](../infolists/entries.md) as a View page:

```rs title="src/admin/actions/cancel_order.rs"
use halogen::entries::{Infolist, TextEntry};
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
use laravel::auth::Access;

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
        definition
            .icon(Icon::CircleX)
            .color(Color::Danger)
            .visible_with(|order: &Order| order.status.is_open())
            .modal_heading("Cancel this order?")
            .content(Infolist::new().components((
                TextEntry::new(Order::total).money("USD"),
                TextEntry::new(Order::shipping_country),
                TextEntry::new(Order::notes),
            )))
            .modal_submit_action_label("Cancel the order")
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
        Ok(ActionResult::success(format!(
            "Order #{} cancelled.",
            order.number
        )))
    }
}
```

The entries may only read the record's own columns. Relationships, counts and sums of related records and sections that load later don't work here. The action must run on one record.

### Marking an action as destructive

An AI assistant may run your actions through the [MCP server](../ai-and-api/mcp-server.md). You may tell it that an action is hard to take back using `destructive`:

```rs title="src/admin/actions/cancel_order.rs"
use halogen::{ActionDefinition, Color};

use crate::models::Order;

fn definition(
    definition: ActionDefinition<Order, ()>,
) -> ActionDefinition<Order, ()> {
    definition
        .color(Color::Danger)
        .requires_confirmation()
        .destructive()
}
```

This changes nothing in the panel.

## Collecting input

An action's fields are the ones you know from [forms](../forms/index.md). Write a struct for the values, derive `Input`, `Serialize` and `Deserialize` on it, and set it as the action's `Input`. Your handler receives the values once they're valid.

You may use layouts, [conditions](../forms/conditional-fields.md) and [validation rules](../forms/validation.md) as in any form. A select may find its options [as someone searches](../forms/select.md#search-on-the-server) or [from another field](../forms/select.md#options-that-depend-on-another-field). The server checks every value again when the action runs, including whether the select really offered it.

A few things need a resource's own form:

- An input has no table, so `unique` can't know where to look. Name the column with `unique_in` instead.
- [Form actions](../forms/form-actions.md) don't work in a modal.
- A select can't choose from a table there, so leave out `table_select`. It may [create and edit its options](../forms/relationship-select.md#where-a-select-may-open-a-form) in the actions of a resource and of a relation manager.

### Filling in the current values

Suppose an order went to the wrong customer. The modal should start with the customer it has. You may fill the fields from the record using `fill_with`. Your function receives the record and the signed-in user and returns the whole input:

```rs title="src/admin/actions/change_customer.rs"
use halogen::form::Select;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input, Width};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::models::{Customer, Order, OrderPolicy, User};

#[derive(Action)]
pub struct ChangeCustomer;

#[derive(Input, Serialize, Deserialize)]
pub struct ChangeCustomerInput {
    pub customer_id: i64,
}

impl Action for ChangeCustomer {
    type Model = Order;
    type User = User;
    type Input = ChangeCustomerInput;

    fn definition(
        definition: ActionDefinition<Order, ChangeCustomerInput>,
    ) -> ActionDefinition<Order, ChangeCustomerInput> {
        definition
            .icon(Icon::UserPen)
            .schema([Select::relationship(
                ChangeCustomerInput::customer_id,
                Customer::name,
            )
            .label("Customer")
            .searchable()
            .required()])
            .fill_with(|order: &Order, _user: &User| ChangeCustomerInput {
                customer_id: order.customer_id,
            })
            .modal_heading_with(|order: &Order| {
                format!("Move order #{}", order.number)
            })
            .modal_description_with(|order: &Order| {
                format!("Its total of ${} moves with it.", order.total)
            })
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
```

The heading and the description read the order too, using `modal_heading_with` and `modal_description_with`. All three methods need an action that runs on one record.

### Choosing a related record

The previous example uses a [relationship select](../forms/relationship-select.md). It offers the customers that this user can see in the customers resource, so you need a resource for that model. You may narrow the list using `scope`. The settings of the select on your order form don't apply here.

If there are only a few choices, you may list them yourself:

```rs title="src/admin/actions/change_customer.rs" preview="A Move order modal with an empty required Customer select and Change customer and Cancel buttons."
use halogen::form::Select;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input, Width};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::models::{Order, OrderPolicy, User};

#[derive(Action)]
pub struct ChangeCustomer;

#[derive(Input, Serialize, Deserialize)]
pub struct ChangeCustomerInput {
    pub customer_id: i64,
}

impl Action for ChangeCustomer {
    type Model = Order;
    type User = User;
    type Input = ChangeCustomerInput;

    fn definition(
        definition: ActionDefinition<Order, ChangeCustomerInput>,
    ) -> ActionDefinition<Order, ChangeCustomerInput> {
        definition
            .icon(Icon::UserPen)
            .schema([Select::new(ChangeCustomerInput::customer_id)
                .label("Customer")
                .options([
                    (2_i64, "Ethan Carter"),
                    (3_i64, "Poppy Turner"),
                    (9_i64, "Hugo Fontaine"),
                ])
                .required()])
            .modal_heading("Move order")
            .modal_description(
                "The order, its items and its total go to this customer.",
            )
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
```

Halogen accepts any choice you list, so leave out those that the user shouldn't pick.

### Uploading files

You may use a [file upload](../forms/file-upload.md) in a modal. This action adds up to eight photos to a product at a time:

```rs title="src/admin/actions/add_photos.rs" preview="An Add photos modal for Pulse Sport Earbuds with a drop zone that takes up to 8 files, and Add photos and Cancel buttons."
use halogen::form::FileUpload;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
use laravel::auth::Access;
use laravel::db::Json;
use serde::{Deserialize, Serialize};

use crate::models::{Product, ProductPolicy, User};

#[derive(Action)]
pub struct AddPhotos;

#[derive(Input, Serialize, Deserialize)]
pub struct AddPhotosInput {
    pub photos: Json<Vec<String>>,
}

impl Action for AddPhotos {
    type Model = Product;
    type User = User;
    type Input = AddPhotosInput;

    fn definition(
        definition: ActionDefinition<Product, AddPhotosInput>,
    ) -> ActionDefinition<Product, AddPhotosInput> {
        definition.icon(Icon::ImagePlus).schema([FileUpload::new(
            AddPhotosInput::photos,
        )
        .image()
        .disk("public")
        .directory("products")
        .required()
        .max_files(8)])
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
        product.update().images(images).await?;
        Ok(ActionResult::success("Photos added."))
    }
}
```

The limit applies to one submission. If the product has a limit of its own, check it in your handler.

Your own component may take files in a modal too. See [Uploading files in an action](../customization/custom-components.md#uploading-files-in-an-action).

Uploads don't work in bulk actions, queued actions, the user menu or the actions of a relation manager.

### Splitting the fields into steps

If there are many fields, you may ask for them a few at a time. Use `steps` in place of `schema`:

```rs title="src/admin/actions/take_phone_order.rs" preview="The first of two steps of a Take phone order modal for Poppy Turner, with Number and Total fields and Cancel and Next buttons."
use halogen::form::{DateTimePicker, Step, TextInput};
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input, ResourcePage};
use laravel::auth::Access;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::admin::resources::OrderResource;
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

impl Action for TakePhoneOrder {
    type Model = Customer;
    type User = User;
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

    async fn authorize(
        _user: &User,
        _customer: &Customer,
    ) -> laravel::Result<Access> {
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
```

**Next** checks the step before it opens the following one, and **Back** returns to the one before. After the last step, the server checks every step again and the handler runs once.

:::warning
This example lets everyone place an order. In your own action, ask your policy whether the user may create one.
:::

An action has either `steps` or a `schema`. The panel won't start with both.

## Customizing the modal

A modal has no icon until you choose one using `modal_icon`. The icon has the action's color, unless you set another using `modal_icon_color`. You may also change the width using `modal_width`. This confirmation is small and centered, with a green parcel:

```rs title="src/admin/actions/mark_as_shipped.rs" preview="A small Is the parcel packed? confirmation with a green parcel icon."
use halogen::{ActionDefinition, Color, Icon, Width};

use crate::models::Order;

pub fn definition(
    definition: ActionDefinition<Order, ()>,
) -> ActionDefinition<Order, ()> {
    definition
        .requires_confirmation()
        .modal_heading("Is the parcel packed?")
        .modal_description("The carrier collects it this afternoon.")
        .modal_icon(Icon::PackageCheck)
        .modal_icon_color(Color::Success)
        .modal_width(Width::Small)
}
```

By default, the width depends on what the modal holds:

- A confirmation is `md`.
- A modal with fields, content or a [second button](#adding-another-button-to-the-modal) is wider, at `2xl`.
- A [side sheet](#sliding-in-from-the-side) is `md`, even with fields.

A `Small` modal is centered.

If the fields, the heading or the description come from the record, the modal shows gray placeholders until they arrive.

### Sliding in from the side

A side sheet leaves part of the page in view. You may open the modal as one using `slide_over`:

```rs title="src/admin/resources/products.rs" preview="A Restock sheet along the right side of the page with a Units received field, and Cancel and Add to stock buttons at its foot."
use halogen::action::Actions;

use crate::admin::actions::Restock;
use crate::admin::resources::ProductResource;

pub fn record_actions(actions: Actions<ProductResource>) -> Actions<ProductResource> {
    actions.add_with::<Restock>(|action| action.slide_over())
}
```

### Keeping a long form usable

When a form is taller than the modal, its fields scroll between the heading and the buttons.

By default, a click outside closes the modal. You may prevent that using `without_closing_by_clicking_away`:

```rs title="src/admin/resources/customers.rs"
use halogen::action::Actions;

use crate::admin::actions::TakePhoneOrder;
use crate::admin::resources::CustomerResource;

fn record_actions(actions: Actions<CustomerResource>) -> Actions<CustomerResource> {
    actions.add_with::<TakePhoneOrder>(|action| {
        action.without_closing_by_clicking_away()
    })
}
```

**Cancel**, the close button and `Escape` still close it. If the user has changed a field, Halogen asks before it closes the modal. See [Drafts & Autosave](../forms/drafts-and-autosave.md#warning-before-leaving-a-form) to turn the question off.

## Adding another button to the modal

Sometimes a form can end in two ways. Here your team may add the stock, or add it and put the product on sale. You may show a second action beside the first using `extra_footer_action`:

```rs title="src/admin/actions/restock_and_activate.rs" preview="A Restock modal for Pulse Sport Earbuds with a required Units received field and Add to stock, Restock and activate and Cancel buttons."
use halogen::action::FooterAction;
use halogen::form::TextInput;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::models::{Product, ProductPolicy, ProductStatus, User};

#[derive(Action)]
pub struct Restock;

#[derive(Input, Serialize, Deserialize)]
pub struct RestockInput {
    pub quantity: i32,
}

impl Action for Restock {
    type Model = Product;
    type User = User;
    type Input = RestockInput;

    fn definition(
        definition: ActionDefinition<Product, RestockInput>,
    ) -> ActionDefinition<Product, RestockInput> {
        definition
            .icon(Icon::PackagePlus)
            .schema([TextInput::new(RestockInput::quantity)
                .label("Units received")
                .required()
                .min_value(1)
                .max_value(10_000)
                .suffix("units")])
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

impl Action for RestockAndActivate {
    type Model = Product;
    type User = User;
    type Input = RestockAndActivateInput;

    fn definition(
        definition: ActionDefinition<Product, RestockAndActivateInput>,
    ) -> ActionDefinition<Product, RestockAndActivateInput> {
        definition
            .icon(Icon::CircleCheck)
            .schema([TextInput::new(RestockAndActivateInput::quantity)
                .required()
                .min_value(1)])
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
```

When someone presses the second button, Halogen checks the first form and passes its values to `fill`. The second action opens with those values and has its own fields, policy and handler. Both modals close once it has run. It may have a footer action of its own.

The second action doesn't need a place in the row. It runs at the address of the first one, as `restock.restock-and-activate`.

## Asking for a password

Before a refund, you may want to be sure who is at the keyboard. You may make users confirm their identity using `requires_password_confirmation`. They enter their [password](../users/profile.md#password-confirmation), or use their second factor if they have one:

```rs title="src/admin/actions/refund_order.rs" preview="A Refund confirmation for order 10265 with the line The customer gets back what they paid, and a red Refund button."
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
use laravel::auth::Access;

use crate::models::{Order, OrderStatus, User};

/// Records a refund of what the customer paid, and closes the order.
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
            .modal_description("The customer gets back what they paid.")
            .requires_password_confirmation()
            .visible_with(|order: &Order| order.status != OrderStatus::Cancelled)
    }

    async fn authorize(user: &User, _order: &Order) -> laravel::Result<Access> {
        Ok(if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin refunds an order.")
        })
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        let note = format!("Refunded ${}.", order.total);
        order
            .update()
            .status(OrderStatus::Cancelled)
            .notes(Some(note))
            .await?;
        Ok(ActionResult::success(format!(
            "Order #{} refunded.",
            order.number
        )))
    }
}
```

This example doesn't contact a payment provider. It cancels the order and replaces the order's notes with the refunded amount.

When the user presses **Refund**, a dialog opens over the modal and asks who they are. A right answer runs the refund, with everything they typed in the modal. If they close the dialog, nothing runs and the modal stays as it was.

Halogen doesn't ask again for the next three hours. You may change that time using `password_confirmation` on the panel.

A JSON request from someone who hasn't confirmed gets the answer `423`. An MCP client gets `password_confirmation_required`.

## Available methods

An action also has the [methods for its button](index.md#available-methods).

| Option | Method | Does |
|---|---|---|
| Confirmation | `requires_confirmation` | Ask before the action runs. |
| Password | `requires_password_confirmation` | Ask users to confirm their identity. |
| Heading | `modal_heading`, `modal_heading_with` | Set the heading, or build it from the record. |
| Description | `modal_description`, `modal_description_with` | Set the text, or build it from the record. |
| Submit button | `modal_submit_action_label` | Name the button that runs the action. |
| Fields | `schema` | Add fields to the modal. |
| Steps | `steps` | Split the fields into steps. |
| Starting values | `fill_with` | Fill the fields from the record. |
| Record details | `content` | Show entries of the record. |
| Icon | `modal_icon`, `modal_icon_color` | Choose the icon and its color. |
| Width | `modal_width` | Choose the width. |
| Side sheet | `slide_over` | Open the modal from the side. |
| Clicks outside | `without_closing_by_clicking_away` | Keep the modal open. |
| Second button | `extra_footer_action` | Offer another action in the footer. |
| MCP warning | `destructive` | Tell an MCP client that the action is hard to take back. |
