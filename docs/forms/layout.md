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

Arrange a form so its fields fit the space available on pages, in modals and in narrow containers.

Before you start: [Forms](index.md) introduces typed fields; [Field basics](field-basics.md) covers their grid placement.

## Group related fields in sections

Use sections for related fields, and combine them with a flex row when the form needs an aside:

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

`Flex::from` chooses the container size where children become a row. Below it, they stack. A section or group with `without_grow()` takes a 20 rem aside width; growing children share the remaining space.

The example uses `ContainerSize::Xl3`, or 48 rem. Its details occupy the main column when room permits, with the aside stacked below in narrower forms.

## Set the form's columns

Forms default to up to two columns. On the form grid and layouts inheriting its columns, components span the whole row unless they specify a span. Layouts defining their own columns, such as `Grid`, `Group`, `Fieldset` or a section with `columns`, give each child one column by default.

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

Layouts occupy the parent grid through the same placement options as fields. `column_span_full` spans every column; `Flex` already spans the row. [Field basics](field-basics.md#place-in-the-grid) covers spans, starts and visual order.

## Fit the layout to its container [#container-sizes]

Layout breakpoints measure their containing form, modal, slide-over or card. A numeric `columns(2)` fits two columns at 28 rem and stacks below that width. The [`ContainerSize` reference](grid-and-flex.md#container-sizes) lists thresholds for each count.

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

Tabs show one group at a time and remember its label slug in `?tab=`. Each tab announces and displays its validation-error count:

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

`inline_label()` is available on sections, grids, groups, fieldsets and tab groups. At 24 rem, each field gives a third of its row to the label. Narrower fields put labels above their inputs.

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

Forms fill the page's content width by default. Use `max_width` for shorter forms, choosing `Width::Small` through `Width::SevenExtraLarge`, or `Width::Full`:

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

[Schema-page](../panels/schema-pages.md) forms use the same setting.

## List the sections above the form

`table_of_contents()` adds links to visible section headings. The links stay below the top bar while scrolling and mark the section in view:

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

Use `hidden_on(Operation::Create)` for page-specific visibility, or a [condition](conditions.md#show-or-hide-a-group-of-fields) with `visible_when` or `hidden_when`. Use [`visible_to`](field-authorization.md#hide-a-group-of-fields-from-some-users) for policy-based access. These methods also apply to tabs and wizard steps. Empty layouts disappear when none of their children is visible.

## See also

- Reference: [`Section`, `Fieldset` and `Group`](section-and-fieldset.md)
- Reference: [`Grid`, `Flex` and container sizes](grid-and-flex.md)
- Reference: [`Tabs`](tabs.md)
- Reference: [`FusedGroup`](fused-group.md)
- Reference: [Content: `Callout`, `EmptyState` and prime components](content.md)
