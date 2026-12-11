---
title: Form actions
description: Actions inside a form that change its unsaved values, on the server with FormAction or in the browser with ClientAction.
type: reference
related:
  - actions/write-an-action
  - forms/live-fields
  - layouts/content
  - testing/actions
prerequisites:
  - forms
  - actions
filament: Action
---

Form actions work on unsaved values: `FormAction` runs on the server, and `ClientAction` copies or transforms values in the browser.

## Usage

Define a server action that reads the chosen customer and fills the order's shipping country:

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

Attach the action to the shipping-country input in the resource's `form`:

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

The input displays a map-pin button after its value. Its tooltip reads **Use the customer's country**. The handler works with typed `FormState`, like a [live hook](live-fields.md), and returns a patch to the unsaved form. Saving the form validates and persists those values.

## Options

Choose the position that places the action beside the values it affects:

| Method | Shows the action |
|---|---|
| `hint_action::<A>()` | On any field, as a link beside its hint, at the end of its label's row |
| `prefix_action::<A>()`, `suffix_action::<A>()` | On a `TextInput`, inside its box, before or after the value |
| [`Actions::new().add::<A>()`](#actions) | In a row of its own among the form's components |
| `Section::header_actions(..)` | Beside a [section's](../layouts/section-and-fieldset.md#header_actions) heading |
| `Section::footer_actions(..)` | Under a section's components |
| `Callout::footer_actions(..)`, `Callout::control_actions(..)` | Under a [callout's](../layouts/content.md#callout) description, or at the end of its heading's row |

Actions follow the visibility of their containing field or layout.

## `FormAction`

A server form action implements these items:

| Item | Does |
|---|---|
| [`type User`](#type-user) | The panel's user type |
| [`definition`](#definition) | How the action shows |
| [`authorize`](#authorize) | Whether the user may run it on this form |
| [`handle`](#handle) | Changes the form's state |

[`FormAction` on docs.rs](https://docs.rs/halogen/latest/halogen/action/trait.FormAction.html)

### `type User`

`FormAction::User` identifies the panel user passed to authorization and handling. A panel using another user type fails boot.

### `definition`

`FormAction::definition` configures an `ActionDefinition<(), ()>` with the label, icon and trigger; see [`Action` and `ActionDefinition`](../actions/reference.md). Visibility and disabling closures receive `&()`.

Use `requires_confirmation`, `modal_heading` and `modal_description` for a confirmation. Input fields, `fill_with`, footer actions and key bindings panic during form construction. `rate_limit` counts runs by user and record; [Limit how often an action runs](../actions/rate-limits.md) explains the limits.

### `authorize`

`FormAction::authorize` receives the edited record on Edit and `None` on Create or schema pages. Denied actions are hidden unless `authorization_tooltip()` or `authorization_notification()` exposes the denial reason.

### `handle`

`FormAction::handle` changes form state and returns an `ActionResult`. Toasts appear on the page, redirects navigate away and `ActionResult::none()` leaves the changed fields as the result. Client errors produce a danger toast; validation errors display their first message. The form retains its input.

### Where a form runs its actions

Resource Create and Edit use `{panel}/{resource}/form-actions/{name}`. [Schema pages](../pages/schema-pages.md) with a submit handler use `{panel}/{page}/form-actions/{name}`.

Action modals, relation managers, nested resources, record pages, dashboard filters and schema pages without `submit` fail boot when they declare server form actions. Item-level server actions in repeaters and builders panic during construction; use [client actions](#client-actions) for item values. Duplicate action names within a form also fail boot.

Requests must pass both the page's save authorization and the action's authorization. Resource edits find the record within its query scope. Action state exposes only visible fields, and returned patches change only editable fields.

## Actions

An `Actions` row places controls among the fields and spans the parent grid by default:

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

The containing layout hides the row together with its other children.

[`Actions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Actions.html)

## Client actions

`ClientAction<M>` describes a typed operation on browser state. It sends no request of its own. Resulting values pass the form's validation and access checks when submitted.

### `ClientAction::set`

`ClientAction::set` fills a text field from another field using a `Derive` transform. The trigger is disabled when the destination cannot be edited and omitted on View:

```rust,standalone_crate {preview="A Slug input holding aria-wireless-headphones, with a Generate from name link at the end of its label row."}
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

`ClientAction::copy` copies a field value to the clipboard and confirms the copy with a toast:

```rust,standalone_crate {preview="A SKU input holding AUD-1001 with a copy button inside the end of its box."}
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

The label supplies the action name in kebab case. Configure its `label`, `icon`, `color`, `tooltip` and presentation with `button()`, `link()` or `icon_button()`. Icon-only triggers retain accessible labels.

Attach client actions to fields with `hint_client_action`, or to text inputs in prefix and suffix positions. Rows, sections and callouts accept `Actions::add_client`. A repeater's [`extra_item_actions`](repeater.md#extra_item_actions) applies the operation to that item's values.

[`ClientAction` on docs.rs](https://docs.rs/halogen/latest/halogen/action/struct.ClientAction.html)

## Testing

Use `call_form_action::<R, A>(input)` for a Create form and add `record(key)` for Edit. `FormStateResponse::assert_set` checks the patch without saving the record. [Test actions](../testing/actions.md) describes the helpers:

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
- Reference: [Content: `Callout`, `EmptyState` and prime components](../layouts/content.md)
- Testing: [Test actions](../testing/actions.md)
