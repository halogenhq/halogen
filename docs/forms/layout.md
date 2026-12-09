---
title: Lay out a form
description: Arrange fields in sections, columns, an aside and tabs that respond to their container’s width.
type: how-to
related:
  - forms/section-and-fieldset
  - forms/grid-and-flex
  - forms/tabs
  - forms/wizard
  - forms/field-basics
prerequisites:
  - forms
filament: Layout
---

Arrange a form's fields so it reads well on a wide desk screen, in a modal and on a phone, from one declaration.

Before you start: layouts hold fields, which [Forms](index.md) introduces.

## Group fields in sections

A layout arranges the components it holds and writes nothing of its own: its fields are validated and written as the form's own. `Section` heads a group of fields, and `columns` lays them out side by side. Shop's product form keeps the details in a wide column and the status and category in an aside:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{
    ContainerSize, Derive, FileUpload, Flex, Form, Group, Money, Section, Select,
    TextInput, Toggle, ToggleButtons,
};
use halogen::table::{Table, TextColumn};
use halogen::{HasColor, HasIcon, HasOptions};

use crate::models::{Category, Product, ProductPolicy, ProductStatus};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((Flex::new().from(ContainerSize::Xl3).schema((
            Group::new().schema((
                Section::new("Details").columns(2).schema((
                    TextInput::new(Product::name).required().max_length(255),
                    TextInput::new(Product::slug)
                        .derive_from(Product::name, Derive::Slug)
                        .required()
                        .unique(),
                )),
                Section::new("Pricing & inventory").columns(3).schema((
                    TextInput::new(Product::price)
                        .prefix("$")
                        .required()
                        .min_value(0.0)
                        .mask(Money {
                            thousands: ',',
                            decimal: '.',
                            precision: 2,
                        }),
                    TextInput::new(Product::sku).label("SKU").required().max_length(32),
                    TextInput::new(Product::stock)
                        .min_value(0)
                        .default(0)
                        .suffix("units"),
                )),
                Section::new("Media").schema((FileUpload::new(Product::images)
                    .hidden_label()
                    .image()
                    .disk("public")
                    .directory("products")
                    .reorderable()
                    .max_files(8),)),
            )),
            Group::new().without_grow().schema((
                Section::new("Status").schema((
                    ToggleButtons::new(Product::status)
                        .options(ProductStatus::options())
                        .colors(ProductStatus::colors())
                        .icons(ProductStatus::icons())
                        .default(ProductStatus::Draft)
                        .grouped()
                        .hidden_label(),
                    Toggle::new(Product::featured),
                )),
                Section::new("Organization").schema((Select::tree(
                    Product::category_id,
                    Category::name,
                    Category::parent_id,
                )
                .label("Category")
                .required(),)),
            )),
        )),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
# fn main() {}
```

On a page, each section is a card, and each run of components between sections shares a card of its own, so nothing stands loose on the page. A section inside another card, such as a tab's, is drawn flat. In a modal, the form holds its components itself, without cards.

`form.components((..))` and a layout's `schema((..))` take a tuple of up to 32 components, or an array or a `Vec` of one type, and a long form calls `components` again to add more. A field bound to another model's column fails to compile, with the error on that field.

[`Section`, `Fieldset` and `Group`](section-and-fieldset.md) lists the options of sections, such as `collapsible`, `aside` and `compact`.

## Put a main column beside an aside

`Flex` sets its components in a row once its container is as wide as `from`, and stacks them in a narrower one. A `Section` or a `Group` with `without_grow()` keeps the fixed width of an aside, 20 rem, and the others share the rest of the row. In the product form above, the row forms once the form is 48 rem wide (`ContainerSize::Xl3`), where the main column takes the width left after the aside and the gap; on a phone or in a narrow modal, the aside stacks under the details.

## Set the form's columns

The form lays its components on a grid of two columns, unless `form.columns(..)` sets another count. On the form's own grid, and in a section, tab or step that keeps the form's columns, each component spans every column unless its `column_span` says otherwise. In a layout with columns of its own, such as a `Grid`, a `Group`, a `Fieldset`, or a `Section` with `columns`, each component spans one column unless `column_span` widens it.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput, Textarea};
use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> {
form.columns(3).components((
    TextInput::new(Order::number).prefix("#").required(),
    TextInput::new(Order::total).prefix("$").required(),
    TextInput::new(Order::shipping_country).required(),
    Textarea::new(Order::notes).rows(3).column_span_full(),
))
# }
# fn main() {}
```

A layout takes its own place on its parent's grid with `column_span` and `column_start`. `column_span_full` spans the grid, and a `Flex` row already spans it. [Field basics](field-basics.md#place-in-the-grid) covers `column_span`, `column_start` and `column_order`.

## Fit the layout to its container [#container-sizes]

Every layout measures the region that holds it, not the window. A grid's columns, a `Flex` row's `from` and a section's `aside` follow the width of the form, the modal, the slide-over or the card the layout sits in, so one form lays out alike on a page, in an [action's modal](../actions/modals.md) and beside a relation manager. These widths are `ContainerSize`s, from `halogen::form`, each the container width from which a value holds:

| `ContainerSize` | `Xs` | `Sm` | `Md` | `Lg` | `Xl` | `Xl2` | `Xl3` | `Xl4` | `Xl5` | `Xl6` | `Xl7` |
|---|---|---|---|---|---|---|---|---|---|---|---|
| From | 20 rem | 24 rem | 28 rem | 32 rem | 36 rem | 42 rem | 48 rem | 56 rem | 64 rem | 72 rem | 80 rem |

A bare count of columns, as in `columns(3)`, shows as many of its columns as keep at least 14 rem each: one below `Md`, two from `Md`, three from `Xl2`, four from `Xl4`, five from `Xl6`, and all of them from `Xl7`. So `columns(2)` sets two fields side by side in a section 28 rem wide and stacks them in a narrower one, such as an aside or a phone's screen, with no step to write.

A `Responsive` value gives a value at each size, for a layout that wants other steps:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::{ContainerSize, Grid, Responsive, TextInput};
use crate::models::Customer;
# fn main() { let _ =
Grid::new()
    .columns(Responsive::new(1).at(ContainerSize::Sm, 2).at(ContainerSize::Xl, 4))
    .schema((
        TextInput::new(Customer::name).required(),
        TextInput::new(Customer::email).email().required(),
        TextInput::new(Customer::phone).tel(),
        TextInput::new(Customer::country).required(),
    ))
# ; }
```

This grid holds one column below 24 rem, two from there and four from 36 rem. A `Responsive` count holds as written, at least one column at each size, and a bare value holds at every size. The schema writes it under Tailwind's container names, as `{ "default": 1, "sm": 2, "xl": 4 }`, which every renderer reads.

## Group fields in tabs

`Tabs` shows one tab at a time and keeps the open tab in the `?tab=` query string, by the slug of its label. After a failed save, each tab shows its count of errors, which screen readers hear with its label, as "Shipping, 1 error":

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::Icon;
use halogen::form::{Select, Tab, Tabs, TextInput, Textarea};
use crate::models::{Customer, Order};
# fn main() { let _ =
Tabs::new()
    .tab(Tab::new("Order").icon(Icon::ShoppingCart).schema((
        TextInput::new(Order::number).prefix("#").required(),
        Select::relationship(Order::customer_id, Customer::name).searchable().required(),
    )))
    .tab(Tab::new("Shipping").icon(Icon::Truck).schema((
        TextInput::new(Order::shipping_country).required(),
        Textarea::new(Order::notes).rows(3),
    )))
# ; }
```

[`Tabs`](tabs.md) covers vertical tabs, the active tab and badges, and [`Wizard`](wizard.md) shows one step at a time with validation per step.

## Set labels beside their inputs

`inline_label()` on a `Section`, `Grid`, `Group`, `Fieldset` or `Tabs` sets each field's label beside its input, in a third of the row, once the field's container is 24 rem wide. In a narrower one the labels go back above their inputs, so a phone gives each input the whole width. A short settings form reads best this way:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::{Section, TextInput};
use crate::models::Customer;
# fn main() { let _ =
Section::new("Contact").inline_label().schema((
    TextInput::new(Customer::email).email().required(),
    TextInput::new(Customer::phone).tel(),
))
# ; }
```

## Bound the form's width

A form spans the content width of the page, as the relation managers below it do. `form.max_width(..)` bounds a short form whose fields would stretch across a wide screen, with a `Width` from `Width::Small` to `Width::SevenExtraLarge`, or `Width::Full`:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::{Form, TextInput, Width};
use crate::models::Customer;
# fn form(form: Form<Customer>) -> Form<Customer> {
form.max_width(Width::FourExtraLarge).components((
    TextInput::new(Customer::name).required(),
    TextInput::new(Customer::email).email().required(),
))
# }
# fn main() {}
```

The setting belongs to the form, so a [schema page's](../panels/schema-pages.md) form takes it as a resource's does.

## List the sections above the form

`form.table_of_contents()` lists the headings of the form's sections above them, as links that jump to each, for a long form. The list stays in sight under the top bar as the page scrolls, and marks the section in view.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, Section, TextInput};
use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> {
form.table_of_contents().components((
    Section::new("Details").schema((TextInput::new(Product::name).required(),)),
    Section::new("Inventory").schema((TextInput::new(Product::sku).required(),)),
))
# }
# fn main() {}
```

## Show and hide a layout

Every layout shows and hides as a field does, and so do each `Tab` and each wizard `Step`: `hidden_on(Operation::Create)` leaves it off a page, `visible_when` and `hidden_when` take a [condition](conditions.md#show-or-hide-a-group-of-fields), and `visible_to` shows it only to the users a policy method allows (see [Hide a group of fields from some users](field-authorization.md#hide-a-group-of-fields-from-some-users)). A layout whose components are all hidden doesn't show either.

## See also

- Reference: [`Section`, `Fieldset` and `Group`](section-and-fieldset.md)
- Reference: [`Grid`, `Flex` and container sizes](grid-and-flex.md)
- Reference: [`Tabs`](tabs.md)
- Reference: [`FusedGroup`](fused-group.md)
- Reference: [Content: `Callout`, `EmptyState` and prime components](content.md)
