---
title: Grid, Flex and container sizes
description: Lay a form's components out in columns or in a row that respond to the width of their container, not the window's.
type: reference
related:
  - layouts/compose
  - layouts/section-and-fieldset
  - layouts/fused-group
  - forms/field-basics
prerequisites:
  - forms
filament: Grid
---

`Grid` lays components out in columns; `Flex` shares a row between growing content and fixed-width asides.

## Usage

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A product's form with its name, slug and category, and a Pricing & inventory section that lays its price, SKU and stock out in three columns."}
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

The pricing grid uses one column below 28 rem and three from that container width. Price, SKU and stock therefore stack in a narrow card and appear beside one another in a wider form.

## Options

`Grid` controls:

| Method | Takes | Does |
|---|---|---|
| [`columns`](#columns) | `impl Into<Columns>` | Sets the grid's columns |
| [`schema`](#schema) | components | Sets its components |
| [`column_span`](#column_span), [`column_start`](#column_start), [`column_order`](#column_order) | `Responsive` | Its place in its parent's grid |
| [`inline_label`](#inline_label) | | Sets its fields' labels beside their inputs |
| `hidden_on`, `visible_when`, `hidden_when`, `visible_for` | | Shows and hides it as a [section](section-and-fieldset.md#visibility) does |

`Flex` controls:

| Method | Takes | Does |
|---|---|---|
| [`from`](#from) | `ContainerSize` | The size from which the row forms |
| `schema` | components | Sets its components |
| `column_span`, `column_start`, `column_order` | `Responsive` | Its place in its parent's grid, as a [`Grid`'s](#column_span) |
| `hidden_on`, `visible_when`, `hidden_when`, `visible_for` | | Shows and hides it as a [section](section-and-fieldset.md#visibility) does |

## Container sizes

Breakpoints measure the containing form, modal, slide-over or card. They do not measure the browser window. Each `ContainerSize` starts at the following width:

| `ContainerSize` | `Xs` | `Sm` | `Md` | `Lg` | `Xl` | `Xl2` | `Xl3` | `Xl4` | `Xl5` | `Xl6` | `Xl7` |
|---|---|---|---|---|---|---|---|---|---|---|---|
| From | 20 rem | 24 rem | 28 rem | 32 rem | 36 rem | 42 rem | 48 rem | 56 rem | 64 rem | 72 rem | 80 rem |

### `Responsive`

`Responsive::new(1).at(ContainerSize::Md, 2).at(ContainerSize::Xl, 3)` selects one below 28 rem, two from 28 rem and three from 36 rem. `Responsive::all(2)` uses two at every width. The schema represents these steps with keys such as `{ "default": 1, "md": 2, "xl": 3 }`.

[`Responsive` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Responsive.html)

### `Columns`

A numeric count fits columns with a 14 rem minimum. It uses one below `md`, two from `md`, three from `2xl`, four from `4xl` and five from `6xl`, up to the requested count. From `7xl`, it uses the requested count. For example, `columns(2)` stacks below 28 rem. Explicit `Responsive` counts apply at their declared thresholds and are clamped to at least one.

## Grid

### `columns`

`Grid::columns` sets the child grid's count. The default fits up to two columns. Children occupy one column each unless they specify a span.

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Grid.html#method.columns)

### `schema`

`Grid::schema` appends children. It accepts a tuple mixing up to 32 component types, or an array or `Vec` containing one type.

[`schema` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Grid.html#method.schema)

### `column_span`

`Grid::column_span` sets how many parent-grid columns the layout occupies. It accepts fixed or responsive spans and `ColumnSpan::Full`. `column_span_full()` fills a row. Children use the same placement API:

```rust,standalone_crate {preview="A three-column grid holding the Name input, Aria Wireless Headphones, and the SKU input, AUD-1001."}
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

`Grid::column_start` chooses a starting column with either a fixed number or responsive values.

[`column_start` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Grid.html#method.column_start)

### `column_order`

`Grid::column_order` adjusts visual order. Negative values precede unordered components; positive values follow them. Use `Responsive` to vary the order by container size. Keyboard navigation and screen readers follow declaration order.

[`column_order` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Grid.html#method.column_order)

### `inline_label`

`Grid::inline_label` places each field's label beside its control when that field is at least 24 rem wide. Labels occupy a third of the row and move above the control at narrower widths.

[`inline_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Grid.html#method.inline_label)

[`Grid` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Grid.html)

## The form's grid

A form defaults to `columns(2)`, with each child spanning the full row. Sections, tabs and steps that inherit the form grid keep this behavior. A layout that declares its own columns instead gives each child one column unless it specifies a span:

```rust,standalone_crate {preview="A customer form with Name across the full row and Email and Phone side by side below it, for Ethan Carter."}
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

Set the form's `max_width` to bound its overall width; [Lay out a form](compose.md) covers that choice.

## Flex

Growing children share the space remaining beside asides. A section or group with `without_grow()` takes a 20 rem aside width. This product layout places status and category beside the details from 48 rem; below that width, the aside stacks beneath the details:

```rust,standalone_crate {preview="A product form with a Details section of name and slug, a Status section with Featured on and an Organization section showing the Headphones category."}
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

`Flex::from` selects the container threshold at which children form a row. `ContainerSize::Xl3` means 48 rem. Below the threshold they stack; omitting it keeps a row at every width.

[`from` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Flex.html#method.from)

[`Flex` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Flex.html)

Both layouts pass [section visibility options](section-and-fieldset.md#visibility) to their children, including page, expression and policy restrictions.

## Testing

Request the form to check schema construction. Use browser assertions at different container widths to verify placement; the layout leaves each field's write behavior intact. [Test forms](../testing/forms.md) explains the request helpers.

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

- How-to: [Lay out a form](compose.md)
- Reference: [`Section`, `Fieldset` and `Group`](section-and-fieldset.md)
- Reference: [`FusedGroup`](fused-group.md)
- Concept: [The schema](../concepts/schema-and-renderers.md)
- [`ContainerSize` on docs.rs](https://docs.rs/halogen/latest/halogen/form/enum.ContainerSize.html)
