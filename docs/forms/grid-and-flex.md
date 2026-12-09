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

`Grid` arranges fields in columns; `Flex` arranges growing content beside fixed-width asides.

![A product's form at two widths: in a wide window, the details beside an aside of status and category; in a narrow one, the aside under the details](/previews/forms/grid-and-flex.png)

## Usage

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

This grid places price, SKU and stock beside one another when its container has room.

## Options

Grid methods:

| Method | Takes | Does |
|---|---|---|
| [`columns`](#columns) | `impl Into<Columns>` | Sets the grid's columns |
| [`schema`](#schema) | components | Sets its components |
| [`column_span`](#column_span), [`column_start`](#column_start), [`column_order`](#column_order) | `Responsive` | Its place in its parent's grid |
| [`inline_label`](#inline_label) | | Sets its fields' labels beside their inputs |
| `hidden_on`, `visible_when`, `hidden_when`, `visible_to` | | Shows and hides it as a [section](section-and-fieldset.md#visibility) does |

Flex methods:

| Method | Takes | Does |
|---|---|---|
| [`from`](#from) | `ContainerSize` | The size from which the row forms |
| `schema` | components | Sets its components |
| `column_span`, `column_start`, `column_order` | `Responsive` | Its place in its parent's grid, as a [`Grid`'s](#column_span) |
| `hidden_on`, `visible_when`, `hidden_when`, `visible_to` | | Shows and hides it as a [section](section-and-fieldset.md#visibility) does |

## Container sizes

Layouts respond to their containing form, modal, slide-over or card. `ContainerSize` names the width where a responsive value begins to apply:

| `ContainerSize` | `Xs` | `Sm` | `Md` | `Lg` | `Xl` | `Xl2` | `Xl3` | `Xl4` | `Xl5` | `Xl6` | `Xl7` |
|---|---|---|---|---|---|---|---|---|---|---|---|
| From | 20 rem | 24 rem | 28 rem | 32 rem | 36 rem | 42 rem | 48 rem | 56 rem | 64 rem | 72 rem | 80 rem |

### `Responsive`

`Responsive::new(1).at(ContainerSize::Md, 2).at(ContainerSize::Xl, 3)` chooses one below 28 rem, two from 28 rem and three from 36 rem. `Responsive::all(2)` fixes the value at every width. The schema uses keys such as `{ "default": 1, "md": 2, "xl": 3 }`.

[`Responsive` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Responsive.html)

### `Columns`

Numeric `columns(n)` fits columns at a 14 rem minimum: one below `md`, two from `md`, three from `2xl`, four from `4xl`, five from `6xl` and the requested count from `7xl`. Thus `columns(2)` stacks below 28 rem. Explicit responsive counts apply as written, with at least one column.

## Grid

### `columns`

Sets the child grid's count, defaulting to up to two columns. Each child occupies one column unless it declares a span.

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Grid.html#method.columns)

### `schema`

Appends a tuple of up to 32 mixed children, or an array or `Vec` of one type.

[`schema` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Grid.html#method.schema)

### `column_span`

Sets the layout's span in its parent grid. Components accept a number, responsive spans or `ColumnSpan::Full`; `column_span_full()` fills the row.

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

[`column_span` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Grid.html#method.column_span)

### `column_start`

Sets the starting column, either fixed or responsive.

[`column_start` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Grid.html#method.column_start)

### `column_order`

Changes visual order, with negative values before unordered components and positive values after. `Responsive` can limit that change to certain widths. Keyboard and screen readers retain declaration order.

[`column_order` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Grid.html#method.column_order)

### `inline_label`

Places field labels beside their inputs from a 24 rem field width, giving labels a third of the row. They return above the controls below that width.

[`Grid` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Grid.html)

[`inline_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Grid.html#method.inline_label)

## The form's grid

Forms default to `columns(2)`. On that grid, and in sections, tabs and steps inheriting it, children occupy the full row by default. A layout declaring its own columns gives children one column each unless they set spans.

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

The form's `max_width` bounds its overall width; see [Lay out a form](layout.md).

## Flex

A flex row gives growing children the available space. Sections and groups with `without_grow()` use a 20 rem aside width. Shop places status and category beside the product details at a 48 rem form width:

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

### `from`

Chooses the container threshold where the row forms, such as `ContainerSize::Xl3` for 48 rem. Children stack below it. Without a threshold, the row applies at every width.

[`Flex` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Flex.html)

Both layouts use [section visibility options](section-and-fieldset.md#visibility) to propagate page, condition and policy restrictions to their children.

[`from` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Flex.html#method.from)

## Testing

Open the form to verify its schema can be built. Use browser checks for placement at different widths; layout does not change column writes. [Test forms](../testing/forms.md) covers page requests.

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
