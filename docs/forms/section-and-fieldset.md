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

`Section` groups fields under a heading, `Fieldset` groups them under a bordered legend, and `Group` adds no visible frame.

![An order's form: an "Order" section of six fields beside a narrow "Status" section, with the customer's contact in a bordered fieldset](/previews/forms/section-and-fieldset.png)

## Usage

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

Layouts do not write values themselves. Their fields retain ordinary validation and writes. Page sections form cards; runs of fields between them share cards. Nested sections are flat within an existing card, and modal forms omit cards.

**Compiles only on:** components of the form's model. A field from another model fails at that field.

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

Pass a heading to `Section::new` or a legend to `Fieldset::new`. `Group::new()` takes no argument.

[`new` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.new)

### `schema`

Appends children from a tuple of up to 32 mixed component types, or an array or `Vec` of one type. Repeated calls append further children.

[`schema` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.schema)

## Section

### `description`

Adds text below the heading.

[`description` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.description)

### `icon`

Places an icon before the heading.

[`icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.icon)

### `aside`

Places the heading and description beside the fields at a 48 rem section width. Narrower sections place them above.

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

[`aside` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.aside)

### `compact`

Reduces spacing for a tighter section.

[`compact` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.compact)

### `secondary`

Uses an inset surface to reduce the section's visual weight.

[`secondary` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.secondary)

### `collapsible`

Adds a collapse control and starts expanded.

[`collapsible` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.collapsible)

### `collapsed`

Adds a collapse control and starts collapsed. Validation errors reopen the section.

[`collapsed` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.collapsed)

### `persist_collapsed`

Adds a collapse control and remembers the user's expanded or collapsed state across visits.

[`persist_collapsed` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.persist_collapsed)

### `header_actions`

Places an `Actions` row beside the heading. [Form actions](form-actions.md) describes server and client actions.

[`header_actions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.header_actions)

### `footer_actions`

Places actions below the children. A `SaveSectionAction` here can [save only this section](#save-a-section-alone).

[`footer_actions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.footer_actions)

## Fieldset

Fieldsets default to up to two columns, with at least 14 rem per column:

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

Removes the border while retaining the legend as a heading.

[`without_border` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.without_border)

## Group

Groups default to one column. They can share a condition, establish a grid or stack sections within a [`Flex`](grid-and-flex.md#flex) aside:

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

## Layout

### `columns`

Declares a layout's own columns. Numeric counts fit as many 14 rem columns as possible; `Responsive` sets explicit steps. Children occupy one column unless they set a span. A section without its own columns inherits the form's and gives children full-row spans. See [container sizes](grid-and-flex.md#container-sizes).

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.columns)

### `without_grow`

Keeps a section or group at the 20 rem aside width in a flex row. Other children share the remaining space.

[`without_grow` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.without_grow)

### `inline_label`

Gives labels a third of the field row from a 24 rem container width. Narrower fields place labels above controls.

[`inline_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.inline_label)

### `column_span`

Sets the parent-grid span with a fixed or responsive value. `column_span_full()` occupies all columns.

[`column_span` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.column_span)

### `column_start`

Chooses the layout's starting parent-grid column.

[`column_start` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.column_start)

### `column_order`

Sets visual grid order with fixed or responsive values. Negative values precede unordered children and positive values follow them; accessible reading order remains unchanged.

[`column_order` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.column_order)

## Visibility

Restrictions propagate to children. When every child is hidden, the layout disappears.

### `hidden_on`

Omits the layout for an operation, such as `Operation::Create`.

[`hidden_on` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.hidden_on)

### `visible_when`

Shows children while a form-value [condition](conditions.md) holds.

[`visible_when` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.visible_when)

### `hidden_when`

Hides children while the condition holds.

[`hidden_when` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.hidden_when)

### `visible_to`

Omits the layout and its field values for users denied by the ability. Their submissions cannot validate or write those fields; see [Control who sees and changes a field](field-authorization.md).

[`visible_to` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.visible_to)

## Save a section alone

Add `SaveSectionAction` to a section footer on Edit:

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

Its Save button sends only that section's fields and the record version through the ordinary update pipeline. Policy checks, validation, hooks and stale-save checks still apply. Other unsaved field edits remain in the form, and the page stays on the record.

## Related records in place

### `Group::belongs_to`

Embeds a form for the related model and saves it with the parent:

```rust,ignore
Group::belongs_to(Order::customer).schema(|customer: Form<Customer>| {
    customer.columns(2).components((
        TextInput::new(Customer::email).email().required(),
        TextInput::new(Customer::phone).tel().max_length(32),
    ))
})
```

The related resource's update policy authorizes the change, as for a [has-many repeater](repeater.md#repeaterhas_many).

### `Fieldset::has_one`

Embeds and saves a `#[has_one]` record under the fieldset legend, using components bound to that related model.

## Testing

Target a section with `query([("_section", 1)])` on an update and assert its values. [Test forms](../testing/forms.md) covers the helpers.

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
