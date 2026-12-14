---
title: "Grid, Flex and container sizes"
description: Arrange fields in a grid or give a row a fixed-width aside.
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

Choose `Grid` to align fields in columns. Choose `Flex` to place an aside next to content that takes the remaining width. Both respond to their container.

## Usage

`ProductResource::form` keeps name, slug and category above **Pricing & inventory**. Inside the section, a `Grid` puts price, SKU and stock in one column until it has 28rem. At `ContainerSize::Md` it switches directly to three.

::include[../../../rust/examples/shop/docs/layouts/src/grid_and_flex.rs#layouts/grid-and-flex/1]{meta='title="src/admin/resources/products.rs" preview="A product’s form with its name, slug and category, and a Pricing & inventory section that lays its price, SKU and stock out in three columns."'}

**Binds to:** The children's columns. The layout itself has no stored value. `ProductResource::table` uses the same product name as the record title for search.

**Compiles only on:** Children that implement `FormComponent` in a form or `InfolistComponent` in an infolist for the enclosing model.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Columns](#columns) | `Grid::columns` | `impl Into<Columns>` | Divide the available width. |
| [Children](#schema) | `schema` | Components | Append fields or entries. |
| [Column span](#column_span) | `column_span`, `Grid::column_span_full` | Span or responsive spans, or a flag for the full row | Size the layout in its parent. |
| [Starting column](#column_start) | `column_start` | Fixed or responsive `u8` | Choose the first parent column. |
| [Visual order](#column_order) | `column_order` | Fixed or responsive `i16` | Move the layout within its parent. |
| [Inline labels](#inline_label) | `Grid::inline_label` | Flag | Put labels beside inputs where they fit. |
| [Row threshold](#from) | `Flex::from` | `ContainerSize` | Stack children below this width. |

Both layouts follow the [visibility rules for sections](section-and-fieldset.md#visibility).

## Container sizes

Each size measures the layout's container. A form in a modal can reach a different size than the page behind it.

| Size | Minimum width | Size | Minimum width |
|---|---|---|---|
| `Xs` | 20rem | `Xl2` | 42rem |
| `Sm` | 24rem | `Xl3` | 48rem |
| `Md` | 28rem | `Xl4` | 56rem |
| `Lg` | 32rem | `Xl5` | 64rem |
| `Xl` | 36rem | `Xl6` | 72rem |
| `Xl7` | 80rem | | |

Use `Responsive::new(1).from(ContainerSize::Md, 2)` for one column below 28rem and two from 28rem up. To keep two columns at every width, pass `Responsive::all(2)`. The grid treats counts below one as one.

A numeric count uses steps that leave at least 14rem per column until the final step. The grid starts at one, then fits two at 28rem, three at 42rem, four at 56rem and five at 72rem. At 80rem it uses the requested count. It never exceeds that count.

## Grid placement

### Columns [#columns]

`Grid::columns` controls the grid inside the layout. By default the grid fits up to two columns and gives each child one.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Grid.html#method.columns).

### Children [#schema]

Call `schema` on either layout to append children. Pass a tuple of up to 32 mixed components, or an array or vector of one type.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Grid.html#method.schema).

### Column span [#column_span]

`column_span` sizes a component in its parent. `Grid::column_span_full` gives the grid a row of its own. Add this grid to the product form's `components` tuple. At 42rem the name takes two columns and the SKU takes one.

::include[../../../rust/examples/shop/docs/layouts/src/grid_and_flex.rs#layouts/grid-and-flex/2]{meta='preview="A three-column grid holding the Name input, Aria Wireless Headphones, and the SKU input, AUD-1001."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Grid.html#method.column_span).

### Starting column [#column_start]

Use `column_start` to leave space before a layout. Pass a fixed column or vary it with `Responsive`.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Grid.html#method.column_start).

### Visual order [#column_order]

`column_order` places negative values before components with no order and positive values after them. Keyboard and screen-reader navigation follow declaration order.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Grid.html#method.column_order).

### Inline labels [#inline_label]

`Grid::inline_label` gives the label the first third of the field once the field has 24rem. In narrower fields the label stays above the input.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Grid.html#method.inline_label).

## The form’s grid

Fields directly in a `Form` take a full row by default. In this `Form<Customer>`, only email and phone request a single column. They share the second row when two columns fit.

::include[../../../rust/examples/shop/docs/layouts/src/grid_and_flex.rs#layouts/grid-and-flex/3]{meta='preview="A customer form with Name across the full row and Email and Phone side by side below it, for Ethan Carter."'}

Layouts without their own column count inherit the form's arrangement. Use `Form::max_width` to [limit the form's width](compose.md#bound-the-forms-width).

## Flex rows

### Row threshold [#from]

`Flex` keeps children side by side at every width unless you set `Flex::from`. Add this row to the product form. At 48rem the second `Group` keeps **Status** and **Organization** in a 20rem aside. **Details** gets the rest. Below 48rem the groups stack.

::include[../../../rust/examples/shop/docs/layouts/src/grid_and_flex.rs#layouts/grid-and-flex/4]{meta='preview="A product form with a Details section of name and slug, a Status section with Featured on and an Organization section showing the Headphones category."'}

Use `without_grow` on a `Group` or `Section` for an aside. Growing children split the remaining width.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Flex.html#method.from).

## Testing

`the_product_form_opens` creates an admin and requests the Create page for `ProductResource`. Its `assert_ok` checks access.

::include[../../../rust/examples/shop/docs/layouts/tests/samples/grid_and_flex.rs#layouts/grid-and-flex/5]{meta='title="tests/products.rs"'}

Check placement in a browser. Resize the section across 28rem and check that all three inputs move onto one row.

## See also

- How-to: [Compose sections, columns and tabs](compose.md)
- Reference: [Field basics](../forms/field-basics.md)
- Explanation: [Layout components](index.md)
- Testing: [Test forms](../testing/forms.md)
