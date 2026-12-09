---
title: Section, Fieldset and Group
description: Group form fields with headings, legends or unframed layouts, and control their placement, visibility and section saves.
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
---

`Section` gives fields a heading, `Fieldset` encloses them beneath a legend, and `Group` organizes them without a visible frame.

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="An order's form in two sections: Order, with its fields in two columns, and Status, with the status as a column of buttons on Shipped and the shipped date."}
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

These layouts carry no stored value; their fields use ordinary validation and writes. On pages, sections form cards, and consecutive fields between sections share a card. Nested sections sit flat inside their existing card. Modal forms omit the cards.

**Compiles only on:** child components bound to the form's model. The compiler rejects a field belonging to another model at that field.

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

`Section::new` takes a heading, and `Fieldset::new` takes a legend. Construct an unlabelled group with `Group::new()`.

[`new` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.new)

### `schema`

The layouts' `schema` methods append children. Pass a tuple mixing up to 32 component types, or an array or `Vec` containing one type. Further calls append more children.

[`schema` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.schema)

## Section

### `description`

`Section::description` displays supporting text beneath the heading.

[`description` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.description)

### `icon`

`Section::icon` displays an icon ahead of the heading.

[`icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.icon)

### `aside`

`Section::aside` moves the heading and description beside the fields when the section reaches 48 rem wide. At narrower widths, they stay above the fields.

```rust,standalone_crate {preview="A Contact section whose heading and description sit beside Ethan Carter’s Email and Phone inputs."}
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

`Section::compact` tightens the section's internal spacing.

[`compact` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.compact)

### `secondary`

`Section::secondary` draws the section with an inset surface.

[`secondary` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.secondary)

### `collapsible`

`Section::collapsible` adds a collapse button and leaves the section expanded initially.

[`collapsible` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.collapsible)

### `collapsed`

`Section::collapsed` adds the collapse button and begins with fields folded away. Validation errors open the section.

[`collapsed` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.collapsed)

### `persist_collapsed`

`Section::persist_collapsed` enables collapsing and remembers whether the user left the section open across visits.

[`persist_collapsed` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.persist_collapsed)

### `header_actions`

`Section::header_actions` displays an `Actions` row next to the heading. Use [form actions](form-actions.md) for server operations or browser actions.

[`header_actions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.header_actions)

### `footer_actions`

`Section::footer_actions` displays actions beneath the fields. Add `SaveSectionAction` there to [save this section alone](#save-a-section-alone).

[`footer_actions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.footer_actions)

## Fieldset

A fieldset uses at most two columns by default, retaining at least 14 rem for each column:

```rust,standalone_crate {preview="A Contact fieldset framing Ethan Carter’s Email and Phone inputs side by side under its legend."}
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

`Fieldset::without_border` retains the legend heading while removing its enclosing border.

[`without_border` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.without_border)

## Group

A group starts with one column. Use it to share a condition, define a child grid or stack sections in a [`Flex`](grid-and-flex.md#flex) aside:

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

The layouts' `columns` methods define a child grid. Numeric counts adapt to preserve 14 rem columns; `Responsive` defines explicit [container-size steps](grid-and-flex.md#container-sizes). Children default to one column. Without its own columns, a section inherits the form grid and its children span full rows.

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.columns)

### `without_grow`

`without_grow` keeps a section or group at the 20 rem aside width in a flex row, leaving the other children to share remaining space.

[`without_grow` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.without_grow)

### `inline_label`

`inline_label` puts labels beside controls once a field container reaches 24 rem wide. Labels occupy a third of the row; narrower fields place them above.

[`inline_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.inline_label)

### `column_span`

`column_span` sets how many parent-grid columns the layout occupies, using a fixed or responsive value. Use `column_span_full()` for the entire row.

[`column_span` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.column_span)

### `column_start`

`column_start` sets the first parent-grid column occupied by the layout.

[`column_start` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.column_start)

### `column_order`

`column_order` controls visual order with fixed or responsive numbers. Negative orders precede children without an order; positive orders follow them. Accessible reading order follows the source.

[`column_order` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.column_order)

## Visibility

Layout visibility restrictions apply to their children too. A layout with no visible children disappears.

### `hidden_on`

`hidden_on` removes the layout for a chosen operation, such as `Operation::Create`.

[`hidden_on` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.hidden_on)

### `visible_when`

`visible_when` displays the children when a [form-value condition](conditions.md) is true.

[`visible_when` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.visible_when)

### `hidden_when`

`hidden_when` hides the children when its form-value condition is true.

[`hidden_when` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.hidden_when)

### `visible_to`

`visible_to` excludes the layout and field values for users denied by its ability. Submissions from those users cannot validate or write the excluded fields. [Control who sees and changes a field](field-authorization.md) explains field access.

[`visible_to` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.visible_to)

## Save a section alone

Place `SaveSectionAction` in the section's footer for the Edit page:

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

The **Save** button submits that section's fields and the record version through the standard update pipeline. Authorization, validation, hooks and stale-save checks apply. The record stays open, with unsaved edits outside the section preserved in the form.

## Related records in place

### `Group::belongs_to`

`Group::belongs_to` embeds a related-model form whose values save with the parent:

```rust,ignore
Group::belongs_to(Order::customer).schema(|customer: Form<Customer>| {
    customer.columns(2).components((
        TextInput::new(Customer::email).email().required(),
        TextInput::new(Customer::phone).tel().max_length(32),
    ))
})
```

The related resource's update policy must authorize the write, following the rules for a [has-many repeater](repeater.md#repeaterhas_many).

### `Fieldset::has_one`

`Fieldset::has_one` edits a `#[has_one]` record beneath a legend. Its children bind to the related model, and save writes that related record.

## Testing

Send `query([("_section", 1)])` with an update to target a section, then assert the resulting values. The [form testing guide](../testing/forms.md) covers update helpers.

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
