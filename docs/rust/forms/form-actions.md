---
title: Form actions
description: Change unsaved values through authorized server actions or typed browser actions placed beside fields and among form components.
type: reference
related:
  - forms/live-fields
  - forms/field-basics
  - actions/reference
  - testing/actions
prerequisites:
  - forms/form-state
filament: Action
---

Form actions change unsaved form values: `FormAction` runs on the server and `ClientAction` runs in the browser.

## Usage

Read the selected customer and fill the order’s shipping country with a typed server action:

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

Attach it inside the input’s box in the resource’s `form`:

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

The map-pin trigger uses the action label as its tooltip. The handler returns a state patch, leaving persistence to the user’s save.

**Binds to:** a form model or input type whose typed columns the action reads.

**Compiles only on:** actions implementing `FormAction<M>` for that form’s type. The associated user must match the panel or boot fails.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Hint position](#positions) | `hint_action` | `FormAction` type | Places a server action beside a field hint. |
| [Input position](#positions) | `prefix_action`, `suffix_action` | `FormAction` type | Places a server action inside a text input. |
| [Action row](#actions) | `Actions::new().add` | `FormAction` type | Places server controls among fields. |
| [Browser controls](#client-actions) | `Actions::add_client` | `ClientAction<M>` | Adds a browser operation. |
| [Placement](#actions) | `column_span`, `column_start`, `column_order` | Fixed or responsive values | Places the row in its parent grid. |

[Field basics](field-basics.md) describes containing-field presentation. [Action definitions](../actions/reference.md) lists trigger options.

## Server action contract [#formaction]

Implement the associated user, definition, authorization and handler for each server form action.

### Panel user [#type-user]

`type User` names the user passed to authorization and handling. A mismatched panel user prevents boot.

### Trigger definition [#definition]

`definition` receives and returns `ActionDefinition<(), ()>`. Visibility and disabling closures receive `&()`. Confirmations may have a heading and description; input schemas, fill callbacks, footer actions and key bindings panic during construction. Rate limits count runs by user and record.

### Authorization [#authorize]

`authorize` receives `Some(&record)` on Edit and `None` on Create or a schema page. Denied controls stay hidden unless an authorization tooltip or notification exposes the reason. A direct request still needs the containing page’s save authorization and the action’s own grant.

### State changes [#handle]

`handle` receives mutable typed state and returns `ActionResult`. A notification shows feedback, a redirect leaves the page and `none()` returns the patch alone. Client errors show a danger toast; validation failures show their first message while keeping input.

### Supported form contexts [#where-a-form-runs-its-actions]

Resource Create and Edit use `{panel}/{resource}/form-actions/{name}`, and a [nested resource's](../resources/nested-resources.md) use the same path under its parent record, `{panel}/{parent}/{parent_key}/{resource}/form-actions/{name}`, which checks the parent's `view` first. A schema page with `submit` uses `{panel}/{page}/form-actions/{name}`. Other contexts, including action modals, relation managers, record pages and dashboard filters, fail boot when declaring server form actions. Item server actions panic during construction; use client actions for item values. Duplicate names within a form also fail boot.

Edit resolves its record inside the resource scope. State exposes visible fields and returned patches affect only editable fields.

[`FormAction` API](https://docs.rs/halogen/latest/halogen/action/trait.FormAction.html)

## Positions [#positions]

Any field can place an action beside its hint. A TextInput also supports prefix and suffix actions inside its box. Sections accept header and footer action rows; callouts accept footer and control actions. A containing field or layout hides its actions together with its contents.

## Action rows [#actions]

`Actions::new()` starts an empty row spanning its grid. Add server action types with `add::<A>()` and browser actions with `add_client`. Fixed or responsive span, start and order options place the row.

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

[`Actions` API](https://docs.rs/halogen/latest/halogen/form/struct.Actions.html)

## Client actions

A client action sends no request. Its changed values still pass normal field access, validation and version checks when the form saves.

### Filling a value [#clientactionset]

`ClientAction::set` derives a text destination from another text field. The trigger is disabled when its destination cannot be edited and is omitted from View.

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

### Copying a value [#clientactioncopy]

`ClientAction::copy` writes the current field value to the clipboard and confirms success with a toast.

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

### Trigger presentation [#the-trigger]

The label supplies a kebab-case action name. Configure `label`, `icon`, `color`, `tooltip`, `button()`, `link()` or `icon_button()` to place it appropriately. Icon-only controls keep accessible labels. Repeater `extra_item_actions` target the current item’s values.

[`ClientAction` API](https://docs.rs/halogen/latest/halogen/action/struct.ClientAction.html)

## Testing

Call `call_form_action::<R, A>` for Create and add `record(key)` for Edit. Assert the patch with `assert_set` without treating it as a saved record. [Action testing](../testing/actions.md) covers denial and error assertions.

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

- How-to: [React to input on the server](live-fields.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test actions](../testing/actions.md)
