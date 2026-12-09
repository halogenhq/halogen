---
title: Section, Fieldset and Group
description: Layout components that group a form's fields under a heading, in a border, or without chrome, and show, hide and save them together.
type: reference
related:
  - forms/layout
  - forms/grid-and-flex
  - forms/tabs
  - forms/conditions
prerequisites:
  - forms
filament: Section
roadmap: [P32]
preview: "An order's form in two sections: Order, with its fields in two columns, and Status, with the status as a column of buttons on Shipped and the shipped date."
---

`Section`, `Fieldset` and `Group` are layout components: each holds some of a form's components and writes nothing of its own. A `Section` sets them under a heading, a `Fieldset` in a border under a legend, and a `Group` without any chrome.

![An order's form: an "Order" section of six fields beside a narrow "Status" section, with the customer's contact in a bordered fieldset](/previews/forms/section-and-fieldset.png)

## Usage

An order's form is a wide section of its details beside a narrow section that keeps its status in view:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{
    ContainerSize, DateTimePicker, Flex, Form, Section, Select, TextInput, Textarea,
    ToggleButtons,
};
use halogen::table::{Table, TextColumn};
use halogen::{HasColor, HasIcon, HasOptions, Icon};

use crate::models::{Customer, Order, OrderPolicy, OrderStatus};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((Flex::new().from(ContainerSize::Xl3).schema((
            Section::new("Order").columns(2).schema((
                TextInput::new(Order::number).prefix("#").required().unique(),
                Select::relationship(Order::customer_id, Customer::name).required(),
                TextInput::new(Order::total).prefix("$").required().min_value(0.0),
                TextInput::new(Order::shipping_country).required().max_length(100),
                DateTimePicker::new(Order::placed_at).required(),
                Textarea::new(Order::notes).rows(3).column_span_full(),
            )),
            Section::new("Status")
                .icon(Icon::Truck)
                .without_grow()
                .schema((
                    ToggleButtons::new(Order::status)
                        .options(OrderStatus::options())
                        .colors(OrderStatus::colors())
                        .icons(OrderStatus::icons())
                        .columns(1),
                    DateTimePicker::new(Order::shipped_at),
                )),
        )),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

A layout's fields are validated and written as the form's own fields are. `schema` takes a tuple of up to 32 components, or an array or a `Vec` of one type, and a field bound to another model's column fails to compile, with the error on that field. On a page, each section is a card, and each run of components between sections shares a card of its own; a section inside another card, such as a tab's, is drawn flat. In a modal, the form holds its components without cards.

## Options

| Method | `Section` | `Fieldset` | `Group` | Does |
|---|---|---|---|---|
| [`new`](#new) | heading | legend | | Creates the layout |
| [`schema`](#schema) | ✓ | ✓ | ✓ | Sets its components |
| [`description`](#description), [`icon`](#icon) | ✓ | | | Text and an icon by the heading |
| [`columns`](#columns) | ✓ | ✓ | ✓ | Lays its components out in columns of its own |
| [`aside`](#aside) | ✓ | | | Puts the heading beside the components |
| [`compact`](#compact), [`secondary`](#secondary) | ✓ | | | Draws it tighter or lighter |
| [`collapsible`](#collapsible), [`collapsed`](#collapsed), [`persist_collapsed`](#persist_collapsed) | ✓ | | | Lets the user fold it |
| [`header_actions`](#header_actions), [`footer_actions`](#footer_actions) | ✓ | | | Form actions by the heading or under the fields |
| [`without_border`](#without_border) | | ✓ | | Leaves the border out |
| [`without_grow`](#without_grow) | ✓ | | ✓ | Keeps an aside's width in a `Flex` row |
| [`inline_label`](#inline_label) | ✓ | ✓ | ✓ | Sets the labels beside the inputs |
| [`column_span`](#column_span), [`column_start`](#column_start), [`column_order`](#column_order) | ✓ | ✓ | ✓ | Its place in its parent's grid |
| [`hidden_on`](#hidden_on), [`visible_when`](#visible_when), [`hidden_when`](#hidden_when), [`visible_to`](#visible_to) | ✓ | ✓ | ✓ | Shows and hides it with its components |
| [`Group::belongs_to`](#groupbelongs_to), [`Fieldset::has_one`](#fieldsethas_one) | | ✓ | ✓ | Edits a related record in place |

## Building them

### `new`

`Section::new("Order")` heads the section, `Fieldset::new("Contact")` names the fieldset in its legend, and `Group::new()` takes nothing.

### `schema`

Sets the layout's components. A second call adds its components after the first call's, as `Form::components` does.

## Section

### `description`

Shows text under the heading.

### `icon`

Shows an icon before the heading.

### `aside`

Puts the heading and the description beside the components once the section is `3xl` wide, 48 rem, as a settings page reads, and above them in a narrower one.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Customer;
# fn form(form: Form<Customer>) -> Form<Customer> { form.components((
Section::new("Contact")
    .description("Where the shop reaches the customer about an order.")
    .aside()
    .schema((
        TextInput::new(Customer::email).email().required().unique(),
        TextInput::new(Customer::phone).tel().max_length(32),
    ))
# ,)) }
# fn main() {}
```

### `compact`

Draws the section tighter, for a narrow column.

### `secondary`

Draws the section lighter, on the inset surface, for what matters less than the rest of the form.

### `collapsible`

Lets the user collapse the section. It starts expanded.

### `collapsed`

Makes the section collapsible and starts it collapsed. It opens again when one of its fields has an error.

### `persist_collapsed`

Makes the section collapsible, and has the browser remember the user's choice on every page that shows the section.

### `header_actions`

Sets [form actions](form-actions.md) beside the heading, as a row of `Actions`, for an action on the section's fields as a whole.

### `footer_actions`

Sets form actions under the section's components. A footer can hold `SaveSectionAction` instead, which [saves the section alone](#save-a-section-alone).

## Fieldset

A fieldset lays its components out in as many of two columns as keep 14 rem each in its container, unless `columns` sets them.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Customer;
# fn form(form: Form<Customer>) -> Form<Customer> { form.components((
Fieldset::new("Contact").schema((
    TextInput::new(Customer::email).email().required().unique(),
    TextInput::new(Customer::phone).tel().max_length(32),
))
# ,)) }
# fn main() {}
```

### `without_border`

Leaves the border out, and the legend heads the fields as a heading.

## Group

A group holds components without any frame, in one column unless `columns` sets more. It serves three purposes: one condition shows and hides its components together, it stacks sections in the aside of a [`Flex`](grid-and-flex.md#flex) row, and it lays a few fields out in columns of their own.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> { form.components((
Group::new()
    .visible_when(field(Order::status).eq("shipped"))
    .schema((DateTimePicker::new(Order::shipped_at).required(),))
# ,)) }
# fn main() {}
```

A field that a group hides submits nothing, so the server neither validates nor writes it.

## Layout

### `columns`

Lays the components out in columns of the layout's own: a number, of which the container shows as many as keep 14 rem each, or a `Responsive` count. Each component then spans one column unless its `column_span` widens it. A section without `columns` keeps the form's columns, and each component spans all of them. See [container sizes](grid-and-flex.md#container-sizes).

### `without_grow`

In a [`Flex`](grid-and-flex.md#flex) row, keeps the section or the group at the fixed width of an aside, 20 rem, while the others share the rest of the row.

### `inline_label`

Sets each field's label beside its input, in a third of the row, once the field's container is `sm` wide, 24 rem. In a narrower one, the labels go back above their inputs.

### `column_span`

How many of its parent grid's columns the layout spans: a number, or a `Responsive` of numbers or `ColumnSpan`s. `column_span_full()` spans every column.

### `column_start`

The column of its parent's grid the layout starts at.

### `column_order`

Moves the layout before the others in its grid's order with a negative number, or after them with a positive one, at every size or at some sizes alone. The keyboard and screen readers follow the form's own order.

## Visibility

Every layout shows and hides as a field does, and whatever hides a layout hides its components too. A layout whose components are all hidden doesn't show either, so no empty section remains on the page.

### `hidden_on`

Leaves the layout off a page, as `hidden_on(Operation::Create)`.

### `visible_when`

Shows the layout while a [condition](conditions.md) on the form's values holds.

### `hidden_when`

Hides the layout while a condition holds.

### `visible_to`

Shows the layout only to the users whom a policy method allows. A user it denies receives neither the layout nor its fields, which the server neither validates nor writes for them. See [Control who sees and changes a field](field-authorization.md).

## Save a section alone

On the edit page, a section with `SaveSectionAction` among its footer actions gets a **Save** button under its fields. The button sends that section's fields alone, with the version the page opened at, through the same update as the page's own save, with its policy, validation, hooks, version check and toast. The other fields keep the user's changes, unsaved, and the page stays on the record. The team moves an order along without saving the rest of the form:

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
use halogen::action::SaveSectionAction;
use halogen::{HasOptions, Icon};

use crate::models::{Order, OrderStatus};
# fn form(form: Form<Order>) -> Form<Order> { form.components((

Section::new("Status")
    .icon(Icon::Truck)
    .footer_actions([SaveSectionAction])
    .schema((
        ToggleButtons::new(Order::status).options(OrderStatus::options()),
        DateTimePicker::new(Order::shipped_at),
    ))
# ,)) }
# fn main() {}
```

## Related records in place

### `Group::belongs_to`

Edits the record of a `#[belongs_to]` relation inside the form, with a form of the related model, and writes it in the same save. An order's form edits its customer's contact details in place:

```rust,ignore
Group::belongs_to(Order::customer).schema(|customer: Form<Customer>| {
    customer.columns(2).components((
        TextInput::new(Customer::email).email().required(),
        TextInput::new(Customer::phone).tel().max_length(32),
    ))
})
```

The related model's resource authorizes the write with its policy's `update`, as a [has-many repeater](repeater.md#repeaterhas_many) does for its items.

### `Fieldset::has_one`

Edits the record of a `#[has_one]` relation in place, under the fieldset's legend, with a form of the related model, and writes it in the same save.

## Testing

A section's own save is the edit page's `update` with `query([("_section", 1)])` ahead of it, which sends only the section's fields. See [Test forms](../testing/forms.md):

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, OrderStatus, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_status_saves_alone(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;

    app.halogen()
        .query([("_section", 1)])
        .update::<OrderResource>(
            &order.number,
            FormData::new().set(Order::status, OrderStatus::Processing),
        )
        .acting_as(&staff)
        .await
        .assert_redirect_contains("/edit");
    app.assert_database_has("orders", json!({ "id": order.id, "status": "processing" }))
        .await;
    Ok(())
}
```

## See also

- How-to: [Lay out a form](layout.md)
- Reference: [`Grid`, `Flex` and container sizes](grid-and-flex.md)
- Reference: [`Tabs`](tabs.md)
- How-to: [Show, hide and disable fields](conditions.md)
- [`Section` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html)
