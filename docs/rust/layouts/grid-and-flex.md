---
title: "Grid, Flex and container sizes"
description: Arrange typed components in container-responsive columns or a row with a fixed-width aside.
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

`Grid` arranges children in columns; `Flex` shares a row between growing content and asides.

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

**Binds to:** fields or entries belonging to the containing form or infolist model. **Compiles only on:** children implementing the containing component trait. No layout stores a value of its own.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Columns](#columns) | `columns` | `impl Into<Columns>` | Set the child grid. |
| [Children](#schema) | `schema` | Components | Append model-bound children. |
| [Column span](#column_span) | `column_span / column_span_full` | Fixed or responsive span | Occupy parent columns. |
| [Starting column](#column_start) | `column_start` | Fixed or responsive `u8` | Choose a starting column. |
| [Visual order](#column_order) | `column_order` | Fixed or responsive `i16` | Change visual order. |
| [Inline labels](#inline_label) | `inline_label` | Flag | Place labels beside controls. |
| [Row threshold](#from) | `from` | `ContainerSize` | Form a Flex row. |

`Grid` supports columns and inline labels. Both layouts support schema children, parent-grid placement and the [shared visibility rules](section-and-fieldset.md#visibility).

## Container sizes

| Size | Minimum width | Size | Minimum width |
|---|---|---|---|
| `Xs` | 20rem | `Xl2` | 42rem |
| `Sm` | 24rem | `Xl3` | 48rem |
| `Md` | 28rem | `Xl4` | 56rem |
| `Lg` | 32rem | `Xl5` | 64rem |
| `Xl` | 36rem | `Xl6` | 72rem |
| `Xl7` | 80rem | | |

`Responsive::new(1).at(ContainerSize::Md, 2)` uses one below 28rem and two above. `Responsive::all(2)` selects two throughout. Explicit counts clamp to at least one.

Numeric `Columns` fit 14rem columns through standard steps: one below 28rem, two from 28rem, three from 42rem, four from 56rem, five from 72rem, and the requested count from 80rem. They stop at the requested count.

## Grid placement


### Columns [#columns]

`Grid::columns` sets a child grid, defaulting to up to two columns. Each child defaults to one column here.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Grid.html#method.columns).

### Children [#schema]

`schema` appends a mixed tuple, array or vector of children. A mixed tuple holds up to 32 component types.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Grid.html#method.schema).

### Column span [#column_span]

Set a fixed or responsive parent-grid span. `column_span_full()` fills a row. A child can span two columns while another occupies one:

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

[API](https://docs.rs/halogen/latest/halogen/form/struct.Grid.html#method.column_span).

### Starting column [#column_start]

Choose a fixed or responsive starting column without changing declaration order.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Grid.html#method.column_start).

### Visual order [#column_order]

Negative order values precede unordered components; positive values follow. Keyboard and screen-reader order remains the declaration order.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Grid.html#method.column_order).

### Inline labels [#inline_label]

Labels occupy the first third of a field row from 24rem of field space. Narrower fields keep labels above their controls.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Grid.html#method.inline_label).

## The form’s grid

A form's fields fill its row unless given a span:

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

Layouts without their own columns inherit this arrangement. Set `Form::max_width` when the form needs a narrower limit than the page.

## Flex rows


### Row threshold [#from]

`Flex::from` chooses the container threshold for a row. Growing children share the remaining width; a section or group with `without_grow()` forms a 20rem aside. Below the threshold children stack.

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

[API](https://docs.rs/halogen/latest/halogen/form/struct.Flex.html#method.from).

## Testing

Request the resource page and assert its form, then inspect container resizing in browser tests. An HTTP test establishes access but cannot establish pixel layout:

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

- How-to: [Compose sections, columns and tabs](compose.md)
- Reference: [Field basics](../forms/field-basics.md)
- Explanation: [Layout components](index.md)
- Testing: [Test forms](../testing/forms.md)
