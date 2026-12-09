---
title: Grid, Flex and container sizes
description: Lay a form's components out in columns or in a row that respond to the width of their container, not the window's.
type: reference
related:
  - forms/layout
  - forms/section-and-fieldset
  - forms/fused-group
  - forms/field-basics
prerequisites:
  - forms
filament: Grid
preview: A product's form with its name, slug and category, and a Pricing & inventory section that lays its price, SKU and stock out in three columns.
---

`Grid` lays components out in columns, and `Flex` lays them out in a row, a main column beside an aside. Both respond to the width of the container they sit in, measured in container sizes.

![A product's form at two widths: in a wide window, the details beside an aside of status and category; in a narrow one, the aside under the details](/previews/forms/grid-and-flex.png)

## Usage

A product's price, SKU and stock share a row once there's room for three:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{ContainerSize, Form, Grid, Responsive, Section, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            TextInput::new(Product::slug).required().unique(),
            Select::relationship(Product::category_id, Category::name).required(),
            Section::new("Pricing & inventory").schema((Grid::new()
                .columns(Responsive::new(1).at(ContainerSize::Md, 3))
                .schema((
                    TextInput::new(Product::price).prefix("$").required().min_value(0.0),
                    TextInput::new(Product::sku).required().max_length(32).unique(),
                    TextInput::new(Product::stock).min_value(0).suffix("units"),
                )),)),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
# fn main() {}
```

## Container sizes

Every layout measures the region that holds it rather than the window. A grid's columns, a `Flex` row's `from` and a section's `aside` respond to the width of the form, the modal, the slide-over or the card they sit in, so one form lays out alike on a page, in an action's modal and beside a relation manager. These widths are the `ContainerSize`s of `halogen::form`, each the width from which a value holds:

| `ContainerSize` | `Xs` | `Sm` | `Md` | `Lg` | `Xl` | `Xl2` | `Xl3` | `Xl4` | `Xl5` | `Xl6` | `Xl7` |
|---|---|---|---|---|---|---|---|---|---|---|---|
| From | 20 rem | 24 rem | 28 rem | 32 rem | 36 rem | 42 rem | 48 rem | 56 rem | 64 rem | 72 rem | 80 rem |

### `Responsive`

A `Responsive<T>` gives a value at each size. `Responsive::new(1).at(ContainerSize::Md, 2).at(ContainerSize::Xl, 3)` holds 1 in a container narrower than 28 rem, 2 from there, and 3 from 36 rem. `Responsive::all(2)` holds 2 at every size, as a bare value such as `column_span(2)` does. The schema writes it under Tailwind's container names, as `{ "default": 1, "md": 2, "xl": 3 }`, which every renderer reads.

[`Responsive` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Responsive.html)

### `Columns`

A count of columns, as every `columns` method takes it, is a bare number or a `Responsive` one. A bare `columns(n)` shows as many of its `n` columns as keep at least 14 rem each in the container: one below `md`, two from `md`, three from `2xl`, four from `4xl`, five from `6xl`, and all of them from `7xl`. So `columns(2)` sets two fields side by side in a section 28 rem wide and stacks them in a narrower one, such as an aside or a phone's screen, with no step to write. A `Responsive` count holds as written, at least one column at each size, for a grid that wants other steps.

## Grid

| Method | Takes | Does |
|---|---|---|
| [`columns`](#columns) | `impl Into<Columns>` | Sets the grid's columns |
| [`schema`](#schema) | components | Sets its components |
| [`column_span`](#column_span), [`column_start`](#column_start), [`column_order`](#column_order) | `Responsive` | Its place in its parent's grid |
| [`inline_label`](#inline_label) | | Sets its fields' labels beside their inputs |
| `hidden_on`, `visible_when`, `hidden_when`, `visible_to` | | Shows and hides it as a [section](section-and-fieldset.md#visibility) does |

### `columns`

Lays the components out in as many of two columns as keep 14 rem each, unless set. Each component spans one column unless its `column_span` widens it.

### `schema`

Sets the grid's components: a tuple of up to 32, or an array or a `Vec` of one type.

### `column_span`

How many of its parent grid's columns a component spans: a number, a `Responsive` of numbers, or `ColumnSpan::Full`. `column_span_full()` spans every column. Every component, field or layout, takes it.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> { form.components((
Grid::new().columns(3).schema((
    TextInput::new(Product::name).column_span(Responsive::new(1).at(ContainerSize::Xl2, 2)),
    TextInput::new(Product::sku),
))
# ,)) }
# fn main() {}
```

### `column_start`

The column a component starts at, at every size or at some.

### `column_order`

Moves a component before the others in its grid's order with a negative number, or after them with a positive one, at every size or at some, as `column_order(Responsive::new(-1).at(ContainerSize::Xl2, 0))` puts a summary first in a narrow column and back in its place in a wide one. The order moves what the eye sees, while the keyboard and screen readers follow the form's own order.

### `inline_label`

Sets each field's label beside its input, in a third of the row, once the field's container is `sm` wide, 24 rem, and back above it in a narrower one.

[`Grid` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Grid.html)

## The form's grid

The form sets its components on a grid of `columns(2)`, unless `form.columns(..)` sets another count. On the form's own grid, and in a `Section`, a `Tab` or a `Step` that keeps the form's columns, each component spans every column unless its `column_span` says otherwise. In a layout with columns of its own (a `Grid`, a `Group`, a `Fieldset`, or a `Section`, a `Tab` or a `Step` with `columns`) each component spans one column unless its `column_span` widens it.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Customer;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.columns(2).components((
        TextInput::new(Customer::name).required().max_length(255),
        TextInput::new(Customer::email).email().required().column_span(1),
        TextInput::new(Customer::phone).tel().column_span(1),
    ))
}
# fn main() {}
```

How wide the form itself grows is the form's `max_width`, in [Lay out a form](layout.md).

## Flex

`Flex` lays its components out in a row once its container reaches a size, and under one another below it. In the row, a `Section` or a `Group` with `without_grow()` keeps the fixed width of an aside, 20 rem, and the others share the rest, as a main column and a sidebar do. Shop's product form keeps its status and category in view beside the details, side by side once the form is 48 rem wide:

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::{Category, Product};
# fn form(form: Form<Product>) -> Form<Product> { form.components((
Flex::new().from(ContainerSize::Xl3).schema((
    Group::new().schema((Section::new("Details").columns(2).schema((
        TextInput::new(Product::name).required().max_length(255),
        TextInput::new(Product::slug).required().unique(),
    )),)),
    Group::new().without_grow().schema((
        Section::new("Status").schema((Toggle::new(Product::featured),)),
        Section::new("Organization").schema((Select::tree(
            Product::category_id,
            Category::name,
            Category::parent_id,
        )
        .required(),)),
    )),
))
# ,)) }
# fn main() {}
```

| Method | Takes | Does |
|---|---|---|
| [`from`](#from) | `ContainerSize` | The size from which the row forms |
| `schema` | components | Sets its components |
| `column_span`, `column_start`, `column_order` | `Responsive` | Its place in its parent's grid, as a [`Grid`'s](#column_span) |
| `hidden_on`, `visible_when`, `hidden_when`, `visible_to` | | Shows and hides it as a [section](section-and-fieldset.md#visibility) does |

### `from`

Forms the row once the container is that wide, 48 rem for `Xl3`, and stacks the components in a narrower one. Without `from`, the row holds at every width.

[`Flex` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Flex.html)

## Testing

Layout changes what the page shows, never what a save writes. A test that opens the form catches a layout the page can't build. See [Test forms](../testing/forms.md):

```rust,no_run,test_harness {title="tests/products.rs"}
use app::admin::resources::ProductResource;
use app::models::User;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_product_form_opens(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.halogen()
        .create::<ProductResource>()
        .acting_as(&admin)
        .await
        .assert_ok();
    Ok(())
}
```

## See also

- How-to: [Lay out a form](layout.md)
- Reference: [`Section`, `Fieldset` and `Group`](section-and-fieldset.md)
- Reference: [`FusedGroup`](fused-group.md)
- Concept: [The schema](../core-concepts/schema.md)
- [`ContainerSize` on docs.rs](https://docs.rs/halogen/latest/halogen/form/enum.ContainerSize.html)
