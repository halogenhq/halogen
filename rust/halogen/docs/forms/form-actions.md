# Form Actions

Put a button beside a field or between fields to copy a value, fill an input or look up a record.

## Introduction

A form action is a button that works with the values in a form before anyone saves it. For example, you may put a button at the end of a product code that copies it to the clipboard.

Use `ClientAction::copy` to choose the value to copy, and `suffix_client_action` to place the button:

```rs title="src/admin/resources/products.rs" preview="A copy button at the end of the input holding AUD-1001."
use halogen::Icon;
use halogen::action::ClientAction;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::sku).suffix_client_action(
            ClientAction::copy("Copy SKU", Product::sku).icon(Icon::Copy),
        )])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name)])
    }
}
```

This action runs in the browser, without a request. If you need to look something up, [run the action on the server](#running-an-action-on-the-server).

## Filling a field from another field

Suppose your team should be able to fill in a product's slug from its name with one click. Pass the label, the field to fill, the field to read and the change to make to `ClientAction::set`.

The `link` method shows the action as a text link, and `hint_client_action` places it at the other end of the label's row:

```rs title="src/admin/resources/products.rs" preview="A Generate from name link beside the Slug label above aria-headphones, with Aria Wireless Headphones in the Name input."
TextInput::new(Product::name).required(),
TextInput::new(Product::slug).required().hint_client_action(
    ClientAction::set(
        "Generate from name",
        Product::slug,
        Product::name,
        Derive::Slug,
    )
    .link(),
),
```

Your team may still edit the slug afterwards. Halogen checks it when the form is saved. To fill in the slug as someone types the name, use a [derived value](text-input.md#filling-one-field-from-another) instead.

### Placing an action inside the input

To show the same action at the end of the input, give it an icon using `icon` and pass it to `suffix_client_action`:

```rs title="src/admin/resources/products.rs" preview="A Name input holding Aria Wireless Headphones and a wand button at the end of the Slug input."
TextInput::new(Product::name).required(),
TextInput::new(Product::slug)
    .required()
    .suffix_client_action(
        ClientAction::set(
            "Generate from name",
            Product::slug,
            Product::name,
            Derive::Slug,
        )
        .icon(Icon::WandSparkles),
    ),
```

To put an action before the value, use `prefix_client_action`:

```rs title="src/admin/resources/products.rs" preview="A Copy SKU button before the product code AUD-1001."
TextInput::new(Product::sku)
    .prefix_client_action(ClientAction::copy("Copy SKU", Product::sku)),
```

## Running an action on the server

Suppose your team chooses a customer while taking an order. You may give them a button that looks up the customer and fills in the shipping country.

Implement `FormAction` for the model that the form edits. The action has three parts:

- `definition` describes the button. Set its name using `label` and its icon using `icon`. The `icon_button` method shows the icon alone.
- `authorize` decides who may run the action. It receives the record on the edit page and `None` on the create page.
- `handle` does the work. Read a field using `get` and change one using `set`.

The `Input` of an action that asks for nothing is `()`.

```rs title="src/admin/actions/use_customer_country.rs"
use halogen::action::FormAction;
use halogen::form::FormState;
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;

use crate::models::{Customer, Order, OrderPolicy, User};

#[derive(Action)]
pub struct UseCustomerCountry;

impl FormAction<Order> for UseCustomerCountry {
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Use the customer's country")
            .icon(Icon::MapPin)
            .icon_button()
    }

    async fn authorize(
        user: &User,
        order: Option<&Order>,
    ) -> laravel::Result<Access> {
        Ok(match order {
            Some(order) => OrderPolicy::update(user, order).into(),
            None => OrderPolicy::create(user).into(),
        })
    }

    async fn handle(
        state: &mut FormState<Order>,
        _user: &User,
        _: (),
    ) -> laravel::Result<ActionResult> {
        let customer = match state.get(Order::customer_id) {
            Some(id) => Customer::find(id).await?,
            None => None,
        };
        let Some(customer) = customer else {
            return Err(laravel::abort_with(422, "Choose the customer first."));
        };
        state.set(Order::shipping_country, customer.country);
        Ok(ActionResult::none())
    }
}
```

If nobody chose a customer yet, the action asks your team to do so first. Otherwise the country appears in the form straight away. The order itself only changes when someone saves the form.

You may run server actions on the create and edit pages of a resource, and on a [page of your own](../panels/custom-pages.md) that submits a form.

### Adding the action to a field

Pass the type of the action to `suffix_action` to put its button at the end of an input:

```rs title="src/admin/resources/orders.rs" preview="Ethan Carter in the Customer select and a map pin button at the end of an empty Shipping country input."
TextInput::new(Order::shipping_country)
    .required()
    .max_length(100)
    .suffix_action::<UseCustomerCountry>(),
```

To put the button in the label's row instead, use `hint_action`:

```rs title="src/admin/resources/orders.rs" preview="Ethan Carter in the Customer select and a map pin button beside the Shipping country label."
Select::relationship(Order::customer_id, Customer::name)
    .label("Customer")
    .required(),
TextInput::new(Order::shipping_country).hint_action::<UseCustomerCountry>(),
```

Place each action once in a form. Halogen finds an action by its name, so the panel doesn't start if two of them have the same one.

## Asking for input

Some actions need an answer first. For example, your team may write a product code as a department and a number, which the shop puts together. Give the action fields using `schema`, as you would for a [record action](../actions/modals.md#collecting-input). A click opens them in a modal:

```rs title="src/admin/actions/compose_sku.rs" preview="A Compose the SKU dialog over the form, with a Department and a Number input and a Fill in the SKU button."
use halogen::action::FormAction;
use halogen::form::{FormState, TextInput};
use halogen::{Action, ActionDefinition, ActionResult, Input};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::models::{Product, ProductPolicy, User};

#[derive(Input, Serialize, Deserialize)]
pub struct ComposeSkuInput {
    pub department: String,
    pub number: i32,
}

/// Builds a product code from its department and its number.
#[derive(Action)]
pub struct ComposeSku;

impl FormAction<Product> for ComposeSku {
    type User = User;
    type Input = ComposeSkuInput;

    fn definition(
        definition: ActionDefinition<(), ComposeSkuInput>,
    ) -> ActionDefinition<(), ComposeSkuInput> {
        definition
            .label("Compose")
            .button()
            .modal_heading("Compose the SKU")
            .modal_submit_action_label("Fill in the SKU")
            .schema((
                TextInput::new(ComposeSkuInput::department)
                    .required()
                    .max_length(3)
                    .placeholder("AUD"),
                TextInput::new(ComposeSkuInput::number)
                    .required()
                    .min_value(1)
                    .max_value(9999),
            ))
    }

    async fn authorize(
        user: &User,
        _product: Option<&Product>,
    ) -> laravel::Result<Access> {
        Ok(ProductPolicy::create(user))
    }

    async fn handle(
        state: &mut FormState<Product>,
        _user: &User,
        input: ComposeSkuInput,
    ) -> laravel::Result<ActionResult> {
        let department = input.department.to_uppercase();
        state.set(Product::sku, format!("{department}-{:04}", input.number));
        Ok(ActionResult::none())
    }
}
```

The struct is the action's `Input`, and `handle` receives it as the last argument. The server checks the values against the rules of the fields first. If one is wrong, its message shows in the modal. To refuse a value from `handle`, return an `InvalidInput` with a message for its field. Once the action has run, the modal closes and the form shows what changed.

The fields work in the browser alone. You may use layouts, [conditions](conditional-fields.md) and [validation rules](validation.md), and a select with options that you list. The panel doesn't start if a field needs more:

- A select that finds its options in the database or in another field, and an icon picker.
- A file upload, a rich editor, and a Markdown editor whose toolbar attaches files.
- A field with `after_state_updated`, or a wizard step with `after_validation`.
- A field or a layout that a policy shows, using `visible_for` or `editable_for`.

## Asking for confirmation

You may ask your team to confirm an action using `requires_confirmation`. To explain what will happen, use `modal_heading` and `modal_description`.

In this example, the shop asks before it puts a product code in capitals. The `button` method shows the action as a button, `tooltip` explains it, and `prefix_action` places it before the code:

```rs title="src/admin/actions/normalize_sku.rs" preview="A confirmation asking Capitalize the SKU? above the product code aud-1001."
use halogen::action::FormAction;
use halogen::form::{Form, FormState, TextInput};
use halogen::{Action, ActionDefinition, ActionResult};
use laravel::auth::Access;
use laravel::rate_limit::Limit;

use crate::models::{Product, User};

#[derive(Action)]
pub struct NormalizeSku;

impl FormAction<Product> for NormalizeSku {
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Capitalize")
            .button()
            .tooltip("Convert the SKU to uppercase")
            .requires_confirmation()
            .modal_heading("Capitalize the SKU?")
            .modal_description("This replaces the letters in the SKU with capitals.")
            .authorization_tooltip()
            .rate_limit(Limit::per_hour(30))
    }

    async fn authorize(
        user: &User,
        _product: Option<&Product>,
    ) -> laravel::Result<Access> {
        Ok(if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin changes the catalog.")
        })
    }

    async fn handle(
        state: &mut FormState<Product>,
        _user: &User,
        _: (),
    ) -> laravel::Result<ActionResult> {
        if let Some(sku) = state.get(Product::sku) {
            state.set(Product::sku, sku.to_uppercase());
        }
        Ok(ActionResult::none())
    }
}

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components([TextInput::new(Product::sku).prefix_action::<NormalizeSku>()])
}
```

The `rate_limit` method limits how often a user may run the action. Here they may run it 30 times an hour.

To make sure of who is at the keyboard, use `requires_password_confirmation`. If the user hasn't [confirmed their password](../users/profile.md#password-confirmation) recently, a dialog over the form asks for it first:

```rs title="src/admin/actions/normalize_sku.rs"
pub fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
    definition
        .label("Capitalize")
        .requires_password_confirmation()
}
```

A form action can't open in a slide-over, have a second action in its modal's footer or a keyboard shortcut, run on a queue, change a table row early or ask for a record's version. For any of these, use a [record action](../actions/modals.md).

## Explaining why an action is unavailable

By default, Halogen hides an action that the user may not run. You may keep the button in view and say why it's refused:

- `authorization_tooltip` shows the reason in a tooltip, as in the example that asks for confirmation.
- `authorization_notification` shows it when someone clicks the button.

```rs title="src/admin/actions/normalize_sku.rs"
pub fn availability(
    definition: ActionDefinition<(), ()>,
    enabled: bool,
    catalog_locked: bool,
) -> ActionDefinition<(), ()> {
    definition
        .visible_with(move |_| enabled)
        .disabled_with(move |_| catalog_locked)
        .authorization_notification()
        .authorization_message("Only an admin changes the catalog.")
}
```

The reason is the message of your policy's denial. If the policy only answers no, set a message using `authorization_message`. Without either, the button stays hidden.

You may also show or disable the button with a function of your own, using `visible_with` and `disabled_with`. These functions receive `&()`, not the record, so check the record in `authorize`.

## Placing actions in a row

If an action belongs to several fields, you may give it a row of its own. Start with `FormActions::new`. Use `add` for a server action and `add_client` for one that runs in the browser:

```rs title="src/admin/resources/orders.rs" preview="Number, Customer and Shipping country above a row with the map pin button and a Copy order number button."
TextInput::new(Order::number).required(),
Select::relationship(Order::customer_id, Customer::name)
    .label("Customer")
    .required(),
TextInput::new(Order::shipping_country).required(),
FormActions::new()
    .add::<UseCustomerCountry>()
    .add_client(ClientAction::copy("Copy order number", Order::number)),
```

By default, the row spans every column of the form. You may change its place using `column_span`, `column_start` and `column_order`, as you would [on a field](fields.md#arranging-fields-in-columns). Here a copy button sits in the second column, beside the order number:

```rs title="src/admin/resources/orders.rs" preview="The Number input holding 10263 with Copy order number in the second column."
form.columns(2).components((
    TextInput::new(Order::number).column_span(1),
    FormActions::new()
        .add_client(ClientAction::copy("Copy order number", Order::number))
        .column_span(1)
        .column_start(2)
        .column_order(1),
))
```

### Showing the row when it's useful

The country button can't do anything until your team chooses a customer. Put the row in a [group](layout.md#grouping-fields) and give the group a [condition](conditional-fields.md) using `visible_when`:

```rs title="src/admin/resources/orders.rs"
Group::new()
    .visible_when(field(Order::customer_id).filled())
    .schema([FormActions::new().add::<UseCustomerCountry>()]),
```

To hide the row while a condition holds, use `hidden_when`. To leave it out of a page, use `hidden_on`.

## Available methods

For the other methods of a button, see [actions](../actions/index.md).

| Option | Method | Does |
|---|---|---|
| Server action | `FormAction` | Run an action on the current form values. |
| Definition | `definition`, `authorize`, `handle` | Describe the action, check access and run it. |
| Values | `get`, `set` | Read and update the form. |
| Browser action | `ClientAction::copy`, `ClientAction::set` | Copy a value or fill a field without a request. |
| Label row | `hint_action`, `hint_client_action` | Place an action beside the hint. |
| Start of input | `prefix_action`, `prefix_client_action` | Place an action before the value. |
| End of input | `suffix_action`, `suffix_client_action` | Place an action after the value. |
| Trigger | `label`, `icon`, `button`, `link`, `icon_button`, `tooltip` | Choose how the action appears. |
| Availability | `visible_with`, `disabled_with` | Show or disable the button with a function. |
| Denial | `authorization_tooltip`, `authorization_notification` | Explain a denial in a tooltip or notification. |
| Denial message | `authorization_message` | Explain a denial that has no message. |
| Input | `schema`, `Input` | Ask for values in a modal. |
| Confirmation | `requires_confirmation`, `modal_heading`, `modal_description` | Ask before making a change. |
| Identity | `requires_password_confirmation` | Ask who is running the action. |
| Frequency | `rate_limit` | Limit repeated runs. |
| Row | `FormActions::new`, `add`, `add_client` | Group actions between fields. |
| Row visibility | `hidden_on`, `visible_when`, `hidden_when` on a group | Hide the row on a page or under a condition. |
| Grid | `column_span`, `column_start`, `column_order` | Place the row in a grid. |
