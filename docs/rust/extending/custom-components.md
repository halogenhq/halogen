---
title: Integrate custom fields, columns and entries
description: Draw a field, column, entry, filter or layout with your own component, typed in Rust and registered in an asset module.
type: how-to
related:
  - extending/asset-modules
  - extending/custom-elements
  - extending/themes
  - pages/custom-pages
  - testing/extensions
prerequisites:
  - concepts/schema-and-renderers
filament: Custom fields
---

Draw Shop's stock as a stepper on the product form, a bar in the list and on the View page, a slider above the list that filters it, and a shelf tag around the product's prices, each bound to Shop's typed product columns. Read [the schema and renderers](../concepts/schema-and-renderers.md) first; the browser's half of each component is in [Draw custom components](../../shared/custom-components.md).

Every custom kind takes the options its built-ins take: a custom field is a field with the [field options](../forms/field-basics.md), live updates among them, a custom column sorts, searches, aligns and takes a tooltip and a description, a custom filter takes the [filter options](../tables/filter-basics.md), and a custom layout spans, orders and hides as a [group](../layouts/index.md) does.

## Generate the component

```shell
laravel make:halogen-component StockStepper
```

The command writes the Rust declaration, the renderer's component, the component's schema and the asset module's registration. `--column` and `--entry` write a read-only display instead. The first component you generate also writes the extension build's configuration and scripts. A filter's and a layout's declaration are a few lines of Rust, which you write as this page shows.

A field, a column and an entry start with a text value, `type Value = String` in Rust and a `string` in the schema. Change both to your column's type before you build, and follow the other instructions the command prints. The panel's renderer supplies the frontend stubs.

## Type the props and the value [#type-the-props]

Each kind's trait names the component that the asset module registers, the props it receives beside the built-in's, and for a field, a column or an entry, the value it writes or shows:

```rust,standalone_crate {title="src/admin/components/stock_stepper.rs"}
use halogen::custom::CustomField;
use serde::Serialize;

/// What the `StockStepper` control receives besides its field's props.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockStepperProps {
    /// How many units one press of a button adds or takes away.
    pub step: i32,
}

pub struct StockStepper;

impl CustomField for StockStepper {
    const COMPONENT: &'static str = "StockStepper";
    type Props = StockStepperProps;
    type Value = i32;
}
# fn main() {}
```

`Props` holds your component's own configuration, apart from the field's standard props, and serializes its names in camelCase. `Value` is the type of the column the component binds to, without its `Option`: the stepper writes Shop's stock, an `i32`. A field's `Value` implements [`FormValue`](https://docs.rs/halogen/latest/halogen/form/trait.FormValue.html), which decodes what the browser sends, as every built-in field's value does. A column or an entry only shows its value, so any type of column will do.

The component's `.schema.json` describes both, the props as the schema itself and the value under `$defs`, named for the component:

```json {title="resources/js/halogen/stock-stepper.schema.json"}
{
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "title": "StockStepperProps",
    "description": "What the `StockStepper` control receives besides its field's props.",
    "type": "object",
    "properties": {
        "step": {
            "description": "How many units one press of a button adds or takes away.",
            "type": "integer"
        }
    },
    "required": ["step"],
    "additionalProperties": false,
    "$defs": {
        "StockStepperValue": {
            "description": "The units on the shelf.",
            "type": "integer"
        }
    }
}
```

Keep the schema in step with the struct and the column, and generate its TypeScript from it, so that the frontend never types its props or its value by hand. `--unreachableDefinitions` writes the definitions under `$defs` too, here `StockStepperValue` beside `StockStepperProps`:

```shell
npx json2ts -i 'resources/js/halogen/*.schema.json' -o resources/js/halogen --unreachableDefinitions
```

## Bind the field to a column

Use the declaration in the resource's form:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# mod components {
#     #[derive(serde::Serialize)]
#     pub struct StockStepperProps {
#         pub step: i32,
#     }
#     pub struct StockStepper;
#     impl halogen::custom::CustomField for StockStepper {
#         const COMPONENT: &'static str = "StockStepper";
#         type Props = StockStepperProps;
#         type Value = i32;
#     }
# }
use halogen::custom::CustomField;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::components::{StockStepper, StockStepperProps};
use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            StockStepper::new(Product::stock, StockStepperProps { step: 10 })
                .label("Stock")
                .required()
                .live_on_blur(),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
# fn main() {}
```

Import `CustomField` for its constructor. `Product::stock` is the column it writes, and validation, field authorization and the input's decoding apply as they do to a `TextInput`: a value that doesn't decode as an `i32` fails the field's validation with "The stock field is invalid." A custom field is live as a built-in is: `live`, `live_on_blur`, `live_debounced` and `after_state_updated` send its value to the server and update the form's other fields.

The field binds to a column of its `Value` or of an `Option` of it, which may hold none and makes the field nullable. Any other column doesn't compile:

```rust,compile_fail,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# mod components {
#     #[derive(serde::Serialize)]
#     pub struct StockStepperProps {
#         pub step: i32,
#     }
#     pub struct StockStepper;
#     impl halogen::custom::CustomField for StockStepper {
#         const COMPONENT: &'static str = "StockStepper";
#         type Props = StockStepperProps;
#         type Value = i32;
#     }
# }
use halogen::custom::CustomField;
use halogen::form::Form;

use crate::components::{StockStepper, StockStepperProps};
use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components((StockStepper::new(Product::sku, StockStepperProps { step: 10 }),))
}
# fn main() {}
```

The compiler says "a component whose `Value` is `i32` can't bind to a column of type `String`". Bind the component to another column, or declare another component whose `Value` is the column's type. A custom column and a custom entry bind by the same rule.

A custom control needs no endpoint of its own. Its component writes the value through the field's `onChange`, as Shared describes, and the resource saves it with the rest of the form.

## Register the asset module

Declare the module, with the names of its components, on every panel that uses them:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{AssetModule, Panel};
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .asset_module(
            AssetModule::new::<React>("/build/halogen-extensions.js").components([
                "StockStepper",
                "StockLevel",
                "StockLevelEntry",
                "StockSlider",
                "ShelfTag",
            ]),
        )
}
# fn main() {}
```

The module's renderer must be the panel's, and its registrations must use the names of the Rust constants and of the list. The boot checks the declarations without running JavaScript, so a listed name doesn't prove that its loader resolves.

Build with `npm run build:halogen`, and deploy the entry with every chunk it emits. The [asset module contract](../../shared/asset-module-contract.md) explains loaders and the import map's externals.

## Add a column

A custom column draws each cell with your component, from the record's value and its props:

```rust,standalone_crate {title="src/admin/components/stock_level.rs"}
use halogen::custom::{CustomColumn, CustomEntry};
use serde::Serialize;

/// What the stock's bar receives, in a cell and in an entry.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockLevelProps {
    /// Below this many units, the bar shows the warning color.
    pub reorder_at: i32,
    /// The number of units that fills the bar.
    pub full_at: i32,
}

/// The shop reorders below 10 units, and a full shelf holds 100.
pub const LEVELS: StockLevelProps = StockLevelProps { reorder_at: 10, full_at: 100 };

pub struct StockLevel;

impl CustomColumn for StockLevel {
    const COMPONENT: &'static str = "StockLevel";
    type Props = StockLevelProps;
    type Value = i32;
}

pub struct StockLevelEntry;

impl CustomEntry for StockLevelEntry {
    const COMPONENT: &'static str = "StockLevelEntry";
    type Props = StockLevelProps;
    type Value = i32;
}
# fn main() {}
```

Bind it in the table, with the options a `TextColumn` takes:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# mod components {
#     #[derive(serde::Serialize)]
#     pub struct StockLevelProps {
#         pub reorder_at: i32,
#         pub full_at: i32,
#     }
#     pub const LEVELS: StockLevelProps = StockLevelProps { reorder_at: 10, full_at: 100 };
#     pub struct StockLevel;
#     impl halogen::custom::CustomColumn for StockLevel {
#         const COMPONENT: &'static str = "StockLevel";
#         type Props = StockLevelProps;
#         type Value = i32;
#     }
# }
use halogen::custom::CustomColumn;
use halogen::form::{Form, TextInput};
use halogen::table::{Alignment, Table, TextColumn};

use crate::components::{LEVELS, StockLevel};
use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required(),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name).searchable(),
            StockLevel::new(Product::stock, LEVELS)
                .label("Stock")
                .sortable()
                .alignment(Alignment::End)
                .description(Product::sku)
                .tooltip_with(|product: &Product| {
                    Some(format!("{} units on the shelf", product.stock))
                }),
        ))
    }
}
# fn main() {}
```

`tooltip` shows a fixed text on hover or focus of each cell, and `tooltip_with` a text per record, which the list computes on the server. `description` shows another column's value below the component, smaller and muted, and `description_with` a text per record. `searchable`, `searchable_individually`, `without_global_search` and `without_search_folding` include the column in the table's search, and compile only on a text column, as a `TextColumn`'s do.

The component receives the record's projected values and your props. Compute only what this user may read: the browser receives every prop, whether the component prints it or not. A record whose column holds none gives the component `null`.

## Add an entry

A custom entry shows the same information on the View page:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# mod components {
#     #[derive(serde::Serialize)]
#     pub struct StockLevelProps {
#         pub reorder_at: i32,
#         pub full_at: i32,
#     }
#     pub const LEVELS: StockLevelProps = StockLevelProps { reorder_at: 10, full_at: 100 };
#     pub struct StockLevelEntry;
#     impl halogen::custom::CustomEntry for StockLevelEntry {
#         const COMPONENT: &'static str = "StockLevelEntry";
#         type Props = StockLevelProps;
#         type Value = i32;
#     }
# }
use halogen::custom::CustomEntry;
use halogen::entries::{Infolist, TextEntry};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::components::{LEVELS, StockLevelEntry};
use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required(),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }

    fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            TextEntry::new(Product::name),
            StockLevelEntry::new(Product::stock, LEVELS).label("Stock"),
        ))
    }
}
# fn main() {}
```

Import `CustomEntry` where you use it. Give the column and the entry distinct names when they draw differently, and list both in the module that registers them.

## Add a filter

A custom filter's component draws the filter's control above the list and writes its value, a typed `Input` that the resource's `#[filter]` method reads, as a [`QueryFilter`'s form](../tables/query-filter.md#schema) does:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::Input;
use halogen::custom::CustomFilter;
use halogen::form::{Form, TextInput};
use halogen::table::{Indicator, Table, TextColumn};
use laravel::db::Builder;
use serde::{Deserialize, Serialize};

use crate::models::{Product, ProductPolicy, User};

/// The stock a slider of two thumbs keeps, in units.
#[derive(Input, Serialize, Deserialize)]
pub struct StockBounds {
    pub min: i32,
    pub max: i32,
}

/// What the slider receives besides the filter's props.
#[derive(Serialize)]
pub struct StockSliderProps {
    /// The slider's end, the most units a shelf holds.
    pub most: i32,
}

pub struct StockSlider;

impl CustomFilter for StockSlider {
    const COMPONENT: &'static str = "StockSlider";
    type Props = StockSliderProps;
    type Value = StockBounds;
}

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required(),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns((TextColumn::new(Product::name).searchable(),))
            .filters((StockSlider::new("stock", StockSliderProps { most: 100 })
                .label("Stock")
                .indicators_with(|bounds: &StockBounds| {
                    let label = format!("{} to {} units", bounds.min, bounds.max);
                    vec![Indicator::new(label).removable()]
                }),))
    }

    /// "Stock": the products whose stock lies between the slider's thumbs.
    #[filter("stock")]
    fn stock(query: Builder<Product>, _user: &User, bounds: &StockBounds) -> Builder<Product> {
        query
            .filter(Product::stock.ge(bounds.min))
            .filter(Product::stock.le(bounds.max))
    }
}
# fn main() {}
```

A filter's `Value` is its input rather than a column's type, since a filter binds to no column. The component writes `{ min, max }`, which the list's query string carries as `filter[stock][min]=10&filter[stock][max]=40`. The `#[filter]` method receives it once it decodes as `StockBounds`; a value that doesn't, as `filter[stock][min]=ten`, leaves the list unfiltered by it, and its chips out. `indicators_with` gives the chips above the list, and without it the filter's chip says its label.

A table's custom filter without its `#[filter]` method fails the boot, as a `QueryFilter` does:

```text
ProductResource can't apply `QueryFilter::new("stock")`: add a `#[filter("stock")]` method
```

## Add a layout

A custom layout's component draws its own markup around the components it holds, each in a slot that the panel renders:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::custom::CustomLayout;
use halogen::form::{Form, Operation, TextInput};
use halogen::table::{Table, TextColumn};
use serde::Serialize;

use crate::models::{Product, ProductPolicy};

/// What the shelf tag receives besides its slots.
#[derive(Serialize)]
pub struct ShelfTagProps {
    /// The currency the tag prints its prices in.
    pub currency: &'static str,
}

/// A card shaped as the tag on the shop's shelves, around the product's prices.
pub struct ShelfTag;

impl CustomLayout for ShelfTag {
    const COMPONENT: &'static str = "ShelfTag";
    type Props = ShelfTagProps;
}

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required(),
            ShelfTag::new(ShelfTagProps { currency: "USD" })
                .column_span(1)
                .hidden_on(Operation::View)
                .schema((
                    TextInput::new(Product::price).required().prefix("$"),
                    TextInput::new(Product::sale_price).prefix("$"),
                )),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
# fn main() {}
```

The fields a custom layout holds are the form's own: the resource validates and writes them with the rest. They hide wherever the layout hides, on its `hidden_on` pages, while its `visible_when` or `hidden_when` expressions hide it, and from the users its `visible_for` denies, for whom the server neither validates nor writes them. `column_span`, `column_start` and `column_order` place it in its parent's grid. In an infolist, a custom layout holds entries the same way.

## Check props and registration

`assert_custom_props` validates representative props against the committed `.schema.json`, and the configured panel's boot checks the rest. [Test server extensions](../testing/extensions.md) covers both, and Shared's [frontend conformance](../../shared/frontend-conformance.md) covers the browser's half, filters and layouts among it.

## See also

- How-to: [Draw custom components](../../shared/custom-components.md)
- How-to: [Integrate custom elements](custom-elements.md)
- Reference: [Asset modules](asset-modules.md)
- Reference: [QueryFilter](../tables/query-filter.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
