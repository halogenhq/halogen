---
title: Lay out a form
description: Arrange fields in sections, columns, an aside and tabs that respond to their container’s width.
type: how-to
related:
  - layouts/section-and-fieldset
  - layouts/grid-and-flex
  - layouts/tabs
  - layouts/wizard
  - forms/field-basics
prerequisites:
  - forms
filament: Layout
---

Arrange a form’s fields in sections, columns and tabs that fit the width available to them.

Before you start: [Forms](../forms/index.md) explains typed fields and [Field basics](../forms/field-basics.md) covers their shared options.

## Group related fields in sections

Group related inputs in sections. A flex row can place those sections beside a status and organization aside:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A product form with Details, Pricing & inventory and Media sections, and Status and Organization sections showing Active, Featured on and the Headphones category."}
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

`form.components` and a layout's `schema` accept tuples of up to 32 mixed component types, or an array or `Vec` of one type. Repeated calls append components. Columns from another model fail compilation at the field that uses them.

[`Section`, `Fieldset` and `Group`](section-and-fieldset.md) documents grouping options.

## Put a main column beside an aside

Choose the width at which children sit side by side with `Flex::from`. Below that container size they stack. `without_grow()` reserves a 20 rem aside for a section or group; growing siblings divide the remaining width.

The example uses `ContainerSize::Xl3`, or 48 rem. Its details occupy the main column when room permits, with the aside stacked below in narrower forms.

## Set the form's columns

Forms have up to two columns by default, and their fields span the row. Give fields a one-column span to use a three-column form:

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="Number 10263, Total $378.00 and Shipping country United States share three columns above full-width Notes."}
# use app::*;
use halogen::form::{Form, TextInput, Textarea};
use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> {
form.columns(3).components((
    TextInput::new(Order::number).prefix("#").required().column_span(1),
    TextInput::new(Order::total).prefix("$").required().column_span(1),
    TextInput::new(Order::shipping_country).required().column_span(1),
    Textarea::new(Order::notes).rows(3).column_span_full(),
))
# }
# fn main() {}
```

Layouts with their own columns give children a one-column default span. A section without its own columns inherits the form grid and full-row spans. Layouts accept the same placement options as fields; `Flex` already fills the row. [Field basics](../forms/field-basics.md#place-in-the-grid) covers spans, starts and visual order.

## Fit the layout to its container [#container-sizes]

Breakpoints follow the containing form, modal, slide-over or card. For example, `columns(2)` stacks below 28 rem. The [`ContainerSize` reference](grid-and-flex.md#container-sizes) gives each numeric column count’s thresholds.

Use `Responsive` to choose explicit counts at different widths:

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="A grid of Ethan Carter’s Name, Email, Phone and Country inputs, four side by side in one row."}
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

This grid has one column below 24 rem, two from 24 rem and four from 36 rem. Explicit responsive counts apply as written, with at least one column. The schema uses container names such as `{ "default": 1, "sm": 2, "xl": 4 }`.

## Group fields in tabs

Keep related fields behind tabs when only one group needs to be visible at a time. The selected label’s slug is stored in `?tab=`, and each label displays and announces its validation-error count:

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="Order and Shipping tabs with cart and truck icons, the Order tab open on the number #10263 and the customer Ethan Carter."}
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

[`Tabs`](tabs.md) covers orientation, initial selection and badges. [`Wizard`](wizard.md) adds sequential steps with validation between them.

## Set labels beside their inputs

Apply `inline_label()` to a section, grid, group, fieldset or tab group. A field with at least 24 rem available puts its label in the first third of the row; smaller fields put labels above their inputs.

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="A Contact section with the Email and Phone labels set to the left of their inputs, holding Ethan Carter’s email and phone."}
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

Use `max_width` to limit a form that otherwise fills the page content. Widths range from `Width::Small` through `Width::SevenExtraLarge`, with `Width::Full` for all available space:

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

[Schema-page](../pages/schema-pages.md) forms use the same setting.

## List the sections above the form

`table_of_contents()` places links to visible section headings above the fields. They stay below the top bar during scrolling and identify the section in view:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A product form headed by links to its Details and Inventory sections, above the name and the SKU AUD-1001 in those sections."}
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

A layout can follow page restrictions with `hidden_on(Operation::Create)`, form-value [expressions](../forms/expressions.md#show-or-hide-a-group-of-fields) with `visible_when` or `hidden_when`, and policy access with [`visible_for`](../forms/field-authorization.md#hide-a-group-of-fields-from-some-users). Tabs and wizard steps accept these restrictions too. A layout disappears if it has no visible children.

## See also

- Reference: [`Section`, `Fieldset` and `Group`](section-and-fieldset.md)
- Reference: [`Grid`, `Flex` and container sizes](grid-and-flex.md)
- Reference: [`Tabs`](tabs.md)
- Reference: [`FusedGroup`](fused-group.md)
- Reference: [Content: `Callout`, `EmptyState` and prime components](content.md)
