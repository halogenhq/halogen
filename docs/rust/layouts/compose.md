---
title: "Compose sections, columns and tabs"
description: Combine sections, grids, tabs and width limits into forms that fit their containing page or modal.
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

Give a product form a clear main column, supporting controls and sections that fit a narrow modal as well as a wide page. Start with [typed fields](../forms/index.md) and their [shared options](../forms/field-basics.md).

## Group related fields in sections

Use sections for named groups and an unframed group for the main stack:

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

`components` and `schema` append children. They accept tuples of up to 32 mixed component types, or arrays and vectors of one type. Fields remain bound to their model; a layout doesn't permit a column from another model.

## Put a main column beside an aside

`Flex::from(ContainerSize::Xl3)` forms a row from 48rem of container space. Below that threshold the groups stack. `without_grow()` reserves an aside of 20rem while other children share the remaining space. This arrangement belongs inside the form; panel width determines how much room it receives.

## Set the form’s columns

A form defaults to up to two columns with full-row field spans. Set individual spans when using more:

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

A layout declaring its own columns instead gives each child a one-column default. Full-width Notes stays below the number, total and country.

## Fit the layout to its container [#container-sizes]

Explicit responsive values set exact thresholds:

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

The grid uses one column below 24rem, two from 24rem and four from 36rem. Numeric counts such as `columns(2)` use the standard fitting steps instead. [Container sizes](grid-and-flex.md#container-sizes) lists both behaviors.

## Group fields in tabs

Use tabs when users can open groups in any order:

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

The label's contract-derived key identifies the tab in `?tab=`. Error counts identify tabs with invalid fields, and a failed save reveals the relevant tab. A [wizard](wizard.md) adds step validation when order matters.

## Place labels beside controls [#set-labels-beside-their-inputs]

Apply an inherited inline-label setting to the layout:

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

At least 24rem of field space puts the label beside its input. Below that width it stays above. Keep labels meaningful even when a field hides them visually.

## Bound the form’s width [#bound-the-forms-width]

A form can impose a smaller limit than the surrounding page:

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

The same setting applies to schema-page forms. It doesn't widen the panel's own content area.

## List sections above the form

A table of contents links visible section headings:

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

Use distinct headings so each destination is recognizable. Links track the section in view while users scroll.

## Apply visibility to a group

`hidden_on` excludes an operation, `visible_when` and `hidden_when` follow form expressions, and `visible_for` applies a policy ability. Restrictions propagate to child fields. A layout with no visible children disappears. Presentation alone, such as a collapsed section, doesn't discard its values.


## See also

- Reference: [Sections and groups](section-and-fieldset.md)
- Reference: [Grid and Flex](grid-and-flex.md)
- Explanation: [Layout components](index.md)
- Testing: [Test forms](../testing/forms.md)
