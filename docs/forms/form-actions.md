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

A form action runs inside a form, on the values the browser holds before the user saves. A `FormAction` runs on the server and sets fields as though the user had typed them; a `ClientAction` runs in the browser alone. Neither writes the record: the save does, with the rest of the form.

![An order's shipping country with a map-pin button at the end of its input, and its tooltip, "Use the customer's country"](/previews/forms/form-actions.png)

## Usage

The team fills an order's shipping country from its customer's, where their orders ship unless they ask for another:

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

The order's form shows it at the end of the field's input:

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

`handle` changes the form through a `FormState`, as a [live field](live-fields.md) does: `get` reads a field's value as the browser holds it, and `set` writes one, which the page shows as though the user had typed it. The save then validates and writes it with the rest of the form.

## Where a form shows an action

| Method | Shows the action |
|---|---|
| `hint_action::<A>()` | On any field, as a link beside its hint, at the end of its label's row |
| `prefix_action::<A>()`, `suffix_action::<A>()` | On a `TextInput`, inside its box, before or after the value |
| [`Actions::new().add::<A>()`](#actions) | In a row of its own among the form's components |
| `Section::header_actions(..)` | Beside a [section's](section-and-fieldset.md#header_actions) heading |
| `Section::footer_actions(..)` | Under a section's components |
| `Callout::footer_actions(..)`, `Callout::control_actions(..)` | Under a [callout's](content.md#callout) description, or at the end of its heading's row |

An action on a field shows while its field shows, and an action in a layout while its layout shows.

## `FormAction`

A server action of a form of the model `M`, or of a schema page's data. It has one associated type and three functions:

| Item | Does |
|---|---|
| [`type User`](#type-user) | The panel's user type |
| [`definition`](#definition) | How the action shows |
| [`authorize`](#authorize) | Whether the user may run it on this form |
| [`handle`](#handle) | Changes the form's state |

[`FormAction` on docs.rs](https://docs.rs/halogen/latest/halogen/action/trait.FormAction.html)

### `type User`

The panel's user, whom `authorize` and `handle` receive. A panel of another user type fails to boot.

### `definition`

Builds an `ActionDefinition<(), ()>`: its label, icon and look, as on any action (see [`Action` and `ActionDefinition`](../actions/reference.md)), and its `visible` and `disabled` closures, which receive `&()`. A form action has no modal, a confirmation at most, which `requires_confirmation`, `modal_heading` and `modal_description` shape. A definition with fields, a `fill`, footer actions or key bindings panics while the form is built. `rate_limit` counts each user's runs per record (see [Limit how often an action runs](../actions/rate-limits.md)).

### `authorize`

Whether the user may run the action on this form: it receives the edit page's record, or `None` on a create page or a schema page. A denied action is hidden, unless `authorization_tooltip()` or `authorization_notification()` shows it with the denial's message.

### `handle`

Changes the form's state and returns an `ActionResult`. Its toast shows on the page, its `redirect` leaves the page as a link would, and `ActionResult::none()` shows nothing, since the changed fields speak for themselves. A client error from `handle` shows its message in a danger toast, as `laravel::abort_with(422, "Choose the customer first.")` does when the form has no customer yet. A validation error shows its first message the same way. Either way, the form keeps what the user entered.

### Where a form runs its actions

Two kinds of form run form actions: a resource's create and edit pages, at `{panel}/{resource}/form-actions/{name}`, and a [schema page](../panels/schema-pages.md) with a `submit`, at `{panel}/{page}/form-actions/{name}`. Every other form refuses them:

- a form action in an action's modal, a relation manager's form, a nested resource's form, a record page, a dashboard's filters, or a schema page without `submit` keeps the panel from booting;
- one in a repeater's or a builder's items panics while the form is built, since it runs on the form's own state; items take [client actions](#client-actions) instead;
- two form actions with one name in the same form keep the panel from booting.

A run sends the form's state and is authorized as the page's save would be: by the policy's `create`, by its `update` of the record within the resource's query scope, or by the schema page's policy. It is then checked against the way the page shows the action: one the page doesn't show answers `404`, and one that is hidden, disabled or denied answers `403`. `handle` reads only the fields shown to the user, and what it sets reaches only the fields the user may change.

Form actions run one at a time, never during a save, with a spinner on the trigger. A field the user edits meanwhile keeps what they typed.

## `Actions`

A row of form actions among the form's components, for an action no single field owns. It spans its grid's columns unless `column_span` says otherwise, and a layout that hides its components hides their rows of actions with them.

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

[`Actions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Actions.html)

## Client actions

A `ClientAction<M>` runs in the browser without a request: a typed change to the form's state, never script. It needs no `authorize`, since nothing it does reaches the server before the user saves, and the save validates its values as it does every other value.

### `ClientAction::set`

Sets a text field from another, as `derive_from` does, with `Derive::Slug`, `Derive::Copy` or `Derive::Lowercase`, as though the user typed it. It shows disabled where the user can't change the field, and doesn't show on the View page. A product's slug comes back from its name after a rename:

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

Copies the field's value to the clipboard and confirms it with a toast.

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

A client action's name is its label in kebab case. Its trigger takes `label`, `icon`, `color`, `tooltip`, `button()`, `link()` and `icon_button()`, which shows only the icon and keeps the label for assistive technology. These places show one:

- a field, with `hint_client_action`, and a `TextInput` also with `prefix_client_action` and `suffix_client_action`;
- a row of actions, a section's or a callout's included, with `Actions::add_client`;
- each item of a [repeater](repeater.md#extra_item_actions), with `extra_item_actions`, which runs it on that item's values.

[`ClientAction` on docs.rs](https://docs.rs/halogen/latest/halogen/action/struct.ClientAction.html)

## Testing

`call_form_action::<R, A>(input)` runs a form action with `input` as the form's state, the create page's unless `record(key)` makes it an edit page's. The run is a `FormStateResponse`: `assert_set(column, value)` checks a value the action wrote, and the record stays unwritten. See [Test actions](../testing/actions.md):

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
