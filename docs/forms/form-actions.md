---
title: Form actions
description: Actions inside a form that change its unsaved values, on the server with FormAction or in the browser with ClientAction.
type: reference
related:
  - actions/write-an-action
  - forms/live-fields
  - forms/content
  - testing/actions
prerequisites:
  - forms
  - actions
filament: Action
---

Form actions work with unsaved values: `FormAction` runs on the server, while `ClientAction` transforms or copies values in the browser.

![An order's shipping country with a map-pin button at the end of its input, and its tooltip, "Use the customer's country"](/previews/forms/form-actions.png)

## Usage

Define an action to fill an order's shipping country from its customer:

```rust,standalone_crate {title="src/admin/actions/use_customer_country.rs"}
# use app::*;
use halogen::action::FormAction;
use halogen::form::FormState;
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;

use crate::models::{Customer, Order, OrderPolicy, User};

#[derive(Action)]
pub struct UseCustomerCountry;

impl FormAction<Order> for UseCustomerCountry {
    type User = User;

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Use the customer's country")
            .icon(Icon::MapPin)
            .icon_button()
    }

    async fn authorize(user: &User, order: Option<&Order>) -> laravel::Result<Access> {
        Ok(match order {
            Some(order) => OrderPolicy::update(user, order).into(),
            None => OrderPolicy::create(user).into(),
        })
    }

    async fn handle(
        state: &mut FormState<Order>,
        _user: &User,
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
# fn main() {}
```

Attach it to the input:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::form::*;
use crate::admin::actions::UseCustomerCountry;
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> { form.components((

TextInput::new(Order::shipping_country)
    .required()
    .max_length(100)
    .suffix_action::<UseCustomerCountry>()
# ,)) }
# fn main() {}
```

The handler reads and changes typed `FormState`, as a [live hook](live-fields.md) does. Its returned patch updates the form. It does not write the record; the user's save validates and persists the values.

## Options

A form can display actions in these places:

| Method | Shows the action |
|---|---|
| `hint_action::<A>()` | On any field, as a link beside its hint, at the end of its label's row |
| `prefix_action::<A>()`, `suffix_action::<A>()` | On a `TextInput`, inside its box, before or after the value |
| [`Actions::new().add::<A>()`](#actions) | In a row of its own among the form's components |
| `Section::header_actions(..)` | Beside a [section's](section-and-fieldset.md#header_actions) heading |
| `Section::footer_actions(..)` | Under a section's components |
| `Callout::footer_actions(..)`, `Callout::control_actions(..)` | Under a [callout's](content.md#callout) description, or at the end of its heading's row |

Field and layout actions follow the visibility of their containing component.

## `FormAction`

Implement these items for a server action:

| Item | Does |
|---|---|
| [`type User`](#type-user) | The panel's user type |
| [`definition`](#definition) | How the action shows |
| [`authorize`](#authorize) | Whether the user may run it on this form |
| [`handle`](#handle) | Changes the form's state |

[`FormAction` on docs.rs](https://docs.rs/halogen/latest/halogen/action/trait.FormAction.html)

### `type User`

Names the panel user received by authorization and handling. A panel with a different user type fails boot.

### `definition`

Builds an `ActionDefinition<(), ()>` with its label, icon and trigger; see [`Action` and `ActionDefinition`](../actions/reference.md). Visibility and disabling closures receive `&()`.

A form action can request confirmation with `requires_confirmation`, `modal_heading` and `modal_description`. It cannot define input fields, `fill`, footer actions or key bindings; those configurations panic during form construction. `rate_limit` counts runs per user and record; see [Limit how often an action runs](../actions/rate-limits.md).

### `authorize`

Checks the user against the edited record, or `None` for Create and schema pages. Denied actions are hidden by default. `authorization_tooltip()` or `authorization_notification()` can instead expose the denial reason.

### `handle`

Patches form state and returns `ActionResult`. A toast displays on the page; a redirect navigates away; `ActionResult::none()` leaves the changed fields as the result. Client errors display their message in a danger toast, and validation errors display the first message. Input remains intact.

### Where a form runs its actions

Resource Create and Edit run actions at `{panel}/{resource}/form-actions/{name}`. Submitting [schema pages](../panels/schema-pages.md) use `{panel}/{page}/form-actions/{name}`.

Other contexts fail boot: action modals, relation managers, nested resources, record pages, dashboard filters and schema pages without `submit`. Item-level server actions in repeaters or builders panic during construction; use [client actions](#client-actions) there. Duplicate names within a form also fail boot.

Requests require authorization for the page's save and for the action. Resource edits resolve the record within its query scope. Patches can read only visible fields and change only editable fields.

## Actions

An `Actions` row places actions among fields and spans the parent grid by default:

| Method | Takes | Does |
|---|---|---|
| `new` | | An empty row |
| `add::<A>()` | a `FormAction` type | Adds a server action |
| `add_client` | `ClientAction<M>` | Adds a browser action |
| `column_span`, `column_start`, `column_order` | `Responsive` | Its place in its grid |

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
use halogen::action::ClientAction;
use crate::admin::actions::UseCustomerCountry;
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> { form.components((

Actions::new()
    .add::<UseCustomerCountry>()
    .add_client(ClientAction::copy("Copy order number", Order::number))
# ,)) }
# fn main() {}
```

Containing layouts hide the row with their other children.

[`Actions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Actions.html)

## Client actions

`ClientAction<M>` describes a typed browser transform. It needs no server authorization until the resulting values are submitted through the form's normal validation and access checks.

### `ClientAction::set`

Fills a text field from another using a `Derive` transform. It is disabled when its destination cannot be edited and omitted on View:

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
use halogen::action::ClientAction;
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> { form.components((

TextInput::new(Product::slug).hint_client_action(ClientAction::set(
    "Generate from name",
    Product::slug,
    Product::name,
    Derive::Slug,
))
# ,)) }
# fn main() {}
```

### `ClientAction::copy`

Copies a field's value to the clipboard and confirms with a toast.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
use halogen::Icon;
use halogen::action::ClientAction;
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> { form.components((

TextInput::new(Product::sku)
    .suffix_client_action(ClientAction::copy("Copy SKU", Product::sku).icon(Icon::Copy))
# ,)) }
# fn main() {}
```

### The trigger

The label's kebab-case form supplies the action name. Configure `label`, `icon`, `color`, `tooltip`, `button()`, `link()` or `icon_button()`. Icon-only triggers retain accessible labels.

Fields use `hint_client_action`; text inputs also offer prefix and suffix positions. Rows, sections and callouts use `Actions::add_client`. A repeater's [`extra_item_actions`](repeater.md#extra_item_actions) runs the transform on that item's state.

[`ClientAction` on docs.rs](https://docs.rs/halogen/latest/halogen/action/struct.ClientAction.html)

## Testing

`call_form_action::<R, A>(input)` submits form state for Create, or Edit with `record(key)`. Its `FormStateResponse::assert_set` checks the patch while the record remains unchanged. [Test actions](../testing/actions.md) covers these helpers.

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::actions::UseCustomerCountry;
use app::admin::resources::OrderResource;
use app::models::{Customer, Order, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_order_ships_to_its_customer(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let customer = create!(Customer::factory() { country: "Portugal" }).await?;

    app.halogen()
        .call_form_action::<OrderResource, UseCustomerCountry>(
            FormData::new().set(Order::customer_id, customer.id),
        )
        .acting_as(&staff)
        .await
        .assert_set(Order::shipping_country, "Portugal");

    app.halogen()
        .call_form_action::<OrderResource, UseCustomerCountry>(FormData::new())
        .acting_as(&staff)
        .await
        .assert_unprocessable();
    Ok(())
}
```

## See also

- How-to: [Write an action](../actions/write-an-action.md)
- How-to: [React to input on the server](live-fields.md)
- Reference: [Content: `Callout`, `EmptyState` and prime components](content.md)
- Testing: [Test actions](../testing/actions.md)
