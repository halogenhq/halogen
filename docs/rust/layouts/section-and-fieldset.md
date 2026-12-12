---
title: "Section, Fieldset and Group"
description: Group typed fields and entries with headings, legends, visibility rules and optional section-level saves.
type: reference
related:
  - layouts/compose
  - layouts/grid-and-flex
  - layouts/tabs
  - forms/expressions
prerequisites:
  - forms
filament: Section
roadmap: [P32]
---

`Section` gives a group a heading, `Fieldset` gives it a legend, and `Group` arranges children without a frame.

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

**Binds to:** child fields or entries of the containing model. **Compiles only on:** children implementing the form or infolist's component trait. Ordinary groups carry no stored value and do not change a child's type.

Page sections form cards. Nested sections stay within their existing card; modal forms omit the outer card treatment.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Construction](#new) | `new` | Heading, legend or no argument | Create a Section, Fieldset or Group. |
| [Children](#schema) | `schema` | Components | Append children. |
| [Description](#description) | `description` | Text | Explain the section. |
| [Heading icon](#icon) | `icon` | `Icon` | Identify the section. |
| [Heading aside](#aside) | `aside` | Flag | Place heading beside content. |
| [Compact spacing](#compact) | `compact` | Flag | Reduce section spacing. |
| [Secondary surface](#secondary) | `secondary` | Flag | Reduce section emphasis. |
| [Collapsing](#collapsible) | `collapsible` | Flag | Add a toggle. |
| [Initial collapse](#collapsed) | `collapsed` | Flag | Start folded. |
| [Remembered collapse](#persist_collapsed) | `persist_collapsed` | Flag | Keep the collapse choice. |
| [Header actions](#header_actions) | `header_actions` | `Actions<M>` or `InfolistActions<M>` | Place controls by the heading. |
| [Footer actions](#footer_actions) | `footer_actions` | Actions or section saves | Place controls below content. |
| [Borderless fieldset](#without_border) | `without_border` | Flag | Keep a legend without a border. |
| [Fixed aside](#without_grow) | `without_grow` | Flag | Keep Section or Group at aside width. |
| [Columns](#columns) | `columns` | `impl Into<Columns>` | Set a child grid. |
| [Inline labels](#inline_label) | `inline_label` | Flag | Inherit side labels. |
| [Grid placement](#column_span) | `column_span / column_span_full / column_start / column_order` | Fixed or responsive values | Place the layout. |
| [Visibility](#visibility) | `hidden_on / visible_when / hidden_when / visible_for / visible_with` | Operation, expression, ability or record closure | Restrict the layout and children. |
| [Related record](#groupbelongs_to) | `Group::belongs_to / Fieldset::has_one` | Typed relation | Edit a singular related record. |
| [Deferred entries](#lazy) | `lazy` | Flag | Load an infolist section when visible. |

Section-only appearance and action options don't apply to Fieldset or Group. The shared field placement rules are in [Field basics](../forms/field-basics.md).

## Construction


### Construction [#new]

`Section::new` takes a heading; `Fieldset::new` takes a legend. `Group::new()` is unlabelled.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.new).

### Children [#schema]

`schema` appends children. Use a mixed tuple of up to 32 component types, an array or a vector.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.schema).

## Section appearance


### Description [#description]

Place supporting text below the heading.

```rust,standalone_crate {preview="A Contact section with a description above Ethan Carter’s Email and Phone inputs."}
# use app::*;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Section::new("Contact")
        .description("Where the shop reaches the customer about an order.")
        .schema((
            TextInput::new(Customer::email).email(),
            TextInput::new(Customer::phone).tel(),
        )),))
}
# fn main() {}
```

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.description).

### Heading icon [#icon]

Place an icon before the heading. Keep the heading text descriptive.

```rust,standalone_crate {preview="A Contact section with a mail icon before its heading above Email and Phone inputs."}
# use app::*;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Section::new("Contact").icon(halogen::Icon::Mail).schema((
        TextInput::new(Customer::email).email(),
        TextInput::new(Customer::phone).tel(),
    )),))
}
# fn main() {}
```

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.icon).

### Heading aside [#aside]

Move the heading and description beside the fields from 48rem of section width. At narrower widths they remain above.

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

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.aside).

### Compact spacing [#compact]

Reduce padding and gaps inside the section.

```rust,standalone_crate {preview="A Contact section with compact spacing around Ethan Carter’s Email and Phone inputs."}
# use app::*;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Section::new("Contact").compact().schema((
        TextInput::new(Customer::email).email(),
        TextInput::new(Customer::phone).tel(),
    )),))
}
# fn main() {}
```

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.compact).

### Secondary surface [#secondary]

Use an inset surface for supporting content outside another card.

```rust,standalone_crate {preview="A Contact section on an inset surface containing Ethan Carter’s Email and Phone inputs."}
# use app::*;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Section::new("Contact").secondary().schema((
        TextInput::new(Customer::email).email(),
        TextInput::new(Customer::phone).tel(),
    )),))
}
# fn main() {}
```

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.secondary).

### Collapsing [#collapsible]

Add a toggle and start expanded. Collapsing hides presentation; it does not remove values from submission.

```rust,standalone_crate {preview="An expanded Contact section with a collapse button above Email and Phone inputs."}
# use app::*;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Section::new("Contact").collapsible().schema((
        TextInput::new(Customer::email).email(),
        TextInput::new(Customer::phone).tel(),
    )),))
}
# fn main() {}
```

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.collapsible).

### Initial collapse [#collapsed]

Add a toggle and start folded. Validation errors open the section holding the invalid field.

```rust,standalone_crate {preview="A collapsed Contact section showing only its heading and expand button, its Email and Phone fields folded away."}
# use app::*;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Section::new("Contact").collapsed().schema((
        TextInput::new(Customer::email).email(),
        TextInput::new(Customer::phone).tel(),
    )),))
}
# fn main() {}
```

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.collapsed).

### Remembered collapse [#persist_collapsed]

Remember the user’s collapsed choice in the browser. Use distinct section headings to distinguish state.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.persist_collapsed).

### Header actions [#header_actions]

In a form, pass `Actions<M>` to place typed form actions beside the heading, which run on the form's state. They retain their own authorization and input handling. In an infolist, pass `InfolistActions<M>`, whose `add::<A>()` names one of the resource's record actions and whose `add_url` takes a `UrlAction<M>`: each button runs on the record that the View page shows and appears as the record offers the action to the user. [Entry basics](../infolists/entry-basics.md#sectionheader_actions) has the infolist's sample.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.header_actions).

## Fieldsets and unframed groups

A fieldset supplies a legend for its related fields:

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

### Borderless fieldset [#without_border]

Keep the legend and grouping while removing its enclosing border.

```rust,standalone_crate {preview="A Contact legend above Email and Phone inputs without an enclosing fieldset border."}
# use app::*;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Fieldset::new("Contact").without_border().schema((
        TextInput::new(Customer::email).email(),
        TextInput::new(Customer::phone).tel(),
    )),))
}
# fn main() {}
```

[API](https://docs.rs/halogen/latest/halogen/form/struct.Fieldset.html#method.without_border).

An unframed group can apply one expression to several children:

```rust,standalone_crate {preview="A Shipped status select above a required Shipped at picker."}
# use app::*;
use crate::models::Order;
use halogen::form::*;
fn form(form: Form<Order>) -> Form<Order> {
    form.components((
        Select::new(Order::status).enum_options(),
        Group::new()
            .visible_when(field(Order::status).eq("shipped"))
            .schema((DateTimePicker::new(Order::shipped_at).required(),)),
    ))
}
# fn main() {}
```

### Fixed aside [#without_grow]

A Group or Section inside Flex can reserve a 20rem aside instead of sharing available space.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Group.html#method.without_grow).

## Columns and restrictions


### Columns [#columns]

An explicit child grid gives fields one-column spans by default. A Section without columns inherits the form grid and full-row spans. Fieldset defaults to up to two columns; Group defaults to one.

```rust,standalone_crate {preview="A Contact section with Ethan Carter’s Email and Phone inputs in two columns."}
# use app::*;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Section::new("Contact").columns(2).schema((
        TextInput::new(Customer::email).email(),
        TextInput::new(Customer::phone).tel(),
    )),))
}
# fn main() {}
```

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.columns).

### Inline labels [#inline_label]

Put labels beside controls when each field has at least 24rem. Narrower fields keep stacked labels.

```rust,standalone_crate {preview="A Contact section with Email and Phone labels beside their inputs."}
# use app::*;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Section::new("Contact").inline_label().schema((
        TextInput::new(Customer::email).email(),
        TextInput::new(Customer::phone).tel(),
    )),))
}
# fn main() {}
```

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.inline_label).

### Grid placement [#column_span]

Set a parent-grid span with `column_span`, or fill the row with `column_span_full`. `column_start` and `column_order` accept responsive values. Visual order does not change keyboard order. See [grid placement](grid-and-flex.md#grid-placement).

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.column_span).

### Visibility [#visibility]

`hidden_on` takes an operation; `visible_when` and `hidden_when` take expressions; `visible_for` takes an ability. These rules propagate to children. Denied or hidden fields are neither validated nor written. An empty visible group disappears.

In an infolist, `visible_for` and `visible_with`, which takes a closure over the record, decide on the server whether the layout shows: a layout that either hides leaves the View page with its entries' values and its header actions. [Entry basics](../infolists/entry-basics.md#sectionvisible_with) has the infolist's sample.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.visible_for).

## Section saves


### Footer actions [#footer_actions]

A footer takes form actions or `[SaveSectionAction]`. A section save validates and writes only its fields; other invalid fields do not block it. Resource update authorization still runs.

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

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.footer_actions).

## Related records


### Related record [#groupbelongs_to]

`Group::belongs_to` and `Fieldset::has_one` take typed singular relations and build a nested `Form<Related>`. Use the related model’s columns inside that form.

```rust,ignore
Group::belongs_to(Order::customer).schema(|customer: Form<Customer>| {
    customer.columns(2).components((
        TextInput::new(Customer::email).email().required(),
        TextInput::new(Customer::phone).tel().max_length(32),
    ))
})
```

[API](https://docs.rs/halogen/latest/halogen/form/struct.Group.html#method.belongs_to).

### Deferred entries [#lazy]

On an infolist, `lazy()` loads entries once the section is visible. Its heading-derived key follows the contract naming rule. Keep headings distinct when they identify deferred props.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.lazy).

## Testing

Check saves and denied fields through [form tests](../testing/forms.md), then inspect collapse and responsive states in the browser:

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

- How-to: [Compose sections, columns and tabs](compose.md)
- Reference: [Field basics](../forms/field-basics.md)
- Explanation: [Layout components](index.md)
- Testing: [Test forms](../testing/forms.md)
